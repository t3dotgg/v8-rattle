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
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::tools::debug_helper::copies::lib::__vector::vector::{
    vector_unique_ptr_ObjectProperty, vector_unique_ptr_StructProperty,
};
use crate::tools::debug_helper::debug_helper::{PropertyKind, TypeCheckResult};
use crate::tools::debug_helper::debug_helper_internal::{
    ObjectPropertiesResult, ObjectProperty, StackFrameResult, StructProperty, TqObject, TqObject_vtable,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ObjectPropertiesResult {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ObjectProperty {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_StackFrameResult {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_StructProperty {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqAccessCheckInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqAccessorInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqAliasedArgumentsEntry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqArrayBoilerplateDescription {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqArrayList {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqAsyncGeneratorRequest {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqAsyncResumeTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqAtomRegExpData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqBreakPoint {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqBreakPointInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqByteArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqBytecodeArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqBytecodeWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqCallSiteInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqCallableTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqCallbackTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqCell {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqClassBoilerplate {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqClosureFeedbackCellArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqConsString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqContext {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqContextCell {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqCoverageInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqCppGCManagedBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqCppHeapExternalObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqDataHandler {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqDebugInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqDebugScriptScopeInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqDescriptorArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqDictionaryTemplateInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqEmbedderDataArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqEnumCache {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqErrorStackData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqExposedTrustedObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqExternalOneByteString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqExternalTwoByteString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqFeedbackCell {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqFeedbackMetadata {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqFeedbackVector {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqFixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqFixedArrayBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqFixedDoubleArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqForInEnumeratorHolder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqForeign {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqFunctionTemplateInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqFunctionTemplateRareData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqHeapNumber {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqHeapObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqInterceptorInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqInterpreterData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqIrRegExpData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSAPIObjectWithEmbedderSlots {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSArgumentsObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSArrayBuffer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSArrayBufferView {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSArrayIterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSAsyncDisposableStack {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSAsyncFromSyncIterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSAsyncFunctionObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSAsyncGeneratorObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSBoundFunction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSCollator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSCollection {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSCollectionIterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSCustomElementsObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSDataView {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSDataViewOrRabGsabDataView {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSDate {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSDateTimeFormat {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSDeferredModuleNamespace {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSDetachedTypedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSDisplayNames {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSDisposableStackBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSDurationFormat {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSExternalObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSFinalizationRegistry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSFunction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_0957 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSFunctionWithPrototype {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSFunctionWithoutPrototype {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSGeneratorObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSGlobalObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSGlobalProxy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSIteratorConcatHelper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSIteratorDropHelper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSIteratorFilterHelper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSIteratorFlatMapHelper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSIteratorHelper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSIteratorHelperSimple {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSIteratorMapHelper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSIteratorTakeHelper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSIteratorZipHelper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSIteratorZipKeyedHelper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSListFormat {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSLocale {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSMap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSMapIterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSMessageObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSModuleNamespace {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSNumberFormat {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSObjectWithEmbedderSlots {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSPluralRules {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSPrimitiveWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSPromise {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSProxy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSRabGsabDataView {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSRawJson {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSReceiver {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSRegExp {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSRegExpStringIterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSRelativeTimeFormat {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSSegmentIterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSSegmenter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSSegments {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSSet {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSSetIterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSShadowRealm {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSSpecialObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSStringIterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSSyncDisposableStack {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSTemporalDuration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSTemporalInstant {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSTemporalPlainDate {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSTemporalPlainDateTime {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSTemporalPlainMonthDay {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSTemporalPlainTime {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSTemporalPlainYearMonth {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSTemporalZonedDateTime {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSTypedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSV8BreakIterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSValidIteratorWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSWeakCollection {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSWeakMap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSWeakRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSWeakSet {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqJSWrappedFunction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqMap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqMegaDomHandler {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqMicrotask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqModule {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqModuleRequest {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqObjectBoilerplateDescription {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqObjectTemplateInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqOddball {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqOnHeapBasicBlockProfilerData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqPreparseData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqPrimitiveHeapObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqPromiseCapability {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqPromiseFulfillReactionJobTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqPromiseReaction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqPromiseReactionJobTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqPromiseRejectReactionJobTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqPromiseResolveThenableJobTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqPropertyArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqPropertyCell {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqPropertyDescriptorObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqProtectedFixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqProtectedWeakFixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqPrototypeInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqPrototypeSharedClosureInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqRegExpBoilerplateDescription {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqRegExpData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqRegExpDataWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqRegExpMatchInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqScopeInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqScript {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqScriptContextTable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqScriptOrModule {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqSeqOneByteString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqSeqTwoByteString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqSharedFunctionInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqSharedFunctionInfoWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqSlicedString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqSloppyArgumentsElements {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqSmallOrderedHashMap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqSmallOrderedHashSet {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqSmallOrderedHashTable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqSmallOrderedNameDictionary {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqSortState {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqSourceTextModule {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqSourceTextModuleInfoEntry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqStackFrameInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqStackTraceInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqStruct {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqSwissNameDictionary {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqSymbol {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqSyntheticModule {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqTemplateInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqTemplateInfoWithProperties {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqTemplateObjectDescription {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqThinString {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqTrustedByteArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqTrustedFixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqTrustedFixedArrayBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqTrustedForeign {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqTrustedObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqTrustedWeakFixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqTurbofanBitsetType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqTurbofanHeapConstantType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_8152 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqTurbofanRangeType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqTurbofanType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqTurbofanUnionType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqTurboshaftFloat64RangeType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqTurboshaftFloat64SetType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqTurboshaftFloat64Type {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqTurboshaftType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqTurboshaftWord32RangeType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqTurboshaftWord32SetType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqTurboshaftWord32Type {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqTurboshaftWord64RangeType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqTurboshaftWord64SetType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqTurboshaftWord64Type {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqUncompiledData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqUncompiledDataWithPreparseData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_c134 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_57af {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_3914 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqUninitializedHeapNumber {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmCapiFunctionData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmContinuationObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmCustomMap {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmCustomMapWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmExceptionTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmExportedFunctionData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmFastApiCallData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmFuncRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmFunctionData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmGlobalObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmImportData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmInstanceObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmInternalFunction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmMemoryObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmModuleObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmResumeData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmStackObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmStringViewIter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmStruct {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmSuspenderObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmSuspendingObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmTableObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmTagObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWasmTypeInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWeakArrayList {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWeakCell {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWeakFixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TqWeakHomomorphicFixedArray {
    pub _empty: u8,
}

impl default_delete_TqObject {
    #[inline]
    pub unsafe fn new_TqAccessCheckInfo_0(p1: default_delete_TqAccessCheckInfo) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqAccessorInfo_0(p1: default_delete_TqAccessorInfo) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqAliasedArgumentsEntry_0(p1: default_delete_TqAliasedArgumentsEntry) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqArrayBoilerplateDescription_0(p1: default_delete_TqArrayBoilerplateDescription) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqArrayList_0(p1: default_delete_TqArrayList) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqAsyncGeneratorRequest_0(p1: default_delete_TqAsyncGeneratorRequest) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqAsyncResumeTask_0(p1: default_delete_TqAsyncResumeTask) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqAtomRegExpData_0(p1: default_delete_TqAtomRegExpData) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqBreakPoint_0(p1: default_delete_TqBreakPoint) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqBreakPointInfo_0(p1: default_delete_TqBreakPointInfo) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqByteArray_0(p1: default_delete_TqByteArray) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqBytecodeArray_0(p1: default_delete_TqBytecodeArray) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqBytecodeWrapper_0(p1: default_delete_TqBytecodeWrapper) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqCallSiteInfo_0(p1: default_delete_TqCallSiteInfo) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqCallableTask_0(p1: default_delete_TqCallableTask) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqCallbackTask_0(p1: default_delete_TqCallbackTask) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqCell_0(p1: default_delete_TqCell) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqClassBoilerplate_0(p1: default_delete_TqClassBoilerplate) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqClosureFeedbackCellArray_0(p1: default_delete_TqClosureFeedbackCellArray) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqConsString_0(p1: default_delete_TqConsString) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqContext_0(p1: default_delete_TqContext) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqContextCell_0(p1: default_delete_TqContextCell) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqCoverageInfo_0(p1: default_delete_TqCoverageInfo) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqCppGCManagedBase_0(p1: default_delete_TqCppGCManagedBase) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqCppHeapExternalObject_0(p1: default_delete_TqCppHeapExternalObject) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqDataHandler_0(p1: default_delete_TqDataHandler) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqDebugInfo_0(p1: default_delete_TqDebugInfo) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqDebugScriptScopeInfo_0(p1: default_delete_TqDebugScriptScopeInfo) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqDescriptorArray_0(p1: default_delete_TqDescriptorArray) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqDictionaryTemplateInfo_0(p1: default_delete_TqDictionaryTemplateInfo) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqEmbedderDataArray_0(p1: default_delete_TqEmbedderDataArray) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqEnumCache_0(p1: default_delete_TqEnumCache) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqErrorStackData_0(p1: default_delete_TqErrorStackData) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqExposedTrustedObject_0(p1: default_delete_TqExposedTrustedObject) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqExternalOneByteString_0(p1: default_delete_TqExternalOneByteString) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqExternalTwoByteString_0(p1: default_delete_TqExternalTwoByteString) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqFeedbackCell_0(p1: default_delete_TqFeedbackCell) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqFeedbackMetadata_0(p1: default_delete_TqFeedbackMetadata) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqFeedbackVector_0(p1: default_delete_TqFeedbackVector) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqFixedArray_0(p1: default_delete_TqFixedArray) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqFixedArrayBase_0(p1: default_delete_TqFixedArrayBase) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqFixedDoubleArray_0(p1: default_delete_TqFixedDoubleArray) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqForInEnumeratorHolder_0(p1: default_delete_TqForInEnumeratorHolder) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqForeign_0(p1: default_delete_TqForeign) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqFunctionTemplateInfo_0(p1: default_delete_TqFunctionTemplateInfo) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqFunctionTemplateRareData_0(p1: default_delete_TqFunctionTemplateRareData) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqHeapNumber_0(p1: default_delete_TqHeapNumber) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqHeapObject_0(p1: default_delete_TqHeapObject) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqInterceptorInfo_0(p1: default_delete_TqInterceptorInfo) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqInterpreterData_0(p1: default_delete_TqInterpreterData) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqIrRegExpData_0(p1: default_delete_TqIrRegExpData) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSAPIObjectWithEmbedderSlots_0(p1: default_delete_TqJSAPIObjectWithEmbedderSlots) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqJSArgumentsObject_0(p1: default_delete_TqJSArgumentsObject) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSArray_0(p1: default_delete_TqJSArray) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSArrayBuffer_0(p1: default_delete_TqJSArrayBuffer) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSArrayBufferView_0(p1: default_delete_TqJSArrayBufferView) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSArrayIterator_0(p1: default_delete_TqJSArrayIterator) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSAsyncDisposableStack_0(p1: default_delete_TqJSAsyncDisposableStack) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqJSAsyncFromSyncIterator_0(p1: default_delete_TqJSAsyncFromSyncIterator) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqJSAsyncFunctionObject_0(p1: default_delete_TqJSAsyncFunctionObject) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqJSAsyncGeneratorObject_0(p1: default_delete_TqJSAsyncGeneratorObject) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqJSBoundFunction_0(p1: default_delete_TqJSBoundFunction) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSCollator_0(p1: default_delete_TqJSCollator) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSCollection_0(p1: default_delete_TqJSCollection) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSCollectionIterator_0(p1: default_delete_TqJSCollectionIterator) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSCustomElementsObject_0(p1: default_delete_TqJSCustomElementsObject) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqJSDataView_0(p1: default_delete_TqJSDataView) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSDataViewOrRabGsabDataView_0(p1: default_delete_TqJSDataViewOrRabGsabDataView) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqJSDate_0(p1: default_delete_TqJSDate) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSDateTimeFormat_0(p1: default_delete_TqJSDateTimeFormat) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSDeferredModuleNamespace_0(p1: default_delete_TqJSDeferredModuleNamespace) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqJSDetachedTypedArray_0(p1: default_delete_TqJSDetachedTypedArray) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSDisplayNames_0(p1: default_delete_TqJSDisplayNames) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSDisposableStackBase_0(p1: default_delete_TqJSDisposableStackBase) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqJSDurationFormat_0(p1: default_delete_TqJSDurationFormat) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSExternalObject_0(p1: default_delete_TqJSExternalObject) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSFinalizationRegistry_0(p1: default_delete_TqJSFinalizationRegistry) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqJSFunction_0(p1: default_delete_TqJSFunction) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_9330(p1: default_delete_0957) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSFunctionWithPrototype_0(p1: default_delete_TqJSFunctionWithPrototype) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqJSFunctionWithoutPrototype_0(p1: default_delete_TqJSFunctionWithoutPrototype) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqJSGeneratorObject_0(p1: default_delete_TqJSGeneratorObject) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSGlobalObject_0(p1: default_delete_TqJSGlobalObject) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSGlobalProxy_0(p1: default_delete_TqJSGlobalProxy) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSIteratorConcatHelper_0(p1: default_delete_TqJSIteratorConcatHelper) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqJSIteratorDropHelper_0(p1: default_delete_TqJSIteratorDropHelper) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSIteratorFilterHelper_0(p1: default_delete_TqJSIteratorFilterHelper) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqJSIteratorFlatMapHelper_0(p1: default_delete_TqJSIteratorFlatMapHelper) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqJSIteratorHelper_0(p1: default_delete_TqJSIteratorHelper) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSIteratorHelperSimple_0(p1: default_delete_TqJSIteratorHelperSimple) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqJSIteratorMapHelper_0(p1: default_delete_TqJSIteratorMapHelper) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSIteratorTakeHelper_0(p1: default_delete_TqJSIteratorTakeHelper) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSIteratorZipHelper_0(p1: default_delete_TqJSIteratorZipHelper) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSIteratorZipKeyedHelper_0(p1: default_delete_TqJSIteratorZipKeyedHelper) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqJSListFormat_0(p1: default_delete_TqJSListFormat) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSLocale_0(p1: default_delete_TqJSLocale) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSMap_0(p1: default_delete_TqJSMap) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSMapIterator_0(p1: default_delete_TqJSMapIterator) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSMessageObject_0(p1: default_delete_TqJSMessageObject) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSModuleNamespace_0(p1: default_delete_TqJSModuleNamespace) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSNumberFormat_0(p1: default_delete_TqJSNumberFormat) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSObject_0(p1: default_delete_TqJSObject) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSObjectWithEmbedderSlots_0(p1: default_delete_TqJSObjectWithEmbedderSlots) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqJSPluralRules_0(p1: default_delete_TqJSPluralRules) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSPrimitiveWrapper_0(p1: default_delete_TqJSPrimitiveWrapper) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSPromise_0(p1: default_delete_TqJSPromise) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSProxy_0(p1: default_delete_TqJSProxy) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSRabGsabDataView_0(p1: default_delete_TqJSRabGsabDataView) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSRawJson_0(p1: default_delete_TqJSRawJson) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSReceiver_0(p1: default_delete_TqJSReceiver) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSRegExp_0(p1: default_delete_TqJSRegExp) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSRegExpStringIterator_0(p1: default_delete_TqJSRegExpStringIterator) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqJSRelativeTimeFormat_0(p1: default_delete_TqJSRelativeTimeFormat) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSSegmentIterator_0(p1: default_delete_TqJSSegmentIterator) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSSegmenter_0(p1: default_delete_TqJSSegmenter) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSSegments_0(p1: default_delete_TqJSSegments) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSSet_0(p1: default_delete_TqJSSet) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSSetIterator_0(p1: default_delete_TqJSSetIterator) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSShadowRealm_0(p1: default_delete_TqJSShadowRealm) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSSpecialObject_0(p1: default_delete_TqJSSpecialObject) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSStringIterator_0(p1: default_delete_TqJSStringIterator) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSSyncDisposableStack_0(p1: default_delete_TqJSSyncDisposableStack) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqJSTemporalDuration_0(p1: default_delete_TqJSTemporalDuration) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSTemporalInstant_0(p1: default_delete_TqJSTemporalInstant) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSTemporalPlainDate_0(p1: default_delete_TqJSTemporalPlainDate) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSTemporalPlainDateTime_0(p1: default_delete_TqJSTemporalPlainDateTime) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqJSTemporalPlainMonthDay_0(p1: default_delete_TqJSTemporalPlainMonthDay) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqJSTemporalPlainTime_0(p1: default_delete_TqJSTemporalPlainTime) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSTemporalPlainYearMonth_0(p1: default_delete_TqJSTemporalPlainYearMonth) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqJSTemporalZonedDateTime_0(p1: default_delete_TqJSTemporalZonedDateTime) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqJSTypedArray_0(p1: default_delete_TqJSTypedArray) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSV8BreakIterator_0(p1: default_delete_TqJSV8BreakIterator) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSValidIteratorWrapper_0(p1: default_delete_TqJSValidIteratorWrapper) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqJSWeakCollection_0(p1: default_delete_TqJSWeakCollection) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSWeakMap_0(p1: default_delete_TqJSWeakMap) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSWeakRef_0(p1: default_delete_TqJSWeakRef) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSWeakSet_0(p1: default_delete_TqJSWeakSet) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqJSWrappedFunction_0(p1: default_delete_TqJSWrappedFunction) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqMap_0(p1: default_delete_TqMap) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqMegaDomHandler_0(p1: default_delete_TqMegaDomHandler) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqMicrotask_0(p1: default_delete_TqMicrotask) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqModule_0(p1: default_delete_TqModule) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqModuleRequest_0(p1: default_delete_TqModuleRequest) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqName_0(p1: default_delete_TqName) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqObjectBoilerplateDescription_0(p1: default_delete_TqObjectBoilerplateDescription) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqObjectTemplateInfo_0(p1: default_delete_TqObjectTemplateInfo) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqOddball_0(p1: default_delete_TqOddball) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqOnHeapBasicBlockProfilerData_0(p1: default_delete_TqOnHeapBasicBlockProfilerData) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqPreparseData_0(p1: default_delete_TqPreparseData) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqPrimitiveHeapObject_0(p1: default_delete_TqPrimitiveHeapObject) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqPromiseCapability_0(p1: default_delete_TqPromiseCapability) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_77ce(p1: default_delete_TqPromiseFulfillReactionJobTask) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqPromiseReaction_0(p1: default_delete_TqPromiseReaction) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqPromiseReactionJobTask_0(p1: default_delete_TqPromiseReactionJobTask) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqPromiseRejectReactionJobTask_0(p1: default_delete_TqPromiseRejectReactionJobTask) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_628e(p1: default_delete_TqPromiseResolveThenableJobTask) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqPropertyArray_0(p1: default_delete_TqPropertyArray) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqPropertyCell_0(p1: default_delete_TqPropertyCell) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqPropertyDescriptorObject_0(p1: default_delete_TqPropertyDescriptorObject) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqProtectedFixedArray_0(p1: default_delete_TqProtectedFixedArray) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqProtectedWeakFixedArray_0(p1: default_delete_TqProtectedWeakFixedArray) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqPrototypeInfo_0(p1: default_delete_TqPrototypeInfo) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqPrototypeSharedClosureInfo_0(p1: default_delete_TqPrototypeSharedClosureInfo) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqRegExpBoilerplateDescription_0(p1: default_delete_TqRegExpBoilerplateDescription) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqRegExpData_0(p1: default_delete_TqRegExpData) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqRegExpDataWrapper_0(p1: default_delete_TqRegExpDataWrapper) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqRegExpMatchInfo_0(p1: default_delete_TqRegExpMatchInfo) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqScopeInfo_0(p1: default_delete_TqScopeInfo) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqScript_0(p1: default_delete_TqScript) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqScriptContextTable_0(p1: default_delete_TqScriptContextTable) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqScriptOrModule_0(p1: default_delete_TqScriptOrModule) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqSeqOneByteString_0(p1: default_delete_TqSeqOneByteString) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqSeqTwoByteString_0(p1: default_delete_TqSeqTwoByteString) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqSharedFunctionInfo_0(p1: default_delete_TqSharedFunctionInfo) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqSharedFunctionInfoWrapper_0(p1: default_delete_TqSharedFunctionInfoWrapper) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqSlicedString_0(p1: default_delete_TqSlicedString) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqSloppyArgumentsElements_0(p1: default_delete_TqSloppyArgumentsElements) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqSmallOrderedHashMap_0(p1: default_delete_TqSmallOrderedHashMap) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqSmallOrderedHashSet_0(p1: default_delete_TqSmallOrderedHashSet) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqSmallOrderedHashTable_0(p1: default_delete_TqSmallOrderedHashTable) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqSmallOrderedNameDictionary_0(p1: default_delete_TqSmallOrderedNameDictionary) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqSortState_0(p1: default_delete_TqSortState) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqSourceTextModule_0(p1: default_delete_TqSourceTextModule) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqSourceTextModuleInfoEntry_0(p1: default_delete_TqSourceTextModuleInfoEntry) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqStackFrameInfo_0(p1: default_delete_TqStackFrameInfo) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqStackTraceInfo_0(p1: default_delete_TqStackTraceInfo) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqString_0(p1: default_delete_TqString) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqStruct_0(p1: default_delete_TqStruct) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqSwissNameDictionary_0(p1: default_delete_TqSwissNameDictionary) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqSymbol_0(p1: default_delete_TqSymbol) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqSyntheticModule_0(p1: default_delete_TqSyntheticModule) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqTemplateInfo_0(p1: default_delete_TqTemplateInfo) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqTemplateInfoWithProperties_0(p1: default_delete_TqTemplateInfoWithProperties) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqTemplateObjectDescription_0(p1: default_delete_TqTemplateObjectDescription) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqThinString_0(p1: default_delete_TqThinString) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqTrustedByteArray_0(p1: default_delete_TqTrustedByteArray) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqTrustedFixedArray_0(p1: default_delete_TqTrustedFixedArray) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqTrustedFixedArrayBase_0(p1: default_delete_TqTrustedFixedArrayBase) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqTrustedForeign_0(p1: default_delete_TqTrustedForeign) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqTrustedObject_0(p1: default_delete_TqTrustedObject) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqTrustedWeakFixedArray_0(p1: default_delete_TqTrustedWeakFixedArray) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqTurbofanBitsetType_0(p1: default_delete_TqTurbofanBitsetType) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqTurbofanHeapConstantType_0(p1: default_delete_TqTurbofanHeapConstantType) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_cf8c(p1: default_delete_8152) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqTurbofanRangeType_0(p1: default_delete_TqTurbofanRangeType) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqTurbofanType_0(p1: default_delete_TqTurbofanType) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqTurbofanUnionType_0(p1: default_delete_TqTurbofanUnionType) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqTurboshaftFloat64RangeType_0(p1: default_delete_TqTurboshaftFloat64RangeType) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqTurboshaftFloat64SetType_0(p1: default_delete_TqTurboshaftFloat64SetType) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqTurboshaftFloat64Type_0(p1: default_delete_TqTurboshaftFloat64Type) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqTurboshaftType_0(p1: default_delete_TqTurboshaftType) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqTurboshaftWord32RangeType_0(p1: default_delete_TqTurboshaftWord32RangeType) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqTurboshaftWord32SetType_0(p1: default_delete_TqTurboshaftWord32SetType) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqTurboshaftWord32Type_0(p1: default_delete_TqTurboshaftWord32Type) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqTurboshaftWord64RangeType_0(p1: default_delete_TqTurboshaftWord64RangeType) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqTurboshaftWord64SetType_0(p1: default_delete_TqTurboshaftWord64SetType) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqTurboshaftWord64Type_0(p1: default_delete_TqTurboshaftWord64Type) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqUncompiledData_0(p1: default_delete_TqUncompiledData) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_bffd(p1: default_delete_TqUncompiledDataWithPreparseData) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_dac7(p1: default_delete_c134) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_c2f2(p1: default_delete_57af) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_e2b0(p1: default_delete_3914) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqUninitializedHeapNumber_0(p1: default_delete_TqUninitializedHeapNumber) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqWasmArray_0(p1: default_delete_TqWasmArray) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWasmCapiFunctionData_0(p1: default_delete_TqWasmCapiFunctionData) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWasmContinuationObject_0(p1: default_delete_TqWasmContinuationObject) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqWasmCustomMap_0(p1: default_delete_TqWasmCustomMap) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWasmCustomMapWrapper_0(p1: default_delete_TqWasmCustomMapWrapper) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWasmExceptionTag_0(p1: default_delete_TqWasmExceptionTag) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWasmExportedFunctionData_0(p1: default_delete_TqWasmExportedFunctionData) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TqWasmFastApiCallData_0(p1: default_delete_TqWasmFastApiCallData) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWasmFuncRef_0(p1: default_delete_TqWasmFuncRef) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWasmFunctionData_0(p1: default_delete_TqWasmFunctionData) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWasmGlobalObject_0(p1: default_delete_TqWasmGlobalObject) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWasmImportData_0(p1: default_delete_TqWasmImportData) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWasmInstanceObject_0(p1: default_delete_TqWasmInstanceObject) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWasmInternalFunction_0(p1: default_delete_TqWasmInternalFunction) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWasmMemoryObject_0(p1: default_delete_TqWasmMemoryObject) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWasmModuleObject_0(p1: default_delete_TqWasmModuleObject) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWasmObject_0(p1: default_delete_TqWasmObject) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWasmResumeData_0(p1: default_delete_TqWasmResumeData) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWasmStackObject_0(p1: default_delete_TqWasmStackObject) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWasmStringViewIter_0(p1: default_delete_TqWasmStringViewIter) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWasmStruct_0(p1: default_delete_TqWasmStruct) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWasmSuspenderObject_0(p1: default_delete_TqWasmSuspenderObject) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWasmSuspendingObject_0(p1: default_delete_TqWasmSuspendingObject) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWasmTableObject_0(p1: default_delete_TqWasmTableObject) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWasmTagObject_0(p1: default_delete_TqWasmTagObject) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWasmTypeInfo_0(p1: default_delete_TqWasmTypeInfo) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWeakArrayList_0(p1: default_delete_TqWeakArrayList) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWeakCell_0(p1: default_delete_TqWeakCell) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWeakFixedArray_0(p1: default_delete_TqWeakFixedArray) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TqWeakHomomorphicFixedArray_0(p1: default_delete_TqWeakHomomorphicFixedArray) -> Self {
        Self { _empty: 0 }
    }
}

impl default_delete_ObjectPropertiesResult {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ObjectPropertiesResult) {
        if !__ptr.is_null() {
            ObjectPropertiesResult::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_ObjectProperty {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ObjectProperty) {
        if !__ptr.is_null() {
            ObjectProperty::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_StackFrameResult {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut StackFrameResult) {
        if !__ptr.is_null() {
            StackFrameResult::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_StructProperty {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut StructProperty) {
        if !__ptr.is_null() {
            StructProperty::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_TqAccessCheckInfo {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqAccessCheckInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqAccessCheckInfo_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqAccessorInfo {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqAccessorInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqAccessorInfo_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqAliasedArgumentsEntry {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqAliasedArgumentsEntry) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqAliasedArgumentsEntry_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqArrayBoilerplateDescription {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqArrayBoilerplateDescription) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqArrayBoilerplateDescription_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqArrayList {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqArrayList) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqArrayList_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqAsyncGeneratorRequest {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqAsyncGeneratorRequest) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqAsyncGeneratorRequest_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqAsyncResumeTask {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqAsyncResumeTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqAsyncResumeTask_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqAtomRegExpData {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqAtomRegExpData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqAtomRegExpData_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqBreakPoint {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqBreakPoint) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqBreakPoint_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqBreakPointInfo {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqBreakPointInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqBreakPointInfo_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqByteArray {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqByteArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqByteArray_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqBytecodeArray {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqBytecodeArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqBytecodeArray_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqBytecodeWrapper {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqBytecodeWrapper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqBytecodeWrapper_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqCallSiteInfo {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqCallSiteInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqCallSiteInfo_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqCallableTask {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqCallableTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqCallableTask_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqCallbackTask {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqCallbackTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqCallbackTask_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqCell {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqCell) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqCell_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqClassBoilerplate {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqClassBoilerplate) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqClassBoilerplate_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqClosureFeedbackCellArray {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqClosureFeedbackCellArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqClosureFeedbackCellArray_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqConsString {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqConsString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqConsString_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqContext {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqContext) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqContext_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqContextCell {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqContextCell) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqContextCell_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqCoverageInfo {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqCoverageInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqCoverageInfo_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqCppGCManagedBase {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqCppGCManagedBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqCppGCManagedBase_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqCppHeapExternalObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqCppHeapExternalObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqCppHeapExternalObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqDataHandler {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqDataHandler) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqDataHandler_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqDebugInfo {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqDebugInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqDebugInfo_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqDebugScriptScopeInfo {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqDebugScriptScopeInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqDebugScriptScopeInfo_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqDescriptorArray {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqDescriptorArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqDescriptorArray_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqDictionaryTemplateInfo {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqDictionaryTemplateInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqDictionaryTemplateInfo_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqEmbedderDataArray {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqEmbedderDataArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqEmbedderDataArray_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqEnumCache {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqEnumCache) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqEnumCache_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqErrorStackData {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqErrorStackData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqErrorStackData_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqExposedTrustedObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqExposedTrustedObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqExposedTrustedObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqExternalOneByteString {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqExternalOneByteString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqExternalOneByteString_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqExternalTwoByteString {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqExternalTwoByteString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqExternalTwoByteString_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqFeedbackCell {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqFeedbackCell) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqFeedbackCell_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqFeedbackMetadata {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqFeedbackMetadata) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqFeedbackMetadata_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqFeedbackVector {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqFeedbackVector) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqFeedbackVector_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqFixedArray {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqFixedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqFixedArray_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqFixedArrayBase {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqFixedArrayBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqFixedArrayBase_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqFixedDoubleArray {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqFixedDoubleArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqFixedDoubleArray_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqForInEnumeratorHolder {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqForInEnumeratorHolder) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqForInEnumeratorHolder_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqForeign {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqForeign) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqForeign_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqFunctionTemplateInfo {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqFunctionTemplateInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqFunctionTemplateInfo_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqFunctionTemplateRareData {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqFunctionTemplateRareData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqFunctionTemplateRareData_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqHeapNumber {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqHeapNumber) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqHeapNumber_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqHeapObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqHeapObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqHeapObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqInterceptorInfo {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqInterceptorInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqInterceptorInfo_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqInterpreterData {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqInterpreterData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqInterpreterData_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqIrRegExpData {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqIrRegExpData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqIrRegExpData_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSAPIObjectWithEmbedderSlots {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSAPIObjectWithEmbedderSlots) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSAPIObjectWithEmbedderSlots_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSArgumentsObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSArgumentsObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSArgumentsObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSArray {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSArray_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSArrayBuffer {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSArrayBuffer) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSArrayBuffer_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSArrayBufferView {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSArrayBufferView) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSArrayBufferView_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSArrayIterator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSArrayIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSArrayIterator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSAsyncDisposableStack {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSAsyncDisposableStack) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSAsyncDisposableStack_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSAsyncFromSyncIterator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSAsyncFromSyncIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSAsyncFromSyncIterator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSAsyncFunctionObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSAsyncFunctionObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSAsyncFunctionObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSAsyncGeneratorObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSAsyncGeneratorObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSAsyncGeneratorObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSBoundFunction {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSBoundFunction) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSBoundFunction_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSCollator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSCollator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSCollator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSCollection {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSCollection) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSCollection_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSCollectionIterator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSCollectionIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSCollectionIterator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSCustomElementsObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSCustomElementsObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSCustomElementsObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSDataView {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSDataView) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDataView_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSDataViewOrRabGsabDataView {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSDataViewOrRabGsabDataView) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDataViewOrRabGsabDataView_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSDate {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSDate) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDate_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSDateTimeFormat {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSDateTimeFormat) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDateTimeFormat_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSDeferredModuleNamespace {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSDeferredModuleNamespace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDeferredModuleNamespace_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSDetachedTypedArray {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSDetachedTypedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDetachedTypedArray_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSDisplayNames {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSDisplayNames) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDisplayNames_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSDisposableStackBase {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSDisposableStackBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDisposableStackBase_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSDurationFormat {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSDurationFormat) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSDurationFormat_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSExternalObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSExternalObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSExternalObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSFinalizationRegistry {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSFinalizationRegistry) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSFinalizationRegistry_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSFunction {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSFunction) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSFunction_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_0957 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSFunctionOrBoundFunctionOrWrappedFunction) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSFunctionOrBoundFunctionOrWrappedFunction_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSFunctionWithPrototype {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSFunctionWithPrototype) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSFunctionWithPrototype_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSFunctionWithoutPrototype {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSFunctionWithoutPrototype) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSFunctionWithoutPrototype_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSGeneratorObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSGeneratorObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSGeneratorObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSGlobalObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSGlobalObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSGlobalObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSGlobalProxy {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSGlobalProxy) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSGlobalProxy_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSIteratorConcatHelper {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSIteratorConcatHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorConcatHelper_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSIteratorDropHelper {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSIteratorDropHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorDropHelper_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSIteratorFilterHelper {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSIteratorFilterHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorFilterHelper_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSIteratorFlatMapHelper {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSIteratorFlatMapHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorFlatMapHelper_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSIteratorHelper {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSIteratorHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorHelper_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSIteratorHelperSimple {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSIteratorHelperSimple) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorHelperSimple_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSIteratorMapHelper {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSIteratorMapHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorMapHelper_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSIteratorTakeHelper {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSIteratorTakeHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorTakeHelper_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSIteratorZipHelper {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSIteratorZipHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorZipHelper_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSIteratorZipKeyedHelper {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSIteratorZipKeyedHelper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSIteratorZipKeyedHelper_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSListFormat {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSListFormat) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSListFormat_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSLocale {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSLocale) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSLocale_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSMap {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSMap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSMap_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSMapIterator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSMapIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSMapIterator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSMessageObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSMessageObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSMessageObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSModuleNamespace {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSModuleNamespace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSModuleNamespace_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSNumberFormat {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSNumberFormat) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSNumberFormat_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSObjectWithEmbedderSlots {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSObjectWithEmbedderSlots) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSObjectWithEmbedderSlots_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSPluralRules {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSPluralRules) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSPluralRules_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSPrimitiveWrapper {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSPrimitiveWrapper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSPrimitiveWrapper_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSPromise {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSPromise) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSPromise_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSProxy {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSProxy) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSProxy_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSRabGsabDataView {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSRabGsabDataView) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSRabGsabDataView_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSRawJson {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSRawJson) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSRawJson_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSReceiver {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSReceiver) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSReceiver_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSRegExp {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSRegExp) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSRegExp_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSRegExpStringIterator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSRegExpStringIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSRegExpStringIterator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSRelativeTimeFormat {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSRelativeTimeFormat) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSRelativeTimeFormat_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSSegmentIterator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSSegmentIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSSegmentIterator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSSegmenter {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSSegmenter) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSSegmenter_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSSegments {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSSegments) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSSegments_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSSet {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSSet) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSSet_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSSetIterator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSSetIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSSetIterator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSShadowRealm {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSShadowRealm) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSShadowRealm_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSSpecialObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSSpecialObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSSpecialObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSStringIterator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSStringIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSStringIterator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSSyncDisposableStack {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSSyncDisposableStack) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSSyncDisposableStack_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSTemporalDuration {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSTemporalDuration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTemporalDuration_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSTemporalInstant {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSTemporalInstant) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTemporalInstant_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSTemporalPlainDate {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSTemporalPlainDate) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTemporalPlainDate_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSTemporalPlainDateTime {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSTemporalPlainDateTime) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTemporalPlainDateTime_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSTemporalPlainMonthDay {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSTemporalPlainMonthDay) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTemporalPlainMonthDay_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSTemporalPlainTime {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSTemporalPlainTime) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTemporalPlainTime_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSTemporalPlainYearMonth {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSTemporalPlainYearMonth) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTemporalPlainYearMonth_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSTemporalZonedDateTime {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSTemporalZonedDateTime) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTemporalZonedDateTime_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSTypedArray {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSTypedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSTypedArray_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSV8BreakIterator {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSV8BreakIterator) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSV8BreakIterator_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSValidIteratorWrapper {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSValidIteratorWrapper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSValidIteratorWrapper_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSWeakCollection {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSWeakCollection) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSWeakCollection_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSWeakMap {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSWeakMap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSWeakMap_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSWeakRef {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSWeakRef) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSWeakRef_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSWeakSet {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSWeakSet) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSWeakSet_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqJSWrappedFunction {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqJSWrappedFunction) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqJSWrappedFunction_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqMap {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqMap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqMap_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqMegaDomHandler {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqMegaDomHandler) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqMegaDomHandler_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqMicrotask {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqMicrotask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqMicrotask_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqModule {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqModule) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqModule_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqModuleRequest {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqModuleRequest) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqModuleRequest_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqName {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqName) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqName_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqObjectBoilerplateDescription {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqObjectBoilerplateDescription) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqObjectBoilerplateDescription_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqObjectTemplateInfo {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqObjectTemplateInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqObjectTemplateInfo_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqOddball {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqOddball) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqOddball_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqOnHeapBasicBlockProfilerData {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqOnHeapBasicBlockProfilerData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqOnHeapBasicBlockProfilerData_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqPreparseData {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqPreparseData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPreparseData_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqPrimitiveHeapObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqPrimitiveHeapObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPrimitiveHeapObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqPromiseCapability {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqPromiseCapability) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPromiseCapability_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqPromiseFulfillReactionJobTask {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqPromiseFulfillReactionJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPromiseFulfillReactionJobTask_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqPromiseReaction {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqPromiseReaction) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPromiseReaction_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqPromiseReactionJobTask {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqPromiseReactionJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPromiseReactionJobTask_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqPromiseRejectReactionJobTask {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqPromiseRejectReactionJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPromiseRejectReactionJobTask_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqPromiseResolveThenableJobTask {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqPromiseResolveThenableJobTask) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPromiseResolveThenableJobTask_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqPropertyArray {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqPropertyArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPropertyArray_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqPropertyCell {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqPropertyCell) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPropertyCell_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqPropertyDescriptorObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqPropertyDescriptorObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPropertyDescriptorObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqProtectedFixedArray {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqProtectedFixedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqProtectedFixedArray_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqProtectedWeakFixedArray {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqProtectedWeakFixedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqProtectedWeakFixedArray_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqPrototypeInfo {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqPrototypeInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPrototypeInfo_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqPrototypeSharedClosureInfo {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqPrototypeSharedClosureInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqPrototypeSharedClosureInfo_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqRegExpBoilerplateDescription {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqRegExpBoilerplateDescription) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqRegExpBoilerplateDescription_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqRegExpData {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqRegExpData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqRegExpData_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqRegExpDataWrapper {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqRegExpDataWrapper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqRegExpDataWrapper_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqRegExpMatchInfo {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqRegExpMatchInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqRegExpMatchInfo_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqScopeInfo {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqScopeInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqScopeInfo_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqScript {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqScript) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqScript_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqScriptContextTable {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqScriptContextTable) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqScriptContextTable_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqScriptOrModule {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqScriptOrModule) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqScriptOrModule_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqSeqOneByteString {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqSeqOneByteString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSeqOneByteString_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqSeqTwoByteString {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqSeqTwoByteString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSeqTwoByteString_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqSharedFunctionInfo {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqSharedFunctionInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSharedFunctionInfo_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqSharedFunctionInfoWrapper {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqSharedFunctionInfoWrapper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSharedFunctionInfoWrapper_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqSlicedString {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqSlicedString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSlicedString_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqSloppyArgumentsElements {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqSloppyArgumentsElements) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSloppyArgumentsElements_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqSmallOrderedHashMap {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqSmallOrderedHashMap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSmallOrderedHashMap_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqSmallOrderedHashSet {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqSmallOrderedHashSet) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSmallOrderedHashSet_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqSmallOrderedHashTable {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqSmallOrderedHashTable) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSmallOrderedHashTable_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqSmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqSmallOrderedNameDictionary) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSmallOrderedNameDictionary_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqSortState {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqSortState) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSortState_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqSourceTextModule {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqSourceTextModule) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSourceTextModule_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqSourceTextModuleInfoEntry {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqSourceTextModuleInfoEntry) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSourceTextModuleInfoEntry_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqStackFrameInfo {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqStackFrameInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqStackFrameInfo_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqStackTraceInfo {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqStackTraceInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqStackTraceInfo_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqString {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqString_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqStruct {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqStruct) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqStruct_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqSwissNameDictionary {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqSwissNameDictionary) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSwissNameDictionary_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqSymbol {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqSymbol) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSymbol_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqSyntheticModule {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqSyntheticModule) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqSyntheticModule_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqTemplateInfo {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqTemplateInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTemplateInfo_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqTemplateInfoWithProperties {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqTemplateInfoWithProperties) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTemplateInfoWithProperties_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqTemplateObjectDescription {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqTemplateObjectDescription) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTemplateObjectDescription_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqThinString {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqThinString) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqThinString_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqTrustedByteArray {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqTrustedByteArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTrustedByteArray_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqTrustedFixedArray {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqTrustedFixedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTrustedFixedArray_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqTrustedFixedArrayBase {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqTrustedFixedArrayBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTrustedFixedArrayBase_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqTrustedForeign {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqTrustedForeign) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTrustedForeign_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqTrustedObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqTrustedObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTrustedObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqTrustedWeakFixedArray {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqTrustedWeakFixedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTrustedWeakFixedArray_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqTurbofanBitsetType {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqTurbofanBitsetType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurbofanBitsetType_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqTurbofanHeapConstantType {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqTurbofanHeapConstantType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurbofanHeapConstantType_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_8152 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqTurbofanOtherNumberConstantType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurbofanOtherNumberConstantType_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqTurbofanRangeType {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqTurbofanRangeType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurbofanRangeType_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqTurbofanType {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqTurbofanType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurbofanType_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqTurbofanUnionType {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqTurbofanUnionType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurbofanUnionType_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqTurboshaftFloat64RangeType {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqTurboshaftFloat64RangeType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftFloat64RangeType_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqTurboshaftFloat64SetType {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqTurboshaftFloat64SetType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftFloat64SetType_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqTurboshaftFloat64Type {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqTurboshaftFloat64Type) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftFloat64Type_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqTurboshaftType {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqTurboshaftType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftType_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqTurboshaftWord32RangeType {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqTurboshaftWord32RangeType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftWord32RangeType_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqTurboshaftWord32SetType {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqTurboshaftWord32SetType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftWord32SetType_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqTurboshaftWord32Type {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqTurboshaftWord32Type) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftWord32Type_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqTurboshaftWord64RangeType {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqTurboshaftWord64RangeType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftWord64RangeType_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqTurboshaftWord64SetType {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqTurboshaftWord64SetType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftWord64SetType_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqTurboshaftWord64Type {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqTurboshaftWord64Type) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqTurboshaftWord64Type_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqUncompiledData {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqUncompiledData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqUncompiledData_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqUncompiledDataWithPreparseData {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqUncompiledDataWithPreparseData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqUncompiledDataWithPreparseData_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_c134 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqUncompiledDataWithPreparseDataAndJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqUncompiledDataWithPreparseDataAndJob_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_57af {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqUncompiledDataWithoutPreparseData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqUncompiledDataWithoutPreparseData_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_3914 {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqUncompiledDataWithoutPreparseDataWithJob) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqUncompiledDataWithoutPreparseDataWithJob_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqUninitializedHeapNumber {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqUninitializedHeapNumber) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqUninitializedHeapNumber_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmArray {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmArray_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmCapiFunctionData {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmCapiFunctionData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmCapiFunctionData_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmContinuationObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmContinuationObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmContinuationObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmCustomMap {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmCustomMap) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmCustomMap_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmCustomMapWrapper {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmCustomMapWrapper) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmCustomMapWrapper_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmExceptionTag {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmExceptionTag) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmExceptionTag_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmExportedFunctionData {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmExportedFunctionData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmExportedFunctionData_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmFastApiCallData {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmFastApiCallData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmFastApiCallData_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmFuncRef {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmFuncRef) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmFuncRef_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmFunctionData {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmFunctionData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmFunctionData_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmGlobalObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmGlobalObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmGlobalObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmImportData {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmImportData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmImportData_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmInstanceObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmInstanceObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmInstanceObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmInternalFunction {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmInternalFunction) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmInternalFunction_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmMemoryObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmMemoryObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmMemoryObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmModuleObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmModuleObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmModuleObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmResumeData {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmResumeData) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmResumeData_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmStackObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmStackObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmStackObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmStringViewIter {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmStringViewIter) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmStringViewIter_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmStruct {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmStruct) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmStruct_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmSuspenderObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmSuspenderObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmSuspenderObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmSuspendingObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmSuspendingObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmSuspendingObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmTableObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmTableObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmTableObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmTagObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmTagObject) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmTagObject_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWasmTypeInfo {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWasmTypeInfo) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWasmTypeInfo_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWeakArrayList {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWeakArrayList) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWeakArrayList_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWeakCell {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWeakCell) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWeakCell_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWeakFixedArray {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWeakFixedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWeakFixedArray_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TqWeakHomomorphicFixedArray {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TqWeakHomomorphicFixedArray) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TqWeakHomomorphicFixedArray_vtable)).delete)(__ptr);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ObjectPropertiesResult {
    pub __ptr_: *mut ObjectPropertiesResult,
}

impl rt::Destroy for unique_ptr_ObjectPropertiesResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ObjectPropertiesResult) { unique_ptr_ObjectPropertiesResult::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ObjectProperty {
    pub __ptr_: *mut ObjectProperty,
}

impl rt::Destroy for unique_ptr_ObjectProperty {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ObjectProperty) { unique_ptr_ObjectProperty::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_StackFrameResult {
    pub __ptr_: *mut StackFrameResult,
}

impl rt::Destroy for unique_ptr_StackFrameResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StackFrameResult) { unique_ptr_StackFrameResult::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_StructProperty {
    pub __ptr_: *mut StructProperty,
}

impl rt::Destroy for unique_ptr_StructProperty {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StructProperty) { unique_ptr_StructProperty::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqAccessCheckInfo {
    pub __ptr_: *mut TqAccessCheckInfo,
}

impl rt::Destroy for unique_ptr_TqAccessCheckInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqAccessCheckInfo) { unique_ptr_TqAccessCheckInfo::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqAccessorInfo {
    pub __ptr_: *mut TqAccessorInfo,
}

impl rt::Destroy for unique_ptr_TqAccessorInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqAccessorInfo) { unique_ptr_TqAccessorInfo::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqAliasedArgumentsEntry {
    pub __ptr_: *mut TqAliasedArgumentsEntry,
}

impl rt::Destroy for unique_ptr_TqAliasedArgumentsEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqAliasedArgumentsEntry) { unique_ptr_TqAliasedArgumentsEntry::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqArrayBoilerplateDescription {
    pub __ptr_: *mut TqArrayBoilerplateDescription,
}

impl rt::Destroy for unique_ptr_TqArrayBoilerplateDescription {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqArrayBoilerplateDescription) {
        unique_ptr_TqArrayBoilerplateDescription::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqArrayList {
    pub __ptr_: *mut TqArrayList,
}

impl rt::Destroy for unique_ptr_TqArrayList {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqArrayList) { unique_ptr_TqArrayList::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqAsyncGeneratorRequest {
    pub __ptr_: *mut TqAsyncGeneratorRequest,
}

impl rt::Destroy for unique_ptr_TqAsyncGeneratorRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqAsyncGeneratorRequest) { unique_ptr_TqAsyncGeneratorRequest::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqAsyncResumeTask {
    pub __ptr_: *mut TqAsyncResumeTask,
}

impl rt::Destroy for unique_ptr_TqAsyncResumeTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqAsyncResumeTask) { unique_ptr_TqAsyncResumeTask::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqAtomRegExpData {
    pub __ptr_: *mut TqAtomRegExpData,
}

impl rt::Destroy for unique_ptr_TqAtomRegExpData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqAtomRegExpData) { unique_ptr_TqAtomRegExpData::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqBreakPoint {
    pub __ptr_: *mut TqBreakPoint,
}

impl rt::Destroy for unique_ptr_TqBreakPoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqBreakPoint) { unique_ptr_TqBreakPoint::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqBreakPointInfo {
    pub __ptr_: *mut TqBreakPointInfo,
}

impl rt::Destroy for unique_ptr_TqBreakPointInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqBreakPointInfo) { unique_ptr_TqBreakPointInfo::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqByteArray {
    pub __ptr_: *mut TqByteArray,
}

impl rt::Destroy for unique_ptr_TqByteArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqByteArray) { unique_ptr_TqByteArray::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqBytecodeArray {
    pub __ptr_: *mut TqBytecodeArray,
}

impl rt::Destroy for unique_ptr_TqBytecodeArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqBytecodeArray) { unique_ptr_TqBytecodeArray::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqBytecodeWrapper {
    pub __ptr_: *mut TqBytecodeWrapper,
}

impl rt::Destroy for unique_ptr_TqBytecodeWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqBytecodeWrapper) { unique_ptr_TqBytecodeWrapper::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqCallSiteInfo {
    pub __ptr_: *mut TqCallSiteInfo,
}

impl rt::Destroy for unique_ptr_TqCallSiteInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqCallSiteInfo) { unique_ptr_TqCallSiteInfo::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqCallableTask {
    pub __ptr_: *mut TqCallableTask,
}

impl rt::Destroy for unique_ptr_TqCallableTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqCallableTask) { unique_ptr_TqCallableTask::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqCallbackTask {
    pub __ptr_: *mut TqCallbackTask,
}

impl rt::Destroy for unique_ptr_TqCallbackTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqCallbackTask) { unique_ptr_TqCallbackTask::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqCell {
    pub __ptr_: *mut TqCell,
}

impl rt::Destroy for unique_ptr_TqCell {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqCell) { unique_ptr_TqCell::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqClassBoilerplate {
    pub __ptr_: *mut TqClassBoilerplate,
}

impl rt::Destroy for unique_ptr_TqClassBoilerplate {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqClassBoilerplate) { unique_ptr_TqClassBoilerplate::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqClosureFeedbackCellArray {
    pub __ptr_: *mut TqClosureFeedbackCellArray,
}

impl rt::Destroy for unique_ptr_TqClosureFeedbackCellArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqClosureFeedbackCellArray) {
        unique_ptr_TqClosureFeedbackCellArray::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqConsString {
    pub __ptr_: *mut TqConsString,
}

impl rt::Destroy for unique_ptr_TqConsString {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqConsString) { unique_ptr_TqConsString::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqContext {
    pub __ptr_: *mut TqContext,
}

impl rt::Destroy for unique_ptr_TqContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqContext) { unique_ptr_TqContext::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqContextCell {
    pub __ptr_: *mut TqContextCell,
}

impl rt::Destroy for unique_ptr_TqContextCell {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqContextCell) { unique_ptr_TqContextCell::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqCoverageInfo {
    pub __ptr_: *mut TqCoverageInfo,
}

impl rt::Destroy for unique_ptr_TqCoverageInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqCoverageInfo) { unique_ptr_TqCoverageInfo::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqCppGCManagedBase {
    pub __ptr_: *mut TqCppGCManagedBase,
}

impl rt::Destroy for unique_ptr_TqCppGCManagedBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqCppGCManagedBase) { unique_ptr_TqCppGCManagedBase::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqCppHeapExternalObject {
    pub __ptr_: *mut TqCppHeapExternalObject,
}

impl rt::Destroy for unique_ptr_TqCppHeapExternalObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqCppHeapExternalObject) { unique_ptr_TqCppHeapExternalObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqDataHandler {
    pub __ptr_: *mut TqDataHandler,
}

impl rt::Destroy for unique_ptr_TqDataHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqDataHandler) { unique_ptr_TqDataHandler::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqDebugInfo {
    pub __ptr_: *mut TqDebugInfo,
}

impl rt::Destroy for unique_ptr_TqDebugInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqDebugInfo) { unique_ptr_TqDebugInfo::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqDebugScriptScopeInfo {
    pub __ptr_: *mut TqDebugScriptScopeInfo,
}

impl rt::Destroy for unique_ptr_TqDebugScriptScopeInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqDebugScriptScopeInfo) { unique_ptr_TqDebugScriptScopeInfo::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqDescriptorArray {
    pub __ptr_: *mut TqDescriptorArray,
}

impl rt::Destroy for unique_ptr_TqDescriptorArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqDescriptorArray) { unique_ptr_TqDescriptorArray::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqDictionaryTemplateInfo {
    pub __ptr_: *mut TqDictionaryTemplateInfo,
}

impl rt::Destroy for unique_ptr_TqDictionaryTemplateInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqDictionaryTemplateInfo) {
        unique_ptr_TqDictionaryTemplateInfo::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqEmbedderDataArray {
    pub __ptr_: *mut TqEmbedderDataArray,
}

impl rt::Destroy for unique_ptr_TqEmbedderDataArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqEmbedderDataArray) { unique_ptr_TqEmbedderDataArray::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqEnumCache {
    pub __ptr_: *mut TqEnumCache,
}

impl rt::Destroy for unique_ptr_TqEnumCache {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqEnumCache) { unique_ptr_TqEnumCache::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqErrorStackData {
    pub __ptr_: *mut TqErrorStackData,
}

impl rt::Destroy for unique_ptr_TqErrorStackData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqErrorStackData) { unique_ptr_TqErrorStackData::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqExposedTrustedObject {
    pub __ptr_: *mut TqExposedTrustedObject,
}

impl rt::Destroy for unique_ptr_TqExposedTrustedObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqExposedTrustedObject) { unique_ptr_TqExposedTrustedObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqExternalOneByteString {
    pub __ptr_: *mut TqExternalOneByteString,
}

impl rt::Destroy for unique_ptr_TqExternalOneByteString {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqExternalOneByteString) { unique_ptr_TqExternalOneByteString::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqExternalTwoByteString {
    pub __ptr_: *mut TqExternalTwoByteString,
}

impl rt::Destroy for unique_ptr_TqExternalTwoByteString {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqExternalTwoByteString) { unique_ptr_TqExternalTwoByteString::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqFeedbackCell {
    pub __ptr_: *mut TqFeedbackCell,
}

impl rt::Destroy for unique_ptr_TqFeedbackCell {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqFeedbackCell) { unique_ptr_TqFeedbackCell::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqFeedbackMetadata {
    pub __ptr_: *mut TqFeedbackMetadata,
}

impl rt::Destroy for unique_ptr_TqFeedbackMetadata {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqFeedbackMetadata) { unique_ptr_TqFeedbackMetadata::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqFeedbackVector {
    pub __ptr_: *mut TqFeedbackVector,
}

impl rt::Destroy for unique_ptr_TqFeedbackVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqFeedbackVector) { unique_ptr_TqFeedbackVector::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqFixedArray {
    pub __ptr_: *mut TqFixedArray,
}

impl rt::Destroy for unique_ptr_TqFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqFixedArray) { unique_ptr_TqFixedArray::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqFixedArrayBase {
    pub __ptr_: *mut TqFixedArrayBase,
}

impl rt::Destroy for unique_ptr_TqFixedArrayBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqFixedArrayBase) { unique_ptr_TqFixedArrayBase::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqFixedDoubleArray {
    pub __ptr_: *mut TqFixedDoubleArray,
}

impl rt::Destroy for unique_ptr_TqFixedDoubleArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqFixedDoubleArray) { unique_ptr_TqFixedDoubleArray::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqForInEnumeratorHolder {
    pub __ptr_: *mut TqForInEnumeratorHolder,
}

impl rt::Destroy for unique_ptr_TqForInEnumeratorHolder {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqForInEnumeratorHolder) { unique_ptr_TqForInEnumeratorHolder::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqForeign {
    pub __ptr_: *mut TqForeign,
}

impl rt::Destroy for unique_ptr_TqForeign {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqForeign) { unique_ptr_TqForeign::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqFunctionTemplateInfo {
    pub __ptr_: *mut TqFunctionTemplateInfo,
}

impl rt::Destroy for unique_ptr_TqFunctionTemplateInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqFunctionTemplateInfo) { unique_ptr_TqFunctionTemplateInfo::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqFunctionTemplateRareData {
    pub __ptr_: *mut TqFunctionTemplateRareData,
}

impl rt::Destroy for unique_ptr_TqFunctionTemplateRareData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqFunctionTemplateRareData) {
        unique_ptr_TqFunctionTemplateRareData::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqHeapNumber {
    pub __ptr_: *mut TqHeapNumber,
}

impl rt::Destroy for unique_ptr_TqHeapNumber {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqHeapNumber) { unique_ptr_TqHeapNumber::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqHeapObject {
    pub __ptr_: *mut TqHeapObject,
}

impl rt::Destroy for unique_ptr_TqHeapObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqHeapObject) { unique_ptr_TqHeapObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqInterceptorInfo {
    pub __ptr_: *mut TqInterceptorInfo,
}

impl rt::Destroy for unique_ptr_TqInterceptorInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqInterceptorInfo) { unique_ptr_TqInterceptorInfo::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqInterpreterData {
    pub __ptr_: *mut TqInterpreterData,
}

impl rt::Destroy for unique_ptr_TqInterpreterData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqInterpreterData) { unique_ptr_TqInterpreterData::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqIrRegExpData {
    pub __ptr_: *mut TqIrRegExpData,
}

impl rt::Destroy for unique_ptr_TqIrRegExpData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqIrRegExpData) { unique_ptr_TqIrRegExpData::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSAPIObjectWithEmbedderSlots {
    pub __ptr_: *mut TqJSAPIObjectWithEmbedderSlots,
}

impl rt::Destroy for unique_ptr_TqJSAPIObjectWithEmbedderSlots {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSAPIObjectWithEmbedderSlots) {
        unique_ptr_TqJSAPIObjectWithEmbedderSlots::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSArgumentsObject {
    pub __ptr_: *mut TqJSArgumentsObject,
}

impl rt::Destroy for unique_ptr_TqJSArgumentsObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSArgumentsObject) { unique_ptr_TqJSArgumentsObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSArray {
    pub __ptr_: *mut TqJSArray,
}

impl rt::Destroy for unique_ptr_TqJSArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSArray) { unique_ptr_TqJSArray::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSArrayBuffer {
    pub __ptr_: *mut TqJSArrayBuffer,
}

impl rt::Destroy for unique_ptr_TqJSArrayBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSArrayBuffer) { unique_ptr_TqJSArrayBuffer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSArrayBufferView {
    pub __ptr_: *mut TqJSArrayBufferView,
}

impl rt::Destroy for unique_ptr_TqJSArrayBufferView {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSArrayBufferView) { unique_ptr_TqJSArrayBufferView::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSArrayIterator {
    pub __ptr_: *mut TqJSArrayIterator,
}

impl rt::Destroy for unique_ptr_TqJSArrayIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSArrayIterator) { unique_ptr_TqJSArrayIterator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSAsyncDisposableStack {
    pub __ptr_: *mut TqJSAsyncDisposableStack,
}

impl rt::Destroy for unique_ptr_TqJSAsyncDisposableStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSAsyncDisposableStack) {
        unique_ptr_TqJSAsyncDisposableStack::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSAsyncFromSyncIterator {
    pub __ptr_: *mut TqJSAsyncFromSyncIterator,
}

impl rt::Destroy for unique_ptr_TqJSAsyncFromSyncIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSAsyncFromSyncIterator) {
        unique_ptr_TqJSAsyncFromSyncIterator::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSAsyncFunctionObject {
    pub __ptr_: *mut TqJSAsyncFunctionObject,
}

impl rt::Destroy for unique_ptr_TqJSAsyncFunctionObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSAsyncFunctionObject) { unique_ptr_TqJSAsyncFunctionObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSAsyncGeneratorObject {
    pub __ptr_: *mut TqJSAsyncGeneratorObject,
}

impl rt::Destroy for unique_ptr_TqJSAsyncGeneratorObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSAsyncGeneratorObject) {
        unique_ptr_TqJSAsyncGeneratorObject::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSBoundFunction {
    pub __ptr_: *mut TqJSBoundFunction,
}

impl rt::Destroy for unique_ptr_TqJSBoundFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSBoundFunction) { unique_ptr_TqJSBoundFunction::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSCollator {
    pub __ptr_: *mut TqJSCollator,
}

impl rt::Destroy for unique_ptr_TqJSCollator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSCollator) { unique_ptr_TqJSCollator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSCollection {
    pub __ptr_: *mut TqJSCollection,
}

impl rt::Destroy for unique_ptr_TqJSCollection {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSCollection) { unique_ptr_TqJSCollection::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSCollectionIterator {
    pub __ptr_: *mut TqJSCollectionIterator,
}

impl rt::Destroy for unique_ptr_TqJSCollectionIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSCollectionIterator) { unique_ptr_TqJSCollectionIterator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSCustomElementsObject {
    pub __ptr_: *mut TqJSCustomElementsObject,
}

impl rt::Destroy for unique_ptr_TqJSCustomElementsObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSCustomElementsObject) {
        unique_ptr_TqJSCustomElementsObject::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSDataView {
    pub __ptr_: *mut TqJSDataView,
}

impl rt::Destroy for unique_ptr_TqJSDataView {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSDataView) { unique_ptr_TqJSDataView::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSDataViewOrRabGsabDataView {
    pub __ptr_: *mut TqJSDataViewOrRabGsabDataView,
}

impl rt::Destroy for unique_ptr_TqJSDataViewOrRabGsabDataView {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSDataViewOrRabGsabDataView) {
        unique_ptr_TqJSDataViewOrRabGsabDataView::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSDate {
    pub __ptr_: *mut TqJSDate,
}

impl rt::Destroy for unique_ptr_TqJSDate {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSDate) { unique_ptr_TqJSDate::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSDateTimeFormat {
    pub __ptr_: *mut TqJSDateTimeFormat,
}

impl rt::Destroy for unique_ptr_TqJSDateTimeFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSDateTimeFormat) { unique_ptr_TqJSDateTimeFormat::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSDeferredModuleNamespace {
    pub __ptr_: *mut TqJSDeferredModuleNamespace,
}

impl rt::Destroy for unique_ptr_TqJSDeferredModuleNamespace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSDeferredModuleNamespace) {
        unique_ptr_TqJSDeferredModuleNamespace::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSDetachedTypedArray {
    pub __ptr_: *mut TqJSDetachedTypedArray,
}

impl rt::Destroy for unique_ptr_TqJSDetachedTypedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSDetachedTypedArray) { unique_ptr_TqJSDetachedTypedArray::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSDisplayNames {
    pub __ptr_: *mut TqJSDisplayNames,
}

impl rt::Destroy for unique_ptr_TqJSDisplayNames {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSDisplayNames) { unique_ptr_TqJSDisplayNames::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSDisposableStackBase {
    pub __ptr_: *mut TqJSDisposableStackBase,
}

impl rt::Destroy for unique_ptr_TqJSDisposableStackBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSDisposableStackBase) { unique_ptr_TqJSDisposableStackBase::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSDurationFormat {
    pub __ptr_: *mut TqJSDurationFormat,
}

impl rt::Destroy for unique_ptr_TqJSDurationFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSDurationFormat) { unique_ptr_TqJSDurationFormat::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSExternalObject {
    pub __ptr_: *mut TqJSExternalObject,
}

impl rt::Destroy for unique_ptr_TqJSExternalObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSExternalObject) { unique_ptr_TqJSExternalObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSFinalizationRegistry {
    pub __ptr_: *mut TqJSFinalizationRegistry,
}

impl rt::Destroy for unique_ptr_TqJSFinalizationRegistry {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSFinalizationRegistry) {
        unique_ptr_TqJSFinalizationRegistry::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSFunction {
    pub __ptr_: *mut TqJSFunction,
}

impl rt::Destroy for unique_ptr_TqJSFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSFunction) { unique_ptr_TqJSFunction::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_30c3 {
    pub __ptr_: *mut TqJSFunctionOrBoundFunctionOrWrappedFunction,
}

impl rt::Destroy for unique_ptr_30c3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_30c3) { unique_ptr_30c3::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSFunctionWithPrototype {
    pub __ptr_: *mut TqJSFunctionWithPrototype,
}

impl rt::Destroy for unique_ptr_TqJSFunctionWithPrototype {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSFunctionWithPrototype) {
        unique_ptr_TqJSFunctionWithPrototype::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSFunctionWithoutPrototype {
    pub __ptr_: *mut TqJSFunctionWithoutPrototype,
}

impl rt::Destroy for unique_ptr_TqJSFunctionWithoutPrototype {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSFunctionWithoutPrototype) {
        unique_ptr_TqJSFunctionWithoutPrototype::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSGeneratorObject {
    pub __ptr_: *mut TqJSGeneratorObject,
}

impl rt::Destroy for unique_ptr_TqJSGeneratorObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSGeneratorObject) { unique_ptr_TqJSGeneratorObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSGlobalObject {
    pub __ptr_: *mut TqJSGlobalObject,
}

impl rt::Destroy for unique_ptr_TqJSGlobalObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSGlobalObject) { unique_ptr_TqJSGlobalObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSGlobalProxy {
    pub __ptr_: *mut TqJSGlobalProxy,
}

impl rt::Destroy for unique_ptr_TqJSGlobalProxy {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSGlobalProxy) { unique_ptr_TqJSGlobalProxy::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSIteratorConcatHelper {
    pub __ptr_: *mut TqJSIteratorConcatHelper,
}

impl rt::Destroy for unique_ptr_TqJSIteratorConcatHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSIteratorConcatHelper) {
        unique_ptr_TqJSIteratorConcatHelper::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSIteratorDropHelper {
    pub __ptr_: *mut TqJSIteratorDropHelper,
}

impl rt::Destroy for unique_ptr_TqJSIteratorDropHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSIteratorDropHelper) { unique_ptr_TqJSIteratorDropHelper::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSIteratorFilterHelper {
    pub __ptr_: *mut TqJSIteratorFilterHelper,
}

impl rt::Destroy for unique_ptr_TqJSIteratorFilterHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSIteratorFilterHelper) {
        unique_ptr_TqJSIteratorFilterHelper::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSIteratorFlatMapHelper {
    pub __ptr_: *mut TqJSIteratorFlatMapHelper,
}

impl rt::Destroy for unique_ptr_TqJSIteratorFlatMapHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSIteratorFlatMapHelper) {
        unique_ptr_TqJSIteratorFlatMapHelper::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSIteratorHelper {
    pub __ptr_: *mut TqJSIteratorHelper,
}

impl rt::Destroy for unique_ptr_TqJSIteratorHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSIteratorHelper) { unique_ptr_TqJSIteratorHelper::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSIteratorHelperSimple {
    pub __ptr_: *mut TqJSIteratorHelperSimple,
}

impl rt::Destroy for unique_ptr_TqJSIteratorHelperSimple {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSIteratorHelperSimple) {
        unique_ptr_TqJSIteratorHelperSimple::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSIteratorMapHelper {
    pub __ptr_: *mut TqJSIteratorMapHelper,
}

impl rt::Destroy for unique_ptr_TqJSIteratorMapHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSIteratorMapHelper) { unique_ptr_TqJSIteratorMapHelper::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSIteratorTakeHelper {
    pub __ptr_: *mut TqJSIteratorTakeHelper,
}

impl rt::Destroy for unique_ptr_TqJSIteratorTakeHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSIteratorTakeHelper) { unique_ptr_TqJSIteratorTakeHelper::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSIteratorZipHelper {
    pub __ptr_: *mut TqJSIteratorZipHelper,
}

impl rt::Destroy for unique_ptr_TqJSIteratorZipHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSIteratorZipHelper) { unique_ptr_TqJSIteratorZipHelper::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSIteratorZipKeyedHelper {
    pub __ptr_: *mut TqJSIteratorZipKeyedHelper,
}

impl rt::Destroy for unique_ptr_TqJSIteratorZipKeyedHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSIteratorZipKeyedHelper) {
        unique_ptr_TqJSIteratorZipKeyedHelper::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSListFormat {
    pub __ptr_: *mut TqJSListFormat,
}

impl rt::Destroy for unique_ptr_TqJSListFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSListFormat) { unique_ptr_TqJSListFormat::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSLocale {
    pub __ptr_: *mut TqJSLocale,
}

impl rt::Destroy for unique_ptr_TqJSLocale {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSLocale) { unique_ptr_TqJSLocale::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSMap {
    pub __ptr_: *mut TqJSMap,
}

impl rt::Destroy for unique_ptr_TqJSMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSMap) { unique_ptr_TqJSMap::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSMapIterator {
    pub __ptr_: *mut TqJSMapIterator,
}

impl rt::Destroy for unique_ptr_TqJSMapIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSMapIterator) { unique_ptr_TqJSMapIterator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSMessageObject {
    pub __ptr_: *mut TqJSMessageObject,
}

impl rt::Destroy for unique_ptr_TqJSMessageObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSMessageObject) { unique_ptr_TqJSMessageObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSModuleNamespace {
    pub __ptr_: *mut TqJSModuleNamespace,
}

impl rt::Destroy for unique_ptr_TqJSModuleNamespace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSModuleNamespace) { unique_ptr_TqJSModuleNamespace::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSNumberFormat {
    pub __ptr_: *mut TqJSNumberFormat,
}

impl rt::Destroy for unique_ptr_TqJSNumberFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSNumberFormat) { unique_ptr_TqJSNumberFormat::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSObject {
    pub __ptr_: *mut TqJSObject,
}

impl rt::Destroy for unique_ptr_TqJSObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSObject) { unique_ptr_TqJSObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSObjectWithEmbedderSlots {
    pub __ptr_: *mut TqJSObjectWithEmbedderSlots,
}

impl rt::Destroy for unique_ptr_TqJSObjectWithEmbedderSlots {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSObjectWithEmbedderSlots) {
        unique_ptr_TqJSObjectWithEmbedderSlots::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSPluralRules {
    pub __ptr_: *mut TqJSPluralRules,
}

impl rt::Destroy for unique_ptr_TqJSPluralRules {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSPluralRules) { unique_ptr_TqJSPluralRules::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSPrimitiveWrapper {
    pub __ptr_: *mut TqJSPrimitiveWrapper,
}

impl rt::Destroy for unique_ptr_TqJSPrimitiveWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSPrimitiveWrapper) { unique_ptr_TqJSPrimitiveWrapper::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSPromise {
    pub __ptr_: *mut TqJSPromise,
}

impl rt::Destroy for unique_ptr_TqJSPromise {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSPromise) { unique_ptr_TqJSPromise::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSProxy {
    pub __ptr_: *mut TqJSProxy,
}

impl rt::Destroy for unique_ptr_TqJSProxy {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSProxy) { unique_ptr_TqJSProxy::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSRabGsabDataView {
    pub __ptr_: *mut TqJSRabGsabDataView,
}

impl rt::Destroy for unique_ptr_TqJSRabGsabDataView {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSRabGsabDataView) { unique_ptr_TqJSRabGsabDataView::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSRawJson {
    pub __ptr_: *mut TqJSRawJson,
}

impl rt::Destroy for unique_ptr_TqJSRawJson {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSRawJson) { unique_ptr_TqJSRawJson::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSReceiver {
    pub __ptr_: *mut TqJSReceiver,
}

impl rt::Destroy for unique_ptr_TqJSReceiver {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSReceiver) { unique_ptr_TqJSReceiver::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSRegExp {
    pub __ptr_: *mut TqJSRegExp,
}

impl rt::Destroy for unique_ptr_TqJSRegExp {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSRegExp) { unique_ptr_TqJSRegExp::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSRegExpStringIterator {
    pub __ptr_: *mut TqJSRegExpStringIterator,
}

impl rt::Destroy for unique_ptr_TqJSRegExpStringIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSRegExpStringIterator) {
        unique_ptr_TqJSRegExpStringIterator::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSRelativeTimeFormat {
    pub __ptr_: *mut TqJSRelativeTimeFormat,
}

impl rt::Destroy for unique_ptr_TqJSRelativeTimeFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSRelativeTimeFormat) { unique_ptr_TqJSRelativeTimeFormat::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSSegmentIterator {
    pub __ptr_: *mut TqJSSegmentIterator,
}

impl rt::Destroy for unique_ptr_TqJSSegmentIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSSegmentIterator) { unique_ptr_TqJSSegmentIterator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSSegmenter {
    pub __ptr_: *mut TqJSSegmenter,
}

impl rt::Destroy for unique_ptr_TqJSSegmenter {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSSegmenter) { unique_ptr_TqJSSegmenter::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSSegments {
    pub __ptr_: *mut TqJSSegments,
}

impl rt::Destroy for unique_ptr_TqJSSegments {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSSegments) { unique_ptr_TqJSSegments::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSSet {
    pub __ptr_: *mut TqJSSet,
}

impl rt::Destroy for unique_ptr_TqJSSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSSet) { unique_ptr_TqJSSet::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSSetIterator {
    pub __ptr_: *mut TqJSSetIterator,
}

impl rt::Destroy for unique_ptr_TqJSSetIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSSetIterator) { unique_ptr_TqJSSetIterator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSShadowRealm {
    pub __ptr_: *mut TqJSShadowRealm,
}

impl rt::Destroy for unique_ptr_TqJSShadowRealm {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSShadowRealm) { unique_ptr_TqJSShadowRealm::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSSpecialObject {
    pub __ptr_: *mut TqJSSpecialObject,
}

impl rt::Destroy for unique_ptr_TqJSSpecialObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSSpecialObject) { unique_ptr_TqJSSpecialObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSStringIterator {
    pub __ptr_: *mut TqJSStringIterator,
}

impl rt::Destroy for unique_ptr_TqJSStringIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSStringIterator) { unique_ptr_TqJSStringIterator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSSyncDisposableStack {
    pub __ptr_: *mut TqJSSyncDisposableStack,
}

impl rt::Destroy for unique_ptr_TqJSSyncDisposableStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSSyncDisposableStack) { unique_ptr_TqJSSyncDisposableStack::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSTemporalDuration {
    pub __ptr_: *mut TqJSTemporalDuration,
}

impl rt::Destroy for unique_ptr_TqJSTemporalDuration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSTemporalDuration) { unique_ptr_TqJSTemporalDuration::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSTemporalInstant {
    pub __ptr_: *mut TqJSTemporalInstant,
}

impl rt::Destroy for unique_ptr_TqJSTemporalInstant {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSTemporalInstant) { unique_ptr_TqJSTemporalInstant::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSTemporalPlainDate {
    pub __ptr_: *mut TqJSTemporalPlainDate,
}

impl rt::Destroy for unique_ptr_TqJSTemporalPlainDate {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSTemporalPlainDate) { unique_ptr_TqJSTemporalPlainDate::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSTemporalPlainDateTime {
    pub __ptr_: *mut TqJSTemporalPlainDateTime,
}

impl rt::Destroy for unique_ptr_TqJSTemporalPlainDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSTemporalPlainDateTime) {
        unique_ptr_TqJSTemporalPlainDateTime::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSTemporalPlainMonthDay {
    pub __ptr_: *mut TqJSTemporalPlainMonthDay,
}

impl rt::Destroy for unique_ptr_TqJSTemporalPlainMonthDay {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSTemporalPlainMonthDay) {
        unique_ptr_TqJSTemporalPlainMonthDay::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSTemporalPlainTime {
    pub __ptr_: *mut TqJSTemporalPlainTime,
}

impl rt::Destroy for unique_ptr_TqJSTemporalPlainTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSTemporalPlainTime) { unique_ptr_TqJSTemporalPlainTime::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSTemporalPlainYearMonth {
    pub __ptr_: *mut TqJSTemporalPlainYearMonth,
}

impl rt::Destroy for unique_ptr_TqJSTemporalPlainYearMonth {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSTemporalPlainYearMonth) {
        unique_ptr_TqJSTemporalPlainYearMonth::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSTemporalZonedDateTime {
    pub __ptr_: *mut TqJSTemporalZonedDateTime,
}

impl rt::Destroy for unique_ptr_TqJSTemporalZonedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSTemporalZonedDateTime) {
        unique_ptr_TqJSTemporalZonedDateTime::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSTypedArray {
    pub __ptr_: *mut TqJSTypedArray,
}

impl rt::Destroy for unique_ptr_TqJSTypedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSTypedArray) { unique_ptr_TqJSTypedArray::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSV8BreakIterator {
    pub __ptr_: *mut TqJSV8BreakIterator,
}

impl rt::Destroy for unique_ptr_TqJSV8BreakIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSV8BreakIterator) { unique_ptr_TqJSV8BreakIterator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSValidIteratorWrapper {
    pub __ptr_: *mut TqJSValidIteratorWrapper,
}

impl rt::Destroy for unique_ptr_TqJSValidIteratorWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSValidIteratorWrapper) {
        unique_ptr_TqJSValidIteratorWrapper::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSWeakCollection {
    pub __ptr_: *mut TqJSWeakCollection,
}

impl rt::Destroy for unique_ptr_TqJSWeakCollection {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSWeakCollection) { unique_ptr_TqJSWeakCollection::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSWeakMap {
    pub __ptr_: *mut TqJSWeakMap,
}

impl rt::Destroy for unique_ptr_TqJSWeakMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSWeakMap) { unique_ptr_TqJSWeakMap::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSWeakRef {
    pub __ptr_: *mut TqJSWeakRef,
}

impl rt::Destroy for unique_ptr_TqJSWeakRef {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSWeakRef) { unique_ptr_TqJSWeakRef::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSWeakSet {
    pub __ptr_: *mut TqJSWeakSet,
}

impl rt::Destroy for unique_ptr_TqJSWeakSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSWeakSet) { unique_ptr_TqJSWeakSet::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqJSWrappedFunction {
    pub __ptr_: *mut TqJSWrappedFunction,
}

impl rt::Destroy for unique_ptr_TqJSWrappedFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqJSWrappedFunction) { unique_ptr_TqJSWrappedFunction::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqMap {
    pub __ptr_: *mut TqMap,
}

impl rt::Destroy for unique_ptr_TqMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqMap) { unique_ptr_TqMap::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqMegaDomHandler {
    pub __ptr_: *mut TqMegaDomHandler,
}

impl rt::Destroy for unique_ptr_TqMegaDomHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqMegaDomHandler) { unique_ptr_TqMegaDomHandler::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqMicrotask {
    pub __ptr_: *mut TqMicrotask,
}

impl rt::Destroy for unique_ptr_TqMicrotask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqMicrotask) { unique_ptr_TqMicrotask::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqModule {
    pub __ptr_: *mut TqModule,
}

impl rt::Destroy for unique_ptr_TqModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqModule) { unique_ptr_TqModule::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqModuleRequest {
    pub __ptr_: *mut TqModuleRequest,
}

impl rt::Destroy for unique_ptr_TqModuleRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqModuleRequest) { unique_ptr_TqModuleRequest::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqName {
    pub __ptr_: *mut TqName,
}

impl rt::Destroy for unique_ptr_TqName {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqName) { unique_ptr_TqName::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqObject {
    pub __ptr_: *mut TqObject,
}

impl rt::Destroy for unique_ptr_TqObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqObject) { unique_ptr_TqObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqObjectBoilerplateDescription {
    pub __ptr_: *mut TqObjectBoilerplateDescription,
}

impl rt::Destroy for unique_ptr_TqObjectBoilerplateDescription {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqObjectBoilerplateDescription) {
        unique_ptr_TqObjectBoilerplateDescription::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqObjectTemplateInfo {
    pub __ptr_: *mut TqObjectTemplateInfo,
}

impl rt::Destroy for unique_ptr_TqObjectTemplateInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqObjectTemplateInfo) { unique_ptr_TqObjectTemplateInfo::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqOddball {
    pub __ptr_: *mut TqOddball,
}

impl rt::Destroy for unique_ptr_TqOddball {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqOddball) { unique_ptr_TqOddball::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqOnHeapBasicBlockProfilerData {
    pub __ptr_: *mut TqOnHeapBasicBlockProfilerData,
}

impl rt::Destroy for unique_ptr_TqOnHeapBasicBlockProfilerData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqOnHeapBasicBlockProfilerData) {
        unique_ptr_TqOnHeapBasicBlockProfilerData::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqPreparseData {
    pub __ptr_: *mut TqPreparseData,
}

impl rt::Destroy for unique_ptr_TqPreparseData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPreparseData) { unique_ptr_TqPreparseData::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqPrimitiveHeapObject {
    pub __ptr_: *mut TqPrimitiveHeapObject,
}

impl rt::Destroy for unique_ptr_TqPrimitiveHeapObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPrimitiveHeapObject) { unique_ptr_TqPrimitiveHeapObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqPromiseCapability {
    pub __ptr_: *mut TqPromiseCapability,
}

impl rt::Destroy for unique_ptr_TqPromiseCapability {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPromiseCapability) { unique_ptr_TqPromiseCapability::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqPromiseFulfillReactionJobTask {
    pub __ptr_: *mut TqPromiseFulfillReactionJobTask,
}

impl rt::Destroy for unique_ptr_TqPromiseFulfillReactionJobTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPromiseFulfillReactionJobTask) {
        unique_ptr_TqPromiseFulfillReactionJobTask::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqPromiseReaction {
    pub __ptr_: *mut TqPromiseReaction,
}

impl rt::Destroy for unique_ptr_TqPromiseReaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPromiseReaction) { unique_ptr_TqPromiseReaction::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqPromiseReactionJobTask {
    pub __ptr_: *mut TqPromiseReactionJobTask,
}

impl rt::Destroy for unique_ptr_TqPromiseReactionJobTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPromiseReactionJobTask) {
        unique_ptr_TqPromiseReactionJobTask::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqPromiseRejectReactionJobTask {
    pub __ptr_: *mut TqPromiseRejectReactionJobTask,
}

impl rt::Destroy for unique_ptr_TqPromiseRejectReactionJobTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPromiseRejectReactionJobTask) {
        unique_ptr_TqPromiseRejectReactionJobTask::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqPromiseResolveThenableJobTask {
    pub __ptr_: *mut TqPromiseResolveThenableJobTask,
}

impl rt::Destroy for unique_ptr_TqPromiseResolveThenableJobTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPromiseResolveThenableJobTask) {
        unique_ptr_TqPromiseResolveThenableJobTask::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqPropertyArray {
    pub __ptr_: *mut TqPropertyArray,
}

impl rt::Destroy for unique_ptr_TqPropertyArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPropertyArray) { unique_ptr_TqPropertyArray::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqPropertyCell {
    pub __ptr_: *mut TqPropertyCell,
}

impl rt::Destroy for unique_ptr_TqPropertyCell {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPropertyCell) { unique_ptr_TqPropertyCell::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqPropertyDescriptorObject {
    pub __ptr_: *mut TqPropertyDescriptorObject,
}

impl rt::Destroy for unique_ptr_TqPropertyDescriptorObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPropertyDescriptorObject) {
        unique_ptr_TqPropertyDescriptorObject::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqProtectedFixedArray {
    pub __ptr_: *mut TqProtectedFixedArray,
}

impl rt::Destroy for unique_ptr_TqProtectedFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqProtectedFixedArray) { unique_ptr_TqProtectedFixedArray::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqProtectedWeakFixedArray {
    pub __ptr_: *mut TqProtectedWeakFixedArray,
}

impl rt::Destroy for unique_ptr_TqProtectedWeakFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqProtectedWeakFixedArray) {
        unique_ptr_TqProtectedWeakFixedArray::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqPrototypeInfo {
    pub __ptr_: *mut TqPrototypeInfo,
}

impl rt::Destroy for unique_ptr_TqPrototypeInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPrototypeInfo) { unique_ptr_TqPrototypeInfo::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqPrototypeSharedClosureInfo {
    pub __ptr_: *mut TqPrototypeSharedClosureInfo,
}

impl rt::Destroy for unique_ptr_TqPrototypeSharedClosureInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqPrototypeSharedClosureInfo) {
        unique_ptr_TqPrototypeSharedClosureInfo::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqRegExpBoilerplateDescription {
    pub __ptr_: *mut TqRegExpBoilerplateDescription,
}

impl rt::Destroy for unique_ptr_TqRegExpBoilerplateDescription {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqRegExpBoilerplateDescription) {
        unique_ptr_TqRegExpBoilerplateDescription::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqRegExpData {
    pub __ptr_: *mut TqRegExpData,
}

impl rt::Destroy for unique_ptr_TqRegExpData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqRegExpData) { unique_ptr_TqRegExpData::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqRegExpDataWrapper {
    pub __ptr_: *mut TqRegExpDataWrapper,
}

impl rt::Destroy for unique_ptr_TqRegExpDataWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqRegExpDataWrapper) { unique_ptr_TqRegExpDataWrapper::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqRegExpMatchInfo {
    pub __ptr_: *mut TqRegExpMatchInfo,
}

impl rt::Destroy for unique_ptr_TqRegExpMatchInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqRegExpMatchInfo) { unique_ptr_TqRegExpMatchInfo::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqScopeInfo {
    pub __ptr_: *mut TqScopeInfo,
}

impl rt::Destroy for unique_ptr_TqScopeInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqScopeInfo) { unique_ptr_TqScopeInfo::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqScript {
    pub __ptr_: *mut TqScript,
}

impl rt::Destroy for unique_ptr_TqScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqScript) { unique_ptr_TqScript::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqScriptContextTable {
    pub __ptr_: *mut TqScriptContextTable,
}

impl rt::Destroy for unique_ptr_TqScriptContextTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqScriptContextTable) { unique_ptr_TqScriptContextTable::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqScriptOrModule {
    pub __ptr_: *mut TqScriptOrModule,
}

impl rt::Destroy for unique_ptr_TqScriptOrModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqScriptOrModule) { unique_ptr_TqScriptOrModule::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqSeqOneByteString {
    pub __ptr_: *mut TqSeqOneByteString,
}

impl rt::Destroy for unique_ptr_TqSeqOneByteString {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSeqOneByteString) { unique_ptr_TqSeqOneByteString::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqSeqTwoByteString {
    pub __ptr_: *mut TqSeqTwoByteString,
}

impl rt::Destroy for unique_ptr_TqSeqTwoByteString {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSeqTwoByteString) { unique_ptr_TqSeqTwoByteString::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqSharedFunctionInfo {
    pub __ptr_: *mut TqSharedFunctionInfo,
}

impl rt::Destroy for unique_ptr_TqSharedFunctionInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSharedFunctionInfo) { unique_ptr_TqSharedFunctionInfo::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqSharedFunctionInfoWrapper {
    pub __ptr_: *mut TqSharedFunctionInfoWrapper,
}

impl rt::Destroy for unique_ptr_TqSharedFunctionInfoWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSharedFunctionInfoWrapper) {
        unique_ptr_TqSharedFunctionInfoWrapper::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqSlicedString {
    pub __ptr_: *mut TqSlicedString,
}

impl rt::Destroy for unique_ptr_TqSlicedString {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSlicedString) { unique_ptr_TqSlicedString::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqSloppyArgumentsElements {
    pub __ptr_: *mut TqSloppyArgumentsElements,
}

impl rt::Destroy for unique_ptr_TqSloppyArgumentsElements {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSloppyArgumentsElements) {
        unique_ptr_TqSloppyArgumentsElements::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqSmallOrderedHashMap {
    pub __ptr_: *mut TqSmallOrderedHashMap,
}

impl rt::Destroy for unique_ptr_TqSmallOrderedHashMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSmallOrderedHashMap) { unique_ptr_TqSmallOrderedHashMap::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqSmallOrderedHashSet {
    pub __ptr_: *mut TqSmallOrderedHashSet,
}

impl rt::Destroy for unique_ptr_TqSmallOrderedHashSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSmallOrderedHashSet) { unique_ptr_TqSmallOrderedHashSet::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqSmallOrderedHashTable {
    pub __ptr_: *mut TqSmallOrderedHashTable,
}

impl rt::Destroy for unique_ptr_TqSmallOrderedHashTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSmallOrderedHashTable) { unique_ptr_TqSmallOrderedHashTable::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqSmallOrderedNameDictionary {
    pub __ptr_: *mut TqSmallOrderedNameDictionary,
}

impl rt::Destroy for unique_ptr_TqSmallOrderedNameDictionary {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSmallOrderedNameDictionary) {
        unique_ptr_TqSmallOrderedNameDictionary::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqSortState {
    pub __ptr_: *mut TqSortState,
}

impl rt::Destroy for unique_ptr_TqSortState {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSortState) { unique_ptr_TqSortState::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqSourceTextModule {
    pub __ptr_: *mut TqSourceTextModule,
}

impl rt::Destroy for unique_ptr_TqSourceTextModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSourceTextModule) { unique_ptr_TqSourceTextModule::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqSourceTextModuleInfoEntry {
    pub __ptr_: *mut TqSourceTextModuleInfoEntry,
}

impl rt::Destroy for unique_ptr_TqSourceTextModuleInfoEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSourceTextModuleInfoEntry) {
        unique_ptr_TqSourceTextModuleInfoEntry::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqStackFrameInfo {
    pub __ptr_: *mut TqStackFrameInfo,
}

impl rt::Destroy for unique_ptr_TqStackFrameInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqStackFrameInfo) { unique_ptr_TqStackFrameInfo::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqStackTraceInfo {
    pub __ptr_: *mut TqStackTraceInfo,
}

impl rt::Destroy for unique_ptr_TqStackTraceInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqStackTraceInfo) { unique_ptr_TqStackTraceInfo::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqString {
    pub __ptr_: *mut TqString,
}

impl rt::Destroy for unique_ptr_TqString {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqString) { unique_ptr_TqString::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqStruct {
    pub __ptr_: *mut TqStruct,
}

impl rt::Destroy for unique_ptr_TqStruct {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqStruct) { unique_ptr_TqStruct::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqSwissNameDictionary {
    pub __ptr_: *mut TqSwissNameDictionary,
}

impl rt::Destroy for unique_ptr_TqSwissNameDictionary {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSwissNameDictionary) { unique_ptr_TqSwissNameDictionary::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqSymbol {
    pub __ptr_: *mut TqSymbol,
}

impl rt::Destroy for unique_ptr_TqSymbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSymbol) { unique_ptr_TqSymbol::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqSyntheticModule {
    pub __ptr_: *mut TqSyntheticModule,
}

impl rt::Destroy for unique_ptr_TqSyntheticModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqSyntheticModule) { unique_ptr_TqSyntheticModule::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqTemplateInfo {
    pub __ptr_: *mut TqTemplateInfo,
}

impl rt::Destroy for unique_ptr_TqTemplateInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTemplateInfo) { unique_ptr_TqTemplateInfo::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqTemplateInfoWithProperties {
    pub __ptr_: *mut TqTemplateInfoWithProperties,
}

impl rt::Destroy for unique_ptr_TqTemplateInfoWithProperties {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTemplateInfoWithProperties) {
        unique_ptr_TqTemplateInfoWithProperties::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqTemplateObjectDescription {
    pub __ptr_: *mut TqTemplateObjectDescription,
}

impl rt::Destroy for unique_ptr_TqTemplateObjectDescription {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTemplateObjectDescription) {
        unique_ptr_TqTemplateObjectDescription::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqThinString {
    pub __ptr_: *mut TqThinString,
}

impl rt::Destroy for unique_ptr_TqThinString {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqThinString) { unique_ptr_TqThinString::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqTrustedByteArray {
    pub __ptr_: *mut TqTrustedByteArray,
}

impl rt::Destroy for unique_ptr_TqTrustedByteArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTrustedByteArray) { unique_ptr_TqTrustedByteArray::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqTrustedFixedArray {
    pub __ptr_: *mut TqTrustedFixedArray,
}

impl rt::Destroy for unique_ptr_TqTrustedFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTrustedFixedArray) { unique_ptr_TqTrustedFixedArray::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqTrustedFixedArrayBase {
    pub __ptr_: *mut TqTrustedFixedArrayBase,
}

impl rt::Destroy for unique_ptr_TqTrustedFixedArrayBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTrustedFixedArrayBase) { unique_ptr_TqTrustedFixedArrayBase::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqTrustedForeign {
    pub __ptr_: *mut TqTrustedForeign,
}

impl rt::Destroy for unique_ptr_TqTrustedForeign {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTrustedForeign) { unique_ptr_TqTrustedForeign::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqTrustedObject {
    pub __ptr_: *mut TqTrustedObject,
}

impl rt::Destroy for unique_ptr_TqTrustedObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTrustedObject) { unique_ptr_TqTrustedObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqTrustedWeakFixedArray {
    pub __ptr_: *mut TqTrustedWeakFixedArray,
}

impl rt::Destroy for unique_ptr_TqTrustedWeakFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTrustedWeakFixedArray) { unique_ptr_TqTrustedWeakFixedArray::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqTurbofanBitsetType {
    pub __ptr_: *mut TqTurbofanBitsetType,
}

impl rt::Destroy for unique_ptr_TqTurbofanBitsetType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurbofanBitsetType) { unique_ptr_TqTurbofanBitsetType::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqTurbofanHeapConstantType {
    pub __ptr_: *mut TqTurbofanHeapConstantType,
}

impl rt::Destroy for unique_ptr_TqTurbofanHeapConstantType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurbofanHeapConstantType) {
        unique_ptr_TqTurbofanHeapConstantType::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_cfa2 {
    pub __ptr_: *mut TqTurbofanOtherNumberConstantType,
}

impl rt::Destroy for unique_ptr_cfa2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_cfa2) { unique_ptr_cfa2::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqTurbofanRangeType {
    pub __ptr_: *mut TqTurbofanRangeType,
}

impl rt::Destroy for unique_ptr_TqTurbofanRangeType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurbofanRangeType) { unique_ptr_TqTurbofanRangeType::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqTurbofanType {
    pub __ptr_: *mut TqTurbofanType,
}

impl rt::Destroy for unique_ptr_TqTurbofanType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurbofanType) { unique_ptr_TqTurbofanType::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqTurbofanUnionType {
    pub __ptr_: *mut TqTurbofanUnionType,
}

impl rt::Destroy for unique_ptr_TqTurbofanUnionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurbofanUnionType) { unique_ptr_TqTurbofanUnionType::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqTurboshaftFloat64RangeType {
    pub __ptr_: *mut TqTurboshaftFloat64RangeType,
}

impl rt::Destroy for unique_ptr_TqTurboshaftFloat64RangeType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurboshaftFloat64RangeType) {
        unique_ptr_TqTurboshaftFloat64RangeType::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqTurboshaftFloat64SetType {
    pub __ptr_: *mut TqTurboshaftFloat64SetType,
}

impl rt::Destroy for unique_ptr_TqTurboshaftFloat64SetType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurboshaftFloat64SetType) {
        unique_ptr_TqTurboshaftFloat64SetType::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqTurboshaftFloat64Type {
    pub __ptr_: *mut TqTurboshaftFloat64Type,
}

impl rt::Destroy for unique_ptr_TqTurboshaftFloat64Type {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurboshaftFloat64Type) { unique_ptr_TqTurboshaftFloat64Type::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqTurboshaftType {
    pub __ptr_: *mut TqTurboshaftType,
}

impl rt::Destroy for unique_ptr_TqTurboshaftType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurboshaftType) { unique_ptr_TqTurboshaftType::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqTurboshaftWord32RangeType {
    pub __ptr_: *mut TqTurboshaftWord32RangeType,
}

impl rt::Destroy for unique_ptr_TqTurboshaftWord32RangeType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurboshaftWord32RangeType) {
        unique_ptr_TqTurboshaftWord32RangeType::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqTurboshaftWord32SetType {
    pub __ptr_: *mut TqTurboshaftWord32SetType,
}

impl rt::Destroy for unique_ptr_TqTurboshaftWord32SetType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurboshaftWord32SetType) {
        unique_ptr_TqTurboshaftWord32SetType::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqTurboshaftWord32Type {
    pub __ptr_: *mut TqTurboshaftWord32Type,
}

impl rt::Destroy for unique_ptr_TqTurboshaftWord32Type {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurboshaftWord32Type) { unique_ptr_TqTurboshaftWord32Type::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqTurboshaftWord64RangeType {
    pub __ptr_: *mut TqTurboshaftWord64RangeType,
}

impl rt::Destroy for unique_ptr_TqTurboshaftWord64RangeType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurboshaftWord64RangeType) {
        unique_ptr_TqTurboshaftWord64RangeType::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqTurboshaftWord64SetType {
    pub __ptr_: *mut TqTurboshaftWord64SetType,
}

impl rt::Destroy for unique_ptr_TqTurboshaftWord64SetType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurboshaftWord64SetType) {
        unique_ptr_TqTurboshaftWord64SetType::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqTurboshaftWord64Type {
    pub __ptr_: *mut TqTurboshaftWord64Type,
}

impl rt::Destroy for unique_ptr_TqTurboshaftWord64Type {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqTurboshaftWord64Type) { unique_ptr_TqTurboshaftWord64Type::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqUncompiledData {
    pub __ptr_: *mut TqUncompiledData,
}

impl rt::Destroy for unique_ptr_TqUncompiledData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqUncompiledData) { unique_ptr_TqUncompiledData::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqUncompiledDataWithPreparseData {
    pub __ptr_: *mut TqUncompiledDataWithPreparseData,
}

impl rt::Destroy for unique_ptr_TqUncompiledDataWithPreparseData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqUncompiledDataWithPreparseData) {
        unique_ptr_TqUncompiledDataWithPreparseData::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_b927 {
    pub __ptr_: *mut TqUncompiledDataWithPreparseDataAndJob,
}

impl rt::Destroy for unique_ptr_b927 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b927) { unique_ptr_b927::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_5d6f {
    pub __ptr_: *mut TqUncompiledDataWithoutPreparseData,
}

impl rt::Destroy for unique_ptr_5d6f {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5d6f) { unique_ptr_5d6f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_0e67 {
    pub __ptr_: *mut TqUncompiledDataWithoutPreparseDataWithJob,
}

impl rt::Destroy for unique_ptr_0e67 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0e67) { unique_ptr_0e67::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqUninitializedHeapNumber {
    pub __ptr_: *mut TqUninitializedHeapNumber,
}

impl rt::Destroy for unique_ptr_TqUninitializedHeapNumber {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqUninitializedHeapNumber) {
        unique_ptr_TqUninitializedHeapNumber::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmArray {
    pub __ptr_: *mut TqWasmArray,
}

impl rt::Destroy for unique_ptr_TqWasmArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmArray) { unique_ptr_TqWasmArray::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmCapiFunctionData {
    pub __ptr_: *mut TqWasmCapiFunctionData,
}

impl rt::Destroy for unique_ptr_TqWasmCapiFunctionData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmCapiFunctionData) { unique_ptr_TqWasmCapiFunctionData::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmContinuationObject {
    pub __ptr_: *mut TqWasmContinuationObject,
}

impl rt::Destroy for unique_ptr_TqWasmContinuationObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmContinuationObject) {
        unique_ptr_TqWasmContinuationObject::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmCustomMap {
    pub __ptr_: *mut TqWasmCustomMap,
}

impl rt::Destroy for unique_ptr_TqWasmCustomMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmCustomMap) { unique_ptr_TqWasmCustomMap::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmCustomMapWrapper {
    pub __ptr_: *mut TqWasmCustomMapWrapper,
}

impl rt::Destroy for unique_ptr_TqWasmCustomMapWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmCustomMapWrapper) { unique_ptr_TqWasmCustomMapWrapper::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmExceptionTag {
    pub __ptr_: *mut TqWasmExceptionTag,
}

impl rt::Destroy for unique_ptr_TqWasmExceptionTag {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmExceptionTag) { unique_ptr_TqWasmExceptionTag::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmExportedFunctionData {
    pub __ptr_: *mut TqWasmExportedFunctionData,
}

impl rt::Destroy for unique_ptr_TqWasmExportedFunctionData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmExportedFunctionData) {
        unique_ptr_TqWasmExportedFunctionData::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmFastApiCallData {
    pub __ptr_: *mut TqWasmFastApiCallData,
}

impl rt::Destroy for unique_ptr_TqWasmFastApiCallData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmFastApiCallData) { unique_ptr_TqWasmFastApiCallData::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmFuncRef {
    pub __ptr_: *mut TqWasmFuncRef,
}

impl rt::Destroy for unique_ptr_TqWasmFuncRef {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmFuncRef) { unique_ptr_TqWasmFuncRef::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmFunctionData {
    pub __ptr_: *mut TqWasmFunctionData,
}

impl rt::Destroy for unique_ptr_TqWasmFunctionData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmFunctionData) { unique_ptr_TqWasmFunctionData::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmGlobalObject {
    pub __ptr_: *mut TqWasmGlobalObject,
}

impl rt::Destroy for unique_ptr_TqWasmGlobalObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmGlobalObject) { unique_ptr_TqWasmGlobalObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmImportData {
    pub __ptr_: *mut TqWasmImportData,
}

impl rt::Destroy for unique_ptr_TqWasmImportData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmImportData) { unique_ptr_TqWasmImportData::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmInstanceObject {
    pub __ptr_: *mut TqWasmInstanceObject,
}

impl rt::Destroy for unique_ptr_TqWasmInstanceObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmInstanceObject) { unique_ptr_TqWasmInstanceObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmInternalFunction {
    pub __ptr_: *mut TqWasmInternalFunction,
}

impl rt::Destroy for unique_ptr_TqWasmInternalFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmInternalFunction) { unique_ptr_TqWasmInternalFunction::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmMemoryObject {
    pub __ptr_: *mut TqWasmMemoryObject,
}

impl rt::Destroy for unique_ptr_TqWasmMemoryObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmMemoryObject) { unique_ptr_TqWasmMemoryObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmModuleObject {
    pub __ptr_: *mut TqWasmModuleObject,
}

impl rt::Destroy for unique_ptr_TqWasmModuleObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmModuleObject) { unique_ptr_TqWasmModuleObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmObject {
    pub __ptr_: *mut TqWasmObject,
}

impl rt::Destroy for unique_ptr_TqWasmObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmObject) { unique_ptr_TqWasmObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmResumeData {
    pub __ptr_: *mut TqWasmResumeData,
}

impl rt::Destroy for unique_ptr_TqWasmResumeData {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmResumeData) { unique_ptr_TqWasmResumeData::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmStackObject {
    pub __ptr_: *mut TqWasmStackObject,
}

impl rt::Destroy for unique_ptr_TqWasmStackObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmStackObject) { unique_ptr_TqWasmStackObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmStringViewIter {
    pub __ptr_: *mut TqWasmStringViewIter,
}

impl rt::Destroy for unique_ptr_TqWasmStringViewIter {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmStringViewIter) { unique_ptr_TqWasmStringViewIter::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmStruct {
    pub __ptr_: *mut TqWasmStruct,
}

impl rt::Destroy for unique_ptr_TqWasmStruct {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmStruct) { unique_ptr_TqWasmStruct::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmSuspenderObject {
    pub __ptr_: *mut TqWasmSuspenderObject,
}

impl rt::Destroy for unique_ptr_TqWasmSuspenderObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmSuspenderObject) { unique_ptr_TqWasmSuspenderObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmSuspendingObject {
    pub __ptr_: *mut TqWasmSuspendingObject,
}

impl rt::Destroy for unique_ptr_TqWasmSuspendingObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmSuspendingObject) { unique_ptr_TqWasmSuspendingObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmTableObject {
    pub __ptr_: *mut TqWasmTableObject,
}

impl rt::Destroy for unique_ptr_TqWasmTableObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmTableObject) { unique_ptr_TqWasmTableObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmTagObject {
    pub __ptr_: *mut TqWasmTagObject,
}

impl rt::Destroy for unique_ptr_TqWasmTagObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmTagObject) { unique_ptr_TqWasmTagObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWasmTypeInfo {
    pub __ptr_: *mut TqWasmTypeInfo,
}

impl rt::Destroy for unique_ptr_TqWasmTypeInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWasmTypeInfo) { unique_ptr_TqWasmTypeInfo::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWeakArrayList {
    pub __ptr_: *mut TqWeakArrayList,
}

impl rt::Destroy for unique_ptr_TqWeakArrayList {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWeakArrayList) { unique_ptr_TqWeakArrayList::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWeakCell {
    pub __ptr_: *mut TqWeakCell,
}

impl rt::Destroy for unique_ptr_TqWeakCell {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWeakCell) { unique_ptr_TqWeakCell::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWeakFixedArray {
    pub __ptr_: *mut TqWeakFixedArray,
}

impl rt::Destroy for unique_ptr_TqWeakFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWeakFixedArray) { unique_ptr_TqWeakFixedArray::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TqWeakHomomorphicFixedArray {
    pub __ptr_: *mut TqWeakHomomorphicFixedArray,
}

impl rt::Destroy for unique_ptr_TqWeakHomomorphicFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TqWeakHomomorphicFixedArray) {
        unique_ptr_TqWeakHomomorphicFixedArray::dtor(this)
    }
}

impl unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn new_default_delete_ObjectProperty_0() -> Self {
        Self { __ptr_: std::ptr::null_mut::<ObjectProperty>() }
    }
}

impl unique_ptr_ObjectPropertiesResult {
    #[inline]
    pub unsafe fn new_621f(__p: *mut ObjectPropertiesResult) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn new_default_delete_ObjectProperty_0_ObjectProperty_ptr(__p: *mut ObjectProperty) -> Self {
        Self { __ptr_: __p }
    }
}

impl unique_ptr_StackFrameResult {
    #[inline]
    pub unsafe fn new_2a21(__p: *mut StackFrameResult) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn new_default_delete_StructProperty_0(__p: *mut StructProperty) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqAccessCheckInfo {
    #[inline]
    pub unsafe fn new_8629(__p: *mut TqAccessCheckInfo) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqAccessorInfo {
    #[inline]
    pub unsafe fn new_default_delete_TqAccessorInfo_0(__p: *mut TqAccessorInfo) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqAliasedArgumentsEntry {
    #[inline]
    pub unsafe fn new_542e(__p: *mut TqAliasedArgumentsEntry) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqArrayBoilerplateDescription {
    #[inline]
    pub unsafe fn new_4b1c(__p: *mut TqArrayBoilerplateDescription) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqArrayList {
    #[inline]
    pub unsafe fn new_default_delete_TqArrayList_0(__p: *mut TqArrayList) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqAsyncGeneratorRequest {
    #[inline]
    pub unsafe fn new_98f4(__p: *mut TqAsyncGeneratorRequest) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqAsyncResumeTask {
    #[inline]
    pub unsafe fn new_a772(__p: *mut TqAsyncResumeTask) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqAtomRegExpData {
    #[inline]
    pub unsafe fn new_4db1(__p: *mut TqAtomRegExpData) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqBreakPoint {
    #[inline]
    pub unsafe fn new_default_delete_TqBreakPoint_0(__p: *mut TqBreakPoint) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqBreakPointInfo {
    #[inline]
    pub unsafe fn new_4bcf(__p: *mut TqBreakPointInfo) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqByteArray {
    #[inline]
    pub unsafe fn new_default_delete_TqByteArray_0(__p: *mut TqByteArray) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqBytecodeArray {
    #[inline]
    pub unsafe fn new_default_delete_TqBytecodeArray_0(__p: *mut TqBytecodeArray) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqBytecodeWrapper {
    #[inline]
    pub unsafe fn new_8f41(__p: *mut TqBytecodeWrapper) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqCallSiteInfo {
    #[inline]
    pub unsafe fn new_default_delete_TqCallSiteInfo_0(__p: *mut TqCallSiteInfo) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqCallableTask {
    #[inline]
    pub unsafe fn new_default_delete_TqCallableTask_0(__p: *mut TqCallableTask) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqCallbackTask {
    #[inline]
    pub unsafe fn new_default_delete_TqCallbackTask_0(__p: *mut TqCallbackTask) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqCell {
    #[inline]
    pub unsafe fn new_default_delete_TqCell_0(__p: *mut TqCell) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqClassBoilerplate {
    #[inline]
    pub unsafe fn new_daa7(__p: *mut TqClassBoilerplate) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqClosureFeedbackCellArray {
    #[inline]
    pub unsafe fn new_1195(__p: *mut TqClosureFeedbackCellArray) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqConsString {
    #[inline]
    pub unsafe fn new_default_delete_TqConsString_0(__p: *mut TqConsString) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqContext {
    #[inline]
    pub unsafe fn new_default_delete_TqContext_0(__p: *mut TqContext) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqContextCell {
    #[inline]
    pub unsafe fn new_default_delete_TqContextCell_0(__p: *mut TqContextCell) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqCoverageInfo {
    #[inline]
    pub unsafe fn new_default_delete_TqCoverageInfo_0(__p: *mut TqCoverageInfo) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqCppGCManagedBase {
    #[inline]
    pub unsafe fn new_31f1(__p: *mut TqCppGCManagedBase) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqCppHeapExternalObject {
    #[inline]
    pub unsafe fn new_7b5b(__p: *mut TqCppHeapExternalObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqDataHandler {
    #[inline]
    pub unsafe fn new_default_delete_TqDataHandler_0(__p: *mut TqDataHandler) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqDebugInfo {
    #[inline]
    pub unsafe fn new_default_delete_TqDebugInfo_0(__p: *mut TqDebugInfo) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqDebugScriptScopeInfo {
    #[inline]
    pub unsafe fn new_c802(__p: *mut TqDebugScriptScopeInfo) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqDescriptorArray {
    #[inline]
    pub unsafe fn new_0778(__p: *mut TqDescriptorArray) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqDictionaryTemplateInfo {
    #[inline]
    pub unsafe fn new_906d(__p: *mut TqDictionaryTemplateInfo) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqEmbedderDataArray {
    #[inline]
    pub unsafe fn new_7868(__p: *mut TqEmbedderDataArray) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqEnumCache {
    #[inline]
    pub unsafe fn new_default_delete_TqEnumCache_0(__p: *mut TqEnumCache) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqErrorStackData {
    #[inline]
    pub unsafe fn new_6f32(__p: *mut TqErrorStackData) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqExposedTrustedObject {
    #[inline]
    pub unsafe fn new_b0c8(__p: *mut TqExposedTrustedObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqExternalOneByteString {
    #[inline]
    pub unsafe fn new_5dc7(__p: *mut TqExternalOneByteString) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqExternalTwoByteString {
    #[inline]
    pub unsafe fn new_70b9(__p: *mut TqExternalTwoByteString) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqFeedbackCell {
    #[inline]
    pub unsafe fn new_default_delete_TqFeedbackCell_0(__p: *mut TqFeedbackCell) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqFeedbackMetadata {
    #[inline]
    pub unsafe fn new_b758(__p: *mut TqFeedbackMetadata) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqFeedbackVector {
    #[inline]
    pub unsafe fn new_cb0d(__p: *mut TqFeedbackVector) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqFixedArray {
    #[inline]
    pub unsafe fn new_default_delete_TqFixedArray_0(__p: *mut TqFixedArray) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqFixedArrayBase {
    #[inline]
    pub unsafe fn new_6c73(__p: *mut TqFixedArrayBase) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqFixedDoubleArray {
    #[inline]
    pub unsafe fn new_e91f(__p: *mut TqFixedDoubleArray) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqForInEnumeratorHolder {
    #[inline]
    pub unsafe fn new_2da1(__p: *mut TqForInEnumeratorHolder) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqForeign {
    #[inline]
    pub unsafe fn new_default_delete_TqForeign_0(__p: *mut TqForeign) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqFunctionTemplateInfo {
    #[inline]
    pub unsafe fn new_c374(__p: *mut TqFunctionTemplateInfo) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqFunctionTemplateRareData {
    #[inline]
    pub unsafe fn new_c5b4(__p: *mut TqFunctionTemplateRareData) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqHeapNumber {
    #[inline]
    pub unsafe fn new_default_delete_TqHeapNumber_0(__p: *mut TqHeapNumber) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqHeapObject {
    #[inline]
    pub unsafe fn new_default_delete_TqHeapObject_0(__p: *mut TqHeapObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqInterceptorInfo {
    #[inline]
    pub unsafe fn new_c790(__p: *mut TqInterceptorInfo) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqInterpreterData {
    #[inline]
    pub unsafe fn new_3ece(__p: *mut TqInterpreterData) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqIrRegExpData {
    #[inline]
    pub unsafe fn new_default_delete_TqIrRegExpData_0(__p: *mut TqIrRegExpData) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSAPIObjectWithEmbedderSlots {
    #[inline]
    pub unsafe fn new_4ddf(__p: *mut TqJSAPIObjectWithEmbedderSlots) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSArgumentsObject {
    #[inline]
    pub unsafe fn new_f2d6(__p: *mut TqJSArgumentsObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSArray {
    #[inline]
    pub unsafe fn new_default_delete_TqJSArray_0(__p: *mut TqJSArray) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSArrayBuffer {
    #[inline]
    pub unsafe fn new_default_delete_TqJSArrayBuffer_0(__p: *mut TqJSArrayBuffer) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSArrayBufferView {
    #[inline]
    pub unsafe fn new_e099(__p: *mut TqJSArrayBufferView) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSArrayIterator {
    #[inline]
    pub unsafe fn new_ef8f(__p: *mut TqJSArrayIterator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSAsyncDisposableStack {
    #[inline]
    pub unsafe fn new_8cc2(__p: *mut TqJSAsyncDisposableStack) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSAsyncFromSyncIterator {
    #[inline]
    pub unsafe fn new_b26c(__p: *mut TqJSAsyncFromSyncIterator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSAsyncFunctionObject {
    #[inline]
    pub unsafe fn new_8979(__p: *mut TqJSAsyncFunctionObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSAsyncGeneratorObject {
    #[inline]
    pub unsafe fn new_e8a1(__p: *mut TqJSAsyncGeneratorObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSBoundFunction {
    #[inline]
    pub unsafe fn new_aeb9(__p: *mut TqJSBoundFunction) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSCollator {
    #[inline]
    pub unsafe fn new_default_delete_TqJSCollator_0(__p: *mut TqJSCollator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSCollection {
    #[inline]
    pub unsafe fn new_default_delete_TqJSCollection_0(__p: *mut TqJSCollection) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSCollectionIterator {
    #[inline]
    pub unsafe fn new_6de2(__p: *mut TqJSCollectionIterator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSCustomElementsObject {
    #[inline]
    pub unsafe fn new_724e(__p: *mut TqJSCustomElementsObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSDataView {
    #[inline]
    pub unsafe fn new_default_delete_TqJSDataView_0(__p: *mut TqJSDataView) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSDataViewOrRabGsabDataView {
    #[inline]
    pub unsafe fn new_a495(__p: *mut TqJSDataViewOrRabGsabDataView) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSDate {
    #[inline]
    pub unsafe fn new_default_delete_TqJSDate_0(__p: *mut TqJSDate) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSDateTimeFormat {
    #[inline]
    pub unsafe fn new_4cd2(__p: *mut TqJSDateTimeFormat) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSDeferredModuleNamespace {
    #[inline]
    pub unsafe fn new_c628(__p: *mut TqJSDeferredModuleNamespace) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSDetachedTypedArray {
    #[inline]
    pub unsafe fn new_bcaf(__p: *mut TqJSDetachedTypedArray) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSDisplayNames {
    #[inline]
    pub unsafe fn new_24b0(__p: *mut TqJSDisplayNames) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSDisposableStackBase {
    #[inline]
    pub unsafe fn new_922f(__p: *mut TqJSDisposableStackBase) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSDurationFormat {
    #[inline]
    pub unsafe fn new_7243(__p: *mut TqJSDurationFormat) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSExternalObject {
    #[inline]
    pub unsafe fn new_63d0(__p: *mut TqJSExternalObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSFinalizationRegistry {
    #[inline]
    pub unsafe fn new_b93e(__p: *mut TqJSFinalizationRegistry) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSFunction {
    #[inline]
    pub unsafe fn new_default_delete_TqJSFunction_0(__p: *mut TqJSFunction) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_30c3 {
    #[inline]
    pub unsafe fn new_abf7(__p: *mut TqJSFunctionOrBoundFunctionOrWrappedFunction) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSFunctionWithPrototype {
    #[inline]
    pub unsafe fn new_7be2(__p: *mut TqJSFunctionWithPrototype) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSFunctionWithoutPrototype {
    #[inline]
    pub unsafe fn new_5eb5(__p: *mut TqJSFunctionWithoutPrototype) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSGeneratorObject {
    #[inline]
    pub unsafe fn new_e5f0(__p: *mut TqJSGeneratorObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSGlobalObject {
    #[inline]
    pub unsafe fn new_8716(__p: *mut TqJSGlobalObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSGlobalProxy {
    #[inline]
    pub unsafe fn new_default_delete_TqJSGlobalProxy_0(__p: *mut TqJSGlobalProxy) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSIteratorConcatHelper {
    #[inline]
    pub unsafe fn new_29ca(__p: *mut TqJSIteratorConcatHelper) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSIteratorDropHelper {
    #[inline]
    pub unsafe fn new_80be(__p: *mut TqJSIteratorDropHelper) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSIteratorFilterHelper {
    #[inline]
    pub unsafe fn new_ffd0(__p: *mut TqJSIteratorFilterHelper) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSIteratorFlatMapHelper {
    #[inline]
    pub unsafe fn new_63d6(__p: *mut TqJSIteratorFlatMapHelper) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSIteratorHelper {
    #[inline]
    pub unsafe fn new_f29f(__p: *mut TqJSIteratorHelper) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSIteratorHelperSimple {
    #[inline]
    pub unsafe fn new_1575(__p: *mut TqJSIteratorHelperSimple) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSIteratorMapHelper {
    #[inline]
    pub unsafe fn new_7100(__p: *mut TqJSIteratorMapHelper) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSIteratorTakeHelper {
    #[inline]
    pub unsafe fn new_9e89(__p: *mut TqJSIteratorTakeHelper) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSIteratorZipHelper {
    #[inline]
    pub unsafe fn new_6495(__p: *mut TqJSIteratorZipHelper) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSIteratorZipKeyedHelper {
    #[inline]
    pub unsafe fn new_a67b(__p: *mut TqJSIteratorZipKeyedHelper) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSListFormat {
    #[inline]
    pub unsafe fn new_default_delete_TqJSListFormat_0(__p: *mut TqJSListFormat) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSLocale {
    #[inline]
    pub unsafe fn new_default_delete_TqJSLocale_0(__p: *mut TqJSLocale) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSMap {
    #[inline]
    pub unsafe fn new_default_delete_TqJSMap_0(__p: *mut TqJSMap) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSMapIterator {
    #[inline]
    pub unsafe fn new_default_delete_TqJSMapIterator_0(__p: *mut TqJSMapIterator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSMessageObject {
    #[inline]
    pub unsafe fn new_e14b(__p: *mut TqJSMessageObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSModuleNamespace {
    #[inline]
    pub unsafe fn new_9fa0(__p: *mut TqJSModuleNamespace) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSNumberFormat {
    #[inline]
    pub unsafe fn new_697a(__p: *mut TqJSNumberFormat) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSObject {
    #[inline]
    pub unsafe fn new_default_delete_TqJSObject_0(__p: *mut TqJSObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSObjectWithEmbedderSlots {
    #[inline]
    pub unsafe fn new_31a2(__p: *mut TqJSObjectWithEmbedderSlots) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSPluralRules {
    #[inline]
    pub unsafe fn new_default_delete_TqJSPluralRules_0(__p: *mut TqJSPluralRules) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSPrimitiveWrapper {
    #[inline]
    pub unsafe fn new_5456(__p: *mut TqJSPrimitiveWrapper) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSPromise {
    #[inline]
    pub unsafe fn new_default_delete_TqJSPromise_0(__p: *mut TqJSPromise) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSProxy {
    #[inline]
    pub unsafe fn new_default_delete_TqJSProxy_0(__p: *mut TqJSProxy) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSRabGsabDataView {
    #[inline]
    pub unsafe fn new_e1ae(__p: *mut TqJSRabGsabDataView) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSRawJson {
    #[inline]
    pub unsafe fn new_default_delete_TqJSRawJson_0(__p: *mut TqJSRawJson) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSReceiver {
    #[inline]
    pub unsafe fn new_default_delete_TqJSReceiver_0(__p: *mut TqJSReceiver) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSRegExp {
    #[inline]
    pub unsafe fn new_default_delete_TqJSRegExp_0(__p: *mut TqJSRegExp) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSRegExpStringIterator {
    #[inline]
    pub unsafe fn new_f230(__p: *mut TqJSRegExpStringIterator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSRelativeTimeFormat {
    #[inline]
    pub unsafe fn new_8545(__p: *mut TqJSRelativeTimeFormat) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSSegmentIterator {
    #[inline]
    pub unsafe fn new_5bd9(__p: *mut TqJSSegmentIterator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSSegmenter {
    #[inline]
    pub unsafe fn new_default_delete_TqJSSegmenter_0(__p: *mut TqJSSegmenter) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSSegments {
    #[inline]
    pub unsafe fn new_default_delete_TqJSSegments_0(__p: *mut TqJSSegments) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSSet {
    #[inline]
    pub unsafe fn new_default_delete_TqJSSet_0(__p: *mut TqJSSet) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSSetIterator {
    #[inline]
    pub unsafe fn new_default_delete_TqJSSetIterator_0(__p: *mut TqJSSetIterator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSShadowRealm {
    #[inline]
    pub unsafe fn new_default_delete_TqJSShadowRealm_0(__p: *mut TqJSShadowRealm) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSSpecialObject {
    #[inline]
    pub unsafe fn new_c7b6(__p: *mut TqJSSpecialObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSStringIterator {
    #[inline]
    pub unsafe fn new_a0c5(__p: *mut TqJSStringIterator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSSyncDisposableStack {
    #[inline]
    pub unsafe fn new_abb1(__p: *mut TqJSSyncDisposableStack) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSTemporalDuration {
    #[inline]
    pub unsafe fn new_4b1c(__p: *mut TqJSTemporalDuration) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSTemporalInstant {
    #[inline]
    pub unsafe fn new_4568(__p: *mut TqJSTemporalInstant) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSTemporalPlainDate {
    #[inline]
    pub unsafe fn new_abbc(__p: *mut TqJSTemporalPlainDate) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSTemporalPlainDateTime {
    #[inline]
    pub unsafe fn new_2045(__p: *mut TqJSTemporalPlainDateTime) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSTemporalPlainMonthDay {
    #[inline]
    pub unsafe fn new_075a(__p: *mut TqJSTemporalPlainMonthDay) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSTemporalPlainTime {
    #[inline]
    pub unsafe fn new_e6d4(__p: *mut TqJSTemporalPlainTime) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSTemporalPlainYearMonth {
    #[inline]
    pub unsafe fn new_014b(__p: *mut TqJSTemporalPlainYearMonth) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSTemporalZonedDateTime {
    #[inline]
    pub unsafe fn new_8000(__p: *mut TqJSTemporalZonedDateTime) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSTypedArray {
    #[inline]
    pub unsafe fn new_default_delete_TqJSTypedArray_0(__p: *mut TqJSTypedArray) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSV8BreakIterator {
    #[inline]
    pub unsafe fn new_80b2(__p: *mut TqJSV8BreakIterator) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSValidIteratorWrapper {
    #[inline]
    pub unsafe fn new_487a(__p: *mut TqJSValidIteratorWrapper) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSWeakCollection {
    #[inline]
    pub unsafe fn new_ee0b(__p: *mut TqJSWeakCollection) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSWeakMap {
    #[inline]
    pub unsafe fn new_default_delete_TqJSWeakMap_0(__p: *mut TqJSWeakMap) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSWeakRef {
    #[inline]
    pub unsafe fn new_default_delete_TqJSWeakRef_0(__p: *mut TqJSWeakRef) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSWeakSet {
    #[inline]
    pub unsafe fn new_default_delete_TqJSWeakSet_0(__p: *mut TqJSWeakSet) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqJSWrappedFunction {
    #[inline]
    pub unsafe fn new_89a8(__p: *mut TqJSWrappedFunction) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqMap {
    #[inline]
    pub unsafe fn new_default_delete_TqMap_0(__p: *mut TqMap) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqMegaDomHandler {
    #[inline]
    pub unsafe fn new_fb4b(__p: *mut TqMegaDomHandler) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqMicrotask {
    #[inline]
    pub unsafe fn new_default_delete_TqMicrotask_0(__p: *mut TqMicrotask) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqModule {
    #[inline]
    pub unsafe fn new_default_delete_TqModule_0(__p: *mut TqModule) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqModuleRequest {
    #[inline]
    pub unsafe fn new_default_delete_TqModuleRequest_0(__p: *mut TqModuleRequest) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqName {
    #[inline]
    pub unsafe fn new_default_delete_TqName_0(__p: *mut TqName) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqObjectBoilerplateDescription {
    #[inline]
    pub unsafe fn new_df12(__p: *mut TqObjectBoilerplateDescription) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqObjectTemplateInfo {
    #[inline]
    pub unsafe fn new_d582(__p: *mut TqObjectTemplateInfo) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqOddball {
    #[inline]
    pub unsafe fn new_default_delete_TqOddball_0(__p: *mut TqOddball) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqOnHeapBasicBlockProfilerData {
    #[inline]
    pub unsafe fn new_f035(__p: *mut TqOnHeapBasicBlockProfilerData) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqPreparseData {
    #[inline]
    pub unsafe fn new_default_delete_TqPreparseData_0(__p: *mut TqPreparseData) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqPrimitiveHeapObject {
    #[inline]
    pub unsafe fn new_cc16(__p: *mut TqPrimitiveHeapObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqPromiseCapability {
    #[inline]
    pub unsafe fn new_f7a3(__p: *mut TqPromiseCapability) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqPromiseFulfillReactionJobTask {
    #[inline]
    pub unsafe fn new_6dc1(__p: *mut TqPromiseFulfillReactionJobTask) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqPromiseReaction {
    #[inline]
    pub unsafe fn new_7bbb(__p: *mut TqPromiseReaction) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqPromiseReactionJobTask {
    #[inline]
    pub unsafe fn new_1e2d(__p: *mut TqPromiseReactionJobTask) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqPromiseRejectReactionJobTask {
    #[inline]
    pub unsafe fn new_e3ba(__p: *mut TqPromiseRejectReactionJobTask) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqPromiseResolveThenableJobTask {
    #[inline]
    pub unsafe fn new_0a3a(__p: *mut TqPromiseResolveThenableJobTask) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqPropertyArray {
    #[inline]
    pub unsafe fn new_default_delete_TqPropertyArray_0(__p: *mut TqPropertyArray) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqPropertyCell {
    #[inline]
    pub unsafe fn new_default_delete_TqPropertyCell_0(__p: *mut TqPropertyCell) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqPropertyDescriptorObject {
    #[inline]
    pub unsafe fn new_069f(__p: *mut TqPropertyDescriptorObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqProtectedFixedArray {
    #[inline]
    pub unsafe fn new_d335(__p: *mut TqProtectedFixedArray) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqProtectedWeakFixedArray {
    #[inline]
    pub unsafe fn new_411b(__p: *mut TqProtectedWeakFixedArray) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqPrototypeInfo {
    #[inline]
    pub unsafe fn new_default_delete_TqPrototypeInfo_0(__p: *mut TqPrototypeInfo) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqPrototypeSharedClosureInfo {
    #[inline]
    pub unsafe fn new_dcb7(__p: *mut TqPrototypeSharedClosureInfo) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqRegExpBoilerplateDescription {
    #[inline]
    pub unsafe fn new_be87(__p: *mut TqRegExpBoilerplateDescription) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqRegExpData {
    #[inline]
    pub unsafe fn new_default_delete_TqRegExpData_0(__p: *mut TqRegExpData) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqRegExpDataWrapper {
    #[inline]
    pub unsafe fn new_7dc6(__p: *mut TqRegExpDataWrapper) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqRegExpMatchInfo {
    #[inline]
    pub unsafe fn new_5b99(__p: *mut TqRegExpMatchInfo) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqScopeInfo {
    #[inline]
    pub unsafe fn new_default_delete_TqScopeInfo_0(__p: *mut TqScopeInfo) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqScript {
    #[inline]
    pub unsafe fn new_default_delete_TqScript_0(__p: *mut TqScript) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqScriptContextTable {
    #[inline]
    pub unsafe fn new_8125(__p: *mut TqScriptContextTable) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqScriptOrModule {
    #[inline]
    pub unsafe fn new_b688(__p: *mut TqScriptOrModule) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqSeqOneByteString {
    #[inline]
    pub unsafe fn new_55fb(__p: *mut TqSeqOneByteString) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqSeqTwoByteString {
    #[inline]
    pub unsafe fn new_8abf(__p: *mut TqSeqTwoByteString) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqSharedFunctionInfo {
    #[inline]
    pub unsafe fn new_acea(__p: *mut TqSharedFunctionInfo) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqSharedFunctionInfoWrapper {
    #[inline]
    pub unsafe fn new_804a(__p: *mut TqSharedFunctionInfoWrapper) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqSlicedString {
    #[inline]
    pub unsafe fn new_default_delete_TqSlicedString_0(__p: *mut TqSlicedString) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqSloppyArgumentsElements {
    #[inline]
    pub unsafe fn new_f9b8(__p: *mut TqSloppyArgumentsElements) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqSmallOrderedHashMap {
    #[inline]
    pub unsafe fn new_bcd3(__p: *mut TqSmallOrderedHashMap) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqSmallOrderedHashSet {
    #[inline]
    pub unsafe fn new_c484(__p: *mut TqSmallOrderedHashSet) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqSmallOrderedHashTable {
    #[inline]
    pub unsafe fn new_a327(__p: *mut TqSmallOrderedHashTable) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqSmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn new_6bb9(__p: *mut TqSmallOrderedNameDictionary) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqSortState {
    #[inline]
    pub unsafe fn new_default_delete_TqSortState_0(__p: *mut TqSortState) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqSourceTextModule {
    #[inline]
    pub unsafe fn new_5ee6(__p: *mut TqSourceTextModule) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqSourceTextModuleInfoEntry {
    #[inline]
    pub unsafe fn new_1283(__p: *mut TqSourceTextModuleInfoEntry) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqStackFrameInfo {
    #[inline]
    pub unsafe fn new_3840(__p: *mut TqStackFrameInfo) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqStackTraceInfo {
    #[inline]
    pub unsafe fn new_2155(__p: *mut TqStackTraceInfo) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqString {
    #[inline]
    pub unsafe fn new_default_delete_TqString_0(__p: *mut TqString) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqStruct {
    #[inline]
    pub unsafe fn new_default_delete_TqStruct_0(__p: *mut TqStruct) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqSwissNameDictionary {
    #[inline]
    pub unsafe fn new_eccd(__p: *mut TqSwissNameDictionary) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqSymbol {
    #[inline]
    pub unsafe fn new_default_delete_TqSymbol_0(__p: *mut TqSymbol) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqSyntheticModule {
    #[inline]
    pub unsafe fn new_9095(__p: *mut TqSyntheticModule) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqTemplateInfo {
    #[inline]
    pub unsafe fn new_default_delete_TqTemplateInfo_0(__p: *mut TqTemplateInfo) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqTemplateInfoWithProperties {
    #[inline]
    pub unsafe fn new_242d(__p: *mut TqTemplateInfoWithProperties) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqTemplateObjectDescription {
    #[inline]
    pub unsafe fn new_9ab7(__p: *mut TqTemplateObjectDescription) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqThinString {
    #[inline]
    pub unsafe fn new_default_delete_TqThinString_0(__p: *mut TqThinString) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqTrustedByteArray {
    #[inline]
    pub unsafe fn new_9283(__p: *mut TqTrustedByteArray) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqTrustedFixedArray {
    #[inline]
    pub unsafe fn new_cf95(__p: *mut TqTrustedFixedArray) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqTrustedFixedArrayBase {
    #[inline]
    pub unsafe fn new_62e6(__p: *mut TqTrustedFixedArrayBase) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqTrustedForeign {
    #[inline]
    pub unsafe fn new_f9cc(__p: *mut TqTrustedForeign) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqTrustedObject {
    #[inline]
    pub unsafe fn new_default_delete_TqTrustedObject_0(__p: *mut TqTrustedObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqTrustedWeakFixedArray {
    #[inline]
    pub unsafe fn new_46ed(__p: *mut TqTrustedWeakFixedArray) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqTurbofanBitsetType {
    #[inline]
    pub unsafe fn new_7862(__p: *mut TqTurbofanBitsetType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqTurbofanHeapConstantType {
    #[inline]
    pub unsafe fn new_61c5(__p: *mut TqTurbofanHeapConstantType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_cfa2 {
    #[inline]
    pub unsafe fn new_5f63(__p: *mut TqTurbofanOtherNumberConstantType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqTurbofanRangeType {
    #[inline]
    pub unsafe fn new_c3e0(__p: *mut TqTurbofanRangeType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqTurbofanType {
    #[inline]
    pub unsafe fn new_default_delete_TqTurbofanType_0(__p: *mut TqTurbofanType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqTurbofanUnionType {
    #[inline]
    pub unsafe fn new_3970(__p: *mut TqTurbofanUnionType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqTurboshaftFloat64RangeType {
    #[inline]
    pub unsafe fn new_8708(__p: *mut TqTurboshaftFloat64RangeType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqTurboshaftFloat64SetType {
    #[inline]
    pub unsafe fn new_de8d(__p: *mut TqTurboshaftFloat64SetType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqTurboshaftFloat64Type {
    #[inline]
    pub unsafe fn new_c030(__p: *mut TqTurboshaftFloat64Type) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqTurboshaftType {
    #[inline]
    pub unsafe fn new_22ca(__p: *mut TqTurboshaftType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqTurboshaftWord32RangeType {
    #[inline]
    pub unsafe fn new_f9bc(__p: *mut TqTurboshaftWord32RangeType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqTurboshaftWord32SetType {
    #[inline]
    pub unsafe fn new_f403(__p: *mut TqTurboshaftWord32SetType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqTurboshaftWord32Type {
    #[inline]
    pub unsafe fn new_5c19(__p: *mut TqTurboshaftWord32Type) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqTurboshaftWord64RangeType {
    #[inline]
    pub unsafe fn new_832c(__p: *mut TqTurboshaftWord64RangeType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqTurboshaftWord64SetType {
    #[inline]
    pub unsafe fn new_ea87(__p: *mut TqTurboshaftWord64SetType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqTurboshaftWord64Type {
    #[inline]
    pub unsafe fn new_6fcb(__p: *mut TqTurboshaftWord64Type) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqUncompiledData {
    #[inline]
    pub unsafe fn new_3051(__p: *mut TqUncompiledData) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqUncompiledDataWithPreparseData {
    #[inline]
    pub unsafe fn new_8838(__p: *mut TqUncompiledDataWithPreparseData) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_b927 {
    #[inline]
    pub unsafe fn new_27d2(__p: *mut TqUncompiledDataWithPreparseDataAndJob) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_5d6f {
    #[inline]
    pub unsafe fn new_2893(__p: *mut TqUncompiledDataWithoutPreparseData) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_0e67 {
    #[inline]
    pub unsafe fn new_8a66(__p: *mut TqUncompiledDataWithoutPreparseDataWithJob) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqUninitializedHeapNumber {
    #[inline]
    pub unsafe fn new_763b(__p: *mut TqUninitializedHeapNumber) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmArray {
    #[inline]
    pub unsafe fn new_default_delete_TqWasmArray_0(__p: *mut TqWasmArray) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmCapiFunctionData {
    #[inline]
    pub unsafe fn new_77d6(__p: *mut TqWasmCapiFunctionData) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmContinuationObject {
    #[inline]
    pub unsafe fn new_137b(__p: *mut TqWasmContinuationObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmCustomMap {
    #[inline]
    pub unsafe fn new_default_delete_TqWasmCustomMap_0(__p: *mut TqWasmCustomMap) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmCustomMapWrapper {
    #[inline]
    pub unsafe fn new_492f(__p: *mut TqWasmCustomMapWrapper) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmExceptionTag {
    #[inline]
    pub unsafe fn new_9baa(__p: *mut TqWasmExceptionTag) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmExportedFunctionData {
    #[inline]
    pub unsafe fn new_1206(__p: *mut TqWasmExportedFunctionData) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmFastApiCallData {
    #[inline]
    pub unsafe fn new_3717(__p: *mut TqWasmFastApiCallData) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmFuncRef {
    #[inline]
    pub unsafe fn new_default_delete_TqWasmFuncRef_0(__p: *mut TqWasmFuncRef) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmFunctionData {
    #[inline]
    pub unsafe fn new_7a8c(__p: *mut TqWasmFunctionData) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmGlobalObject {
    #[inline]
    pub unsafe fn new_a9e3(__p: *mut TqWasmGlobalObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmImportData {
    #[inline]
    pub unsafe fn new_a818(__p: *mut TqWasmImportData) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmInstanceObject {
    #[inline]
    pub unsafe fn new_1150(__p: *mut TqWasmInstanceObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmInternalFunction {
    #[inline]
    pub unsafe fn new_570f(__p: *mut TqWasmInternalFunction) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmMemoryObject {
    #[inline]
    pub unsafe fn new_4b60(__p: *mut TqWasmMemoryObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmModuleObject {
    #[inline]
    pub unsafe fn new_a3c7(__p: *mut TqWasmModuleObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmObject {
    #[inline]
    pub unsafe fn new_default_delete_TqWasmObject_0(__p: *mut TqWasmObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmResumeData {
    #[inline]
    pub unsafe fn new_2180(__p: *mut TqWasmResumeData) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmStackObject {
    #[inline]
    pub unsafe fn new_6ae7(__p: *mut TqWasmStackObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmStringViewIter {
    #[inline]
    pub unsafe fn new_728e(__p: *mut TqWasmStringViewIter) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmStruct {
    #[inline]
    pub unsafe fn new_default_delete_TqWasmStruct_0(__p: *mut TqWasmStruct) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmSuspenderObject {
    #[inline]
    pub unsafe fn new_8d72(__p: *mut TqWasmSuspenderObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmSuspendingObject {
    #[inline]
    pub unsafe fn new_b1ac(__p: *mut TqWasmSuspendingObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmTableObject {
    #[inline]
    pub unsafe fn new_c046(__p: *mut TqWasmTableObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmTagObject {
    #[inline]
    pub unsafe fn new_default_delete_TqWasmTagObject_0(__p: *mut TqWasmTagObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWasmTypeInfo {
    #[inline]
    pub unsafe fn new_default_delete_TqWasmTypeInfo_0(__p: *mut TqWasmTypeInfo) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWeakArrayList {
    #[inline]
    pub unsafe fn new_default_delete_TqWeakArrayList_0(__p: *mut TqWeakArrayList) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWeakCell {
    #[inline]
    pub unsafe fn new_default_delete_TqWeakCell_0(__p: *mut TqWeakCell) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWeakFixedArray {
    #[inline]
    pub unsafe fn new_729b(__p: *mut TqWeakFixedArray) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TqWeakHomomorphicFixedArray {
    #[inline]
    pub unsafe fn new_2cca(__p: *mut TqWeakHomomorphicFixedArray) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_TqObject {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }

    #[inline]
    pub unsafe fn new_0aa7(__u: *mut unique_ptr_TqAccessCheckInfo) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqAccessCheckInfo::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqAccessCheckInfo_0(*unique_ptr_TqAccessCheckInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqAccessorInfo_295c(__u: *mut unique_ptr_TqAccessorInfo) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqAccessorInfo::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqAccessorInfo_0(*unique_ptr_TqAccessorInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_7b15(__u: *mut unique_ptr_TqAliasedArgumentsEntry) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqAliasedArgumentsEntry::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqAliasedArgumentsEntry_0(*unique_ptr_TqAliasedArgumentsEntry::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_f112(__u: *mut unique_ptr_TqArrayBoilerplateDescription) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqArrayBoilerplateDescription::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqArrayBoilerplateDescription_0(
            *unique_ptr_TqArrayBoilerplateDescription::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqArrayList_00a2(__u: *mut unique_ptr_TqArrayList) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqArrayList::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqArrayList_0(*unique_ptr_TqArrayList::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_f9e3(__u: *mut unique_ptr_TqAsyncGeneratorRequest) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqAsyncGeneratorRequest::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqAsyncGeneratorRequest_0(*unique_ptr_TqAsyncGeneratorRequest::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_01a3(__u: *mut unique_ptr_TqAsyncResumeTask) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqAsyncResumeTask::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqAsyncResumeTask_0(*unique_ptr_TqAsyncResumeTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqAtomRegExpData_6281(__u: *mut unique_ptr_TqAtomRegExpData) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqAtomRegExpData::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqAtomRegExpData_0(*unique_ptr_TqAtomRegExpData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqBreakPoint_7e2a(__u: *mut unique_ptr_TqBreakPoint) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqBreakPoint::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqBreakPoint_0(*unique_ptr_TqBreakPoint::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqBreakPointInfo_9198(__u: *mut unique_ptr_TqBreakPointInfo) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqBreakPointInfo::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqBreakPointInfo_0(*unique_ptr_TqBreakPointInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqByteArray_46ed(__u: *mut unique_ptr_TqByteArray) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqByteArray::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqByteArray_0(*unique_ptr_TqByteArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqBytecodeArray_0acc(__u: *mut unique_ptr_TqBytecodeArray) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqBytecodeArray::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqBytecodeArray_0(*unique_ptr_TqBytecodeArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_c341(__u: *mut unique_ptr_TqBytecodeWrapper) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqBytecodeWrapper::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqBytecodeWrapper_0(*unique_ptr_TqBytecodeWrapper::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqCallSiteInfo_38a0(__u: *mut unique_ptr_TqCallSiteInfo) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqCallSiteInfo::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqCallSiteInfo_0(*unique_ptr_TqCallSiteInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqCallableTask_31a7(__u: *mut unique_ptr_TqCallableTask) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqCallableTask::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqCallableTask_0(*unique_ptr_TqCallableTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqCallbackTask_fbcd(__u: *mut unique_ptr_TqCallbackTask) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqCallbackTask::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqCallbackTask_0(*unique_ptr_TqCallbackTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqCell_18d8(__u: *mut unique_ptr_TqCell) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqCell::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqCell_0(*unique_ptr_TqCell::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_7194(__u: *mut unique_ptr_TqClassBoilerplate) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqClassBoilerplate::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqClassBoilerplate_0(*unique_ptr_TqClassBoilerplate::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_3948(__u: *mut unique_ptr_TqClosureFeedbackCellArray) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqClosureFeedbackCellArray::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqClosureFeedbackCellArray_0(
            *unique_ptr_TqClosureFeedbackCellArray::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqConsString_7b4d(__u: *mut unique_ptr_TqConsString) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqConsString::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqConsString_0(*unique_ptr_TqConsString::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqContext_b663(__u: *mut unique_ptr_TqContext) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqContext::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqContext_0(*unique_ptr_TqContext::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqContextCell_de91(__u: *mut unique_ptr_TqContextCell) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqContextCell::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqContextCell_0(*unique_ptr_TqContextCell::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqCoverageInfo_5813(__u: *mut unique_ptr_TqCoverageInfo) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqCoverageInfo::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqCoverageInfo_0(*unique_ptr_TqCoverageInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_209e(__u: *mut unique_ptr_TqCppGCManagedBase) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqCppGCManagedBase::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqCppGCManagedBase_0(*unique_ptr_TqCppGCManagedBase::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_11e9(__u: *mut unique_ptr_TqCppHeapExternalObject) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqCppHeapExternalObject::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqCppHeapExternalObject_0(*unique_ptr_TqCppHeapExternalObject::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_TqDataHandler_77cf(__u: *mut unique_ptr_TqDataHandler) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqDataHandler::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqDataHandler_0(*unique_ptr_TqDataHandler::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqDebugInfo_e24a(__u: *mut unique_ptr_TqDebugInfo) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqDebugInfo::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqDebugInfo_0(*unique_ptr_TqDebugInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_4681(__u: *mut unique_ptr_TqDebugScriptScopeInfo) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqDebugScriptScopeInfo::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqDebugScriptScopeInfo_0(*unique_ptr_TqDebugScriptScopeInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_d400(__u: *mut unique_ptr_TqDescriptorArray) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqDescriptorArray::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqDescriptorArray_0(*unique_ptr_TqDescriptorArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_4905(__u: *mut unique_ptr_TqDictionaryTemplateInfo) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqDictionaryTemplateInfo::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqDictionaryTemplateInfo_0(*unique_ptr_TqDictionaryTemplateInfo::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_5818(__u: *mut unique_ptr_TqEmbedderDataArray) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqEmbedderDataArray::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqEmbedderDataArray_0(*unique_ptr_TqEmbedderDataArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqEnumCache_cd6d(__u: *mut unique_ptr_TqEnumCache) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqEnumCache::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqEnumCache_0(*unique_ptr_TqEnumCache::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqErrorStackData_47ef(__u: *mut unique_ptr_TqErrorStackData) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqErrorStackData::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqErrorStackData_0(*unique_ptr_TqErrorStackData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_85f7(__u: *mut unique_ptr_TqExposedTrustedObject) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqExposedTrustedObject::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqExposedTrustedObject_0(*unique_ptr_TqExposedTrustedObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_514f(__u: *mut unique_ptr_TqExternalOneByteString) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqExternalOneByteString::release(__u)).base.base.base.base.base.base };
        _ = default_delete_TqObject::new_TqExternalOneByteString_0(*unique_ptr_TqExternalOneByteString::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_6427(__u: *mut unique_ptr_TqExternalTwoByteString) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqExternalTwoByteString::release(__u)).base.base.base.base.base.base };
        _ = default_delete_TqObject::new_TqExternalTwoByteString_0(*unique_ptr_TqExternalTwoByteString::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_TqFeedbackCell_bde4(__u: *mut unique_ptr_TqFeedbackCell) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqFeedbackCell::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqFeedbackCell_0(*unique_ptr_TqFeedbackCell::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_6632(__u: *mut unique_ptr_TqFeedbackMetadata) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqFeedbackMetadata::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqFeedbackMetadata_0(*unique_ptr_TqFeedbackMetadata::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqFeedbackVector_be85(__u: *mut unique_ptr_TqFeedbackVector) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqFeedbackVector::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqFeedbackVector_0(*unique_ptr_TqFeedbackVector::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqFixedArray_0d7c(__u: *mut unique_ptr_TqFixedArray) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqFixedArray::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqFixedArray_0(*unique_ptr_TqFixedArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqFixedArrayBase_8fe9(__u: *mut unique_ptr_TqFixedArrayBase) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqFixedArrayBase::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqFixedArrayBase_0(*unique_ptr_TqFixedArrayBase::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_a175(__u: *mut unique_ptr_TqFixedDoubleArray) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqFixedDoubleArray::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqFixedDoubleArray_0(*unique_ptr_TqFixedDoubleArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_cc40(__u: *mut unique_ptr_TqForInEnumeratorHolder) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqForInEnumeratorHolder::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqForInEnumeratorHolder_0(*unique_ptr_TqForInEnumeratorHolder::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_TqForeign_cb88(__u: *mut unique_ptr_TqForeign) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqForeign::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqForeign_0(*unique_ptr_TqForeign::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_4e0f(__u: *mut unique_ptr_TqFunctionTemplateInfo) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqFunctionTemplateInfo::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqFunctionTemplateInfo_0(*unique_ptr_TqFunctionTemplateInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_f17d(__u: *mut unique_ptr_TqFunctionTemplateRareData) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqFunctionTemplateRareData::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqFunctionTemplateRareData_0(
            *unique_ptr_TqFunctionTemplateRareData::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqHeapNumber_999a(__u: *mut unique_ptr_TqHeapNumber) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqHeapNumber::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqHeapNumber_0(*unique_ptr_TqHeapNumber::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqHeapObject_0313(__u: *mut unique_ptr_TqHeapObject) -> Self {
        let this = Self { __ptr_: unique_ptr_TqHeapObject::release(__u) as *mut TqObject };
        _ = default_delete_TqObject::new_TqHeapObject_0(*unique_ptr_TqHeapObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_fd4f(__u: *mut unique_ptr_TqInterceptorInfo) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqInterceptorInfo::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqInterceptorInfo_0(*unique_ptr_TqInterceptorInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_31d3(__u: *mut unique_ptr_TqInterpreterData) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqInterpreterData::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqInterpreterData_0(*unique_ptr_TqInterpreterData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqIrRegExpData_6acc(__u: *mut unique_ptr_TqIrRegExpData) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqIrRegExpData::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqIrRegExpData_0(*unique_ptr_TqIrRegExpData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_41c5(__u: *mut unique_ptr_TqJSAPIObjectWithEmbedderSlots) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqJSAPIObjectWithEmbedderSlots::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSAPIObjectWithEmbedderSlots_0(
            *unique_ptr_TqJSAPIObjectWithEmbedderSlots::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_3369(__u: *mut unique_ptr_TqJSArgumentsObject) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSArgumentsObject::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSArgumentsObject_0(*unique_ptr_TqJSArgumentsObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSArray_5487(__u: *mut unique_ptr_TqJSArray) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSArray::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSArray_0(*unique_ptr_TqJSArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSArrayBuffer_fd6a(__u: *mut unique_ptr_TqJSArrayBuffer) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSArrayBuffer::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSArrayBuffer_0(*unique_ptr_TqJSArrayBuffer::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_2875(__u: *mut unique_ptr_TqJSArrayBufferView) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSArrayBufferView::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSArrayBufferView_0(*unique_ptr_TqJSArrayBufferView::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_2162(__u: *mut unique_ptr_TqJSArrayIterator) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSArrayIterator::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSArrayIterator_0(*unique_ptr_TqJSArrayIterator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_0e31(__u: *mut unique_ptr_TqJSAsyncDisposableStack) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqJSAsyncDisposableStack::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSAsyncDisposableStack_0(*unique_ptr_TqJSAsyncDisposableStack::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_d6bd(__u: *mut unique_ptr_TqJSAsyncFromSyncIterator) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSAsyncFromSyncIterator::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSAsyncFromSyncIterator_0(
            *unique_ptr_TqJSAsyncFromSyncIterator::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_cc3c(__u: *mut unique_ptr_TqJSAsyncFunctionObject) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqJSAsyncFunctionObject::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSAsyncFunctionObject_0(*unique_ptr_TqJSAsyncFunctionObject::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_48cf(__u: *mut unique_ptr_TqJSAsyncGeneratorObject) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqJSAsyncGeneratorObject::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSAsyncGeneratorObject_0(*unique_ptr_TqJSAsyncGeneratorObject::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_18c8(__u: *mut unique_ptr_TqJSBoundFunction) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSBoundFunction::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSBoundFunction_0(*unique_ptr_TqJSBoundFunction::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSCollator_3fcb(__u: *mut unique_ptr_TqJSCollator) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSCollator::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSCollator_0(*unique_ptr_TqJSCollator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSCollection_8078(__u: *mut unique_ptr_TqJSCollection) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSCollection::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSCollection_0(*unique_ptr_TqJSCollection::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_a0cd(__u: *mut unique_ptr_TqJSCollectionIterator) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSCollectionIterator::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSCollectionIterator_0(*unique_ptr_TqJSCollectionIterator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_6d8c(__u: *mut unique_ptr_TqJSCustomElementsObject) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSCustomElementsObject::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSCustomElementsObject_0(*unique_ptr_TqJSCustomElementsObject::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSDataView_7cff(__u: *mut unique_ptr_TqJSDataView) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqJSDataView::release(__u)).base.base.base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSDataView_0(*unique_ptr_TqJSDataView::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_6573(__u: *mut unique_ptr_TqJSDataViewOrRabGsabDataView) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSDataViewOrRabGsabDataView::release(__u)).base.base.base.base.base.base,
        };
        _ = default_delete_TqObject::new_TqJSDataViewOrRabGsabDataView_0(
            *unique_ptr_TqJSDataViewOrRabGsabDataView::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqJSDate_f771(__u: *mut unique_ptr_TqJSDate) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSDate::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSDate_0(*unique_ptr_TqJSDate::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_dde7(__u: *mut unique_ptr_TqJSDateTimeFormat) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSDateTimeFormat::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSDateTimeFormat_0(*unique_ptr_TqJSDateTimeFormat::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_d998(__u: *mut unique_ptr_TqJSDeferredModuleNamespace) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSDeferredModuleNamespace::release(__u)).base.base.base.base.base.base.base,
        };
        _ = default_delete_TqObject::new_TqJSDeferredModuleNamespace_0(
            *unique_ptr_TqJSDeferredModuleNamespace::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_ca57(__u: *mut unique_ptr_TqJSDetachedTypedArray) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSDetachedTypedArray::release(__u)).base.base.base.base.base.base.base,
        };
        _ = default_delete_TqObject::new_TqJSDetachedTypedArray_0(*unique_ptr_TqJSDetachedTypedArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSDisplayNames_fa95(__u: *mut unique_ptr_TqJSDisplayNames) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSDisplayNames::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSDisplayNames_0(*unique_ptr_TqJSDisplayNames::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_f6fd(__u: *mut unique_ptr_TqJSDisposableStackBase) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSDisposableStackBase::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSDisposableStackBase_0(*unique_ptr_TqJSDisposableStackBase::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_e702(__u: *mut unique_ptr_TqJSDurationFormat) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSDurationFormat::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSDurationFormat_0(*unique_ptr_TqJSDurationFormat::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_fc99(__u: *mut unique_ptr_TqJSExternalObject) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSExternalObject::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSExternalObject_0(*unique_ptr_TqJSExternalObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_a6e6(__u: *mut unique_ptr_TqJSFinalizationRegistry) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSFinalizationRegistry::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSFinalizationRegistry_0(*unique_ptr_TqJSFinalizationRegistry::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSFunction_aa99(__u: *mut unique_ptr_TqJSFunction) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSFunction::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSFunction_0(*unique_ptr_TqJSFunction::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_f642(__u: *mut unique_ptr_30c3) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_30c3::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_9330(*unique_ptr_30c3::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_4adb(__u: *mut unique_ptr_TqJSFunctionWithPrototype) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSFunctionWithPrototype::release(__u)).base.base.base.base.base.base,
        };
        _ = default_delete_TqObject::new_TqJSFunctionWithPrototype_0(
            *unique_ptr_TqJSFunctionWithPrototype::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_4a48(__u: *mut unique_ptr_TqJSFunctionWithoutPrototype) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSFunctionWithoutPrototype::release(__u)).base.base.base.base.base.base,
        };
        _ = default_delete_TqObject::new_TqJSFunctionWithoutPrototype_0(
            *unique_ptr_TqJSFunctionWithoutPrototype::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_62b6(__u: *mut unique_ptr_TqJSGeneratorObject) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSGeneratorObject::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSGeneratorObject_0(*unique_ptr_TqJSGeneratorObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSGlobalObject_e28c(__u: *mut unique_ptr_TqJSGlobalObject) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSGlobalObject::release(__u)).base.base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSGlobalObject_0(*unique_ptr_TqJSGlobalObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSGlobalProxy_eee3(__u: *mut unique_ptr_TqJSGlobalProxy) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSGlobalProxy::release(__u)).base.base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSGlobalProxy_0(*unique_ptr_TqJSGlobalProxy::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_d4d5(__u: *mut unique_ptr_TqJSIteratorConcatHelper) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSIteratorConcatHelper::release(__u)).base.base.base.base.base.base,
        };
        _ = default_delete_TqObject::new_TqJSIteratorConcatHelper_0(*unique_ptr_TqJSIteratorConcatHelper::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_f2cf(__u: *mut unique_ptr_TqJSIteratorDropHelper) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqJSIteratorDropHelper::release(__u)).base.base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSIteratorDropHelper_0(*unique_ptr_TqJSIteratorDropHelper::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_a5bd(__u: *mut unique_ptr_TqJSIteratorFilterHelper) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSIteratorFilterHelper::release(__u)).base.base.base.base.base.base,
        };
        _ = default_delete_TqObject::new_TqJSIteratorFilterHelper_0(*unique_ptr_TqJSIteratorFilterHelper::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_96f1(__u: *mut unique_ptr_TqJSIteratorFlatMapHelper) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSIteratorFlatMapHelper::release(__u)).base.base.base.base.base.base,
        };
        _ = default_delete_TqObject::new_TqJSIteratorFlatMapHelper_0(
            *unique_ptr_TqJSIteratorFlatMapHelper::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_4d66(__u: *mut unique_ptr_TqJSIteratorHelper) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSIteratorHelper::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSIteratorHelper_0(*unique_ptr_TqJSIteratorHelper::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_f92d(__u: *mut unique_ptr_TqJSIteratorHelperSimple) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqJSIteratorHelperSimple::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSIteratorHelperSimple_0(*unique_ptr_TqJSIteratorHelperSimple::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_ec4e(__u: *mut unique_ptr_TqJSIteratorMapHelper) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqJSIteratorMapHelper::release(__u)).base.base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSIteratorMapHelper_0(*unique_ptr_TqJSIteratorMapHelper::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_03af(__u: *mut unique_ptr_TqJSIteratorTakeHelper) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqJSIteratorTakeHelper::release(__u)).base.base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSIteratorTakeHelper_0(*unique_ptr_TqJSIteratorTakeHelper::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_b74a(__u: *mut unique_ptr_TqJSIteratorZipHelper) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSIteratorZipHelper::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSIteratorZipHelper_0(*unique_ptr_TqJSIteratorZipHelper::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_3c72(__u: *mut unique_ptr_TqJSIteratorZipKeyedHelper) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSIteratorZipKeyedHelper::release(__u)).base.base.base.base.base.base,
        };
        _ = default_delete_TqObject::new_TqJSIteratorZipKeyedHelper_0(
            *unique_ptr_TqJSIteratorZipKeyedHelper::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqJSListFormat_a889(__u: *mut unique_ptr_TqJSListFormat) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSListFormat::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSListFormat_0(*unique_ptr_TqJSListFormat::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSLocale_2840(__u: *mut unique_ptr_TqJSLocale) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSLocale::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSLocale_0(*unique_ptr_TqJSLocale::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSMap_179f(__u: *mut unique_ptr_TqJSMap) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSMap::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSMap_0(*unique_ptr_TqJSMap::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSMapIterator_b33b(__u: *mut unique_ptr_TqJSMapIterator) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSMapIterator::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSMapIterator_0(*unique_ptr_TqJSMapIterator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_7576(__u: *mut unique_ptr_TqJSMessageObject) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSMessageObject::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSMessageObject_0(*unique_ptr_TqJSMessageObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_a465(__u: *mut unique_ptr_TqJSModuleNamespace) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqJSModuleNamespace::release(__u)).base.base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSModuleNamespace_0(*unique_ptr_TqJSModuleNamespace::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSNumberFormat_7416(__u: *mut unique_ptr_TqJSNumberFormat) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSNumberFormat::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSNumberFormat_0(*unique_ptr_TqJSNumberFormat::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSObject_5ce8(__u: *mut unique_ptr_TqJSObject) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSObject::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqJSObject_0(*unique_ptr_TqJSObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_8dde(__u: *mut unique_ptr_TqJSObjectWithEmbedderSlots) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqJSObjectWithEmbedderSlots::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSObjectWithEmbedderSlots_0(
            *unique_ptr_TqJSObjectWithEmbedderSlots::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqJSPluralRules_5c02(__u: *mut unique_ptr_TqJSPluralRules) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSPluralRules::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSPluralRules_0(*unique_ptr_TqJSPluralRules::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_4f5a(__u: *mut unique_ptr_TqJSPrimitiveWrapper) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSPrimitiveWrapper::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSPrimitiveWrapper_0(*unique_ptr_TqJSPrimitiveWrapper::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSPromise_c86c(__u: *mut unique_ptr_TqJSPromise) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSPromise::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSPromise_0(*unique_ptr_TqJSPromise::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSProxy_9692(__u: *mut unique_ptr_TqJSProxy) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSProxy::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqJSProxy_0(*unique_ptr_TqJSProxy::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_5a24(__u: *mut unique_ptr_TqJSRabGsabDataView) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqJSRabGsabDataView::release(__u)).base.base.base.base.base.base.base,
        };
        _ = default_delete_TqObject::new_TqJSRabGsabDataView_0(*unique_ptr_TqJSRabGsabDataView::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSRawJson_9df6(__u: *mut unique_ptr_TqJSRawJson) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSRawJson::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSRawJson_0(*unique_ptr_TqJSRawJson::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSReceiver_f18b(__u: *mut unique_ptr_TqJSReceiver) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSReceiver::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqJSReceiver_0(*unique_ptr_TqJSReceiver::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSRegExp_b3b7(__u: *mut unique_ptr_TqJSRegExp) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSRegExp::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSRegExp_0(*unique_ptr_TqJSRegExp::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_e098(__u: *mut unique_ptr_TqJSRegExpStringIterator) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSRegExpStringIterator::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSRegExpStringIterator_0(*unique_ptr_TqJSRegExpStringIterator::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_c8ae(__u: *mut unique_ptr_TqJSRelativeTimeFormat) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSRelativeTimeFormat::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSRelativeTimeFormat_0(*unique_ptr_TqJSRelativeTimeFormat::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_4dc2(__u: *mut unique_ptr_TqJSSegmentIterator) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSSegmentIterator::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSSegmentIterator_0(*unique_ptr_TqJSSegmentIterator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSSegmenter_dfc8(__u: *mut unique_ptr_TqJSSegmenter) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSSegmenter::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSSegmenter_0(*unique_ptr_TqJSSegmenter::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSSegments_ac52(__u: *mut unique_ptr_TqJSSegments) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSSegments::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSSegments_0(*unique_ptr_TqJSSegments::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSSet_2090(__u: *mut unique_ptr_TqJSSet) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSSet::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSSet_0(*unique_ptr_TqJSSet::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSSetIterator_ecc4(__u: *mut unique_ptr_TqJSSetIterator) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSSetIterator::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSSetIterator_0(*unique_ptr_TqJSSetIterator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSShadowRealm_1959(__u: *mut unique_ptr_TqJSShadowRealm) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSShadowRealm::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSShadowRealm_0(*unique_ptr_TqJSShadowRealm::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_d2e1(__u: *mut unique_ptr_TqJSSpecialObject) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSSpecialObject::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSSpecialObject_0(*unique_ptr_TqJSSpecialObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_6df2(__u: *mut unique_ptr_TqJSStringIterator) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSStringIterator::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSStringIterator_0(*unique_ptr_TqJSStringIterator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_5316(__u: *mut unique_ptr_TqJSSyncDisposableStack) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqJSSyncDisposableStack::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSSyncDisposableStack_0(*unique_ptr_TqJSSyncDisposableStack::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_4186(__u: *mut unique_ptr_TqJSTemporalDuration) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSTemporalDuration::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSTemporalDuration_0(*unique_ptr_TqJSTemporalDuration::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_3a60(__u: *mut unique_ptr_TqJSTemporalInstant) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSTemporalInstant::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSTemporalInstant_0(*unique_ptr_TqJSTemporalInstant::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_3025(__u: *mut unique_ptr_TqJSTemporalPlainDate) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSTemporalPlainDate::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSTemporalPlainDate_0(*unique_ptr_TqJSTemporalPlainDate::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_bb5a(__u: *mut unique_ptr_TqJSTemporalPlainDateTime) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSTemporalPlainDateTime::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSTemporalPlainDateTime_0(
            *unique_ptr_TqJSTemporalPlainDateTime::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_b3e1(__u: *mut unique_ptr_TqJSTemporalPlainMonthDay) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSTemporalPlainMonthDay::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSTemporalPlainMonthDay_0(
            *unique_ptr_TqJSTemporalPlainMonthDay::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_0dcc(__u: *mut unique_ptr_TqJSTemporalPlainTime) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSTemporalPlainTime::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSTemporalPlainTime_0(*unique_ptr_TqJSTemporalPlainTime::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_83bd(__u: *mut unique_ptr_TqJSTemporalPlainYearMonth) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSTemporalPlainYearMonth::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSTemporalPlainYearMonth_0(
            *unique_ptr_TqJSTemporalPlainYearMonth::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_52b3(__u: *mut unique_ptr_TqJSTemporalZonedDateTime) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSTemporalZonedDateTime::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSTemporalZonedDateTime_0(
            *unique_ptr_TqJSTemporalZonedDateTime::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqJSTypedArray_cc9e(__u: *mut unique_ptr_TqJSTypedArray) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSTypedArray::release(__u)).base.base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSTypedArray_0(*unique_ptr_TqJSTypedArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_0299(__u: *mut unique_ptr_TqJSV8BreakIterator) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSV8BreakIterator::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSV8BreakIterator_0(*unique_ptr_TqJSV8BreakIterator::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_cc19(__u: *mut unique_ptr_TqJSValidIteratorWrapper) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSValidIteratorWrapper::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSValidIteratorWrapper_0(*unique_ptr_TqJSValidIteratorWrapper::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_cf52(__u: *mut unique_ptr_TqJSWeakCollection) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSWeakCollection::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSWeakCollection_0(*unique_ptr_TqJSWeakCollection::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSWeakMap_bbd2(__u: *mut unique_ptr_TqJSWeakMap) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSWeakMap::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSWeakMap_0(*unique_ptr_TqJSWeakMap::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSWeakRef_3c97(__u: *mut unique_ptr_TqJSWeakRef) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSWeakRef::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqJSWeakRef_0(*unique_ptr_TqJSWeakRef::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqJSWeakSet_e2b4(__u: *mut unique_ptr_TqJSWeakSet) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSWeakSet::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSWeakSet_0(*unique_ptr_TqJSWeakSet::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_e2a3(__u: *mut unique_ptr_TqJSWrappedFunction) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqJSWrappedFunction::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqJSWrappedFunction_0(*unique_ptr_TqJSWrappedFunction::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqMap_095d(__u: *mut unique_ptr_TqMap) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqMap::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqMap_0(*unique_ptr_TqMap::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqMegaDomHandler_abdf(__u: *mut unique_ptr_TqMegaDomHandler) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqMegaDomHandler::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqMegaDomHandler_0(*unique_ptr_TqMegaDomHandler::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqMicrotask_54e7(__u: *mut unique_ptr_TqMicrotask) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqMicrotask::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqMicrotask_0(*unique_ptr_TqMicrotask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqModule_0031(__u: *mut unique_ptr_TqModule) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqModule::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqModule_0(*unique_ptr_TqModule::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqModuleRequest_1963(__u: *mut unique_ptr_TqModuleRequest) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqModuleRequest::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqModuleRequest_0(*unique_ptr_TqModuleRequest::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqName_7bed(__u: *mut unique_ptr_TqName) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqName::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqName_0(*unique_ptr_TqName::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_138a(__u: *mut unique_ptr_TqObjectBoilerplateDescription) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqObjectBoilerplateDescription::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqObjectBoilerplateDescription_0(
            *unique_ptr_TqObjectBoilerplateDescription::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_c83b(__u: *mut unique_ptr_TqObjectTemplateInfo) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqObjectTemplateInfo::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqObjectTemplateInfo_0(*unique_ptr_TqObjectTemplateInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqOddball_688a(__u: *mut unique_ptr_TqOddball) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqOddball::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqOddball_0(*unique_ptr_TqOddball::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_fecd(__u: *mut unique_ptr_TqOnHeapBasicBlockProfilerData) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqOnHeapBasicBlockProfilerData::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqOnHeapBasicBlockProfilerData_0(
            *unique_ptr_TqOnHeapBasicBlockProfilerData::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqPreparseData_f440(__u: *mut unique_ptr_TqPreparseData) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqPreparseData::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqPreparseData_0(*unique_ptr_TqPreparseData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_0992(__u: *mut unique_ptr_TqPrimitiveHeapObject) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqPrimitiveHeapObject::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqPrimitiveHeapObject_0(*unique_ptr_TqPrimitiveHeapObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_c1ea(__u: *mut unique_ptr_TqPromiseCapability) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqPromiseCapability::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqPromiseCapability_0(*unique_ptr_TqPromiseCapability::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_43b1(__u: *mut unique_ptr_TqPromiseFulfillReactionJobTask) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqPromiseFulfillReactionJobTask::release(__u)).base.base.base.base.base,
        };
        _ = default_delete_TqObject::new_77ce(*unique_ptr_TqPromiseFulfillReactionJobTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_0011(__u: *mut unique_ptr_TqPromiseReaction) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqPromiseReaction::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqPromiseReaction_0(*unique_ptr_TqPromiseReaction::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_3e3b(__u: *mut unique_ptr_TqPromiseReactionJobTask) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqPromiseReactionJobTask::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqPromiseReactionJobTask_0(*unique_ptr_TqPromiseReactionJobTask::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_0329(__u: *mut unique_ptr_TqPromiseRejectReactionJobTask) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqPromiseRejectReactionJobTask::release(__u)).base.base.base.base.base,
        };
        _ = default_delete_TqObject::new_TqPromiseRejectReactionJobTask_0(
            *unique_ptr_TqPromiseRejectReactionJobTask::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_e687(__u: *mut unique_ptr_TqPromiseResolveThenableJobTask) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqPromiseResolveThenableJobTask::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_628e(*unique_ptr_TqPromiseResolveThenableJobTask::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqPropertyArray_7088(__u: *mut unique_ptr_TqPropertyArray) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqPropertyArray::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqPropertyArray_0(*unique_ptr_TqPropertyArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqPropertyCell_5ffc(__u: *mut unique_ptr_TqPropertyCell) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqPropertyCell::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqPropertyCell_0(*unique_ptr_TqPropertyCell::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_3477(__u: *mut unique_ptr_TqPropertyDescriptorObject) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqPropertyDescriptorObject::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqPropertyDescriptorObject_0(
            *unique_ptr_TqPropertyDescriptorObject::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_5b8a(__u: *mut unique_ptr_TqProtectedFixedArray) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqProtectedFixedArray::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqProtectedFixedArray_0(*unique_ptr_TqProtectedFixedArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_4488(__u: *mut unique_ptr_TqProtectedWeakFixedArray) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqProtectedWeakFixedArray::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqProtectedWeakFixedArray_0(
            *unique_ptr_TqProtectedWeakFixedArray::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqPrototypeInfo_2b56(__u: *mut unique_ptr_TqPrototypeInfo) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqPrototypeInfo::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqPrototypeInfo_0(*unique_ptr_TqPrototypeInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_0922(__u: *mut unique_ptr_TqPrototypeSharedClosureInfo) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqPrototypeSharedClosureInfo::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqPrototypeSharedClosureInfo_0(
            *unique_ptr_TqPrototypeSharedClosureInfo::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_670c(__u: *mut unique_ptr_TqRegExpBoilerplateDescription) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqRegExpBoilerplateDescription::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqRegExpBoilerplateDescription_0(
            *unique_ptr_TqRegExpBoilerplateDescription::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqRegExpData_5f50(__u: *mut unique_ptr_TqRegExpData) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqRegExpData::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqRegExpData_0(*unique_ptr_TqRegExpData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_eb9e(__u: *mut unique_ptr_TqRegExpDataWrapper) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqRegExpDataWrapper::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqRegExpDataWrapper_0(*unique_ptr_TqRegExpDataWrapper::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_4863(__u: *mut unique_ptr_TqRegExpMatchInfo) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqRegExpMatchInfo::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqRegExpMatchInfo_0(*unique_ptr_TqRegExpMatchInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqScopeInfo_0db9(__u: *mut unique_ptr_TqScopeInfo) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqScopeInfo::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqScopeInfo_0(*unique_ptr_TqScopeInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqScript_654d(__u: *mut unique_ptr_TqScript) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqScript::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqScript_0(*unique_ptr_TqScript::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_a7aa(__u: *mut unique_ptr_TqScriptContextTable) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqScriptContextTable::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqScriptContextTable_0(*unique_ptr_TqScriptContextTable::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqScriptOrModule_f32f(__u: *mut unique_ptr_TqScriptOrModule) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqScriptOrModule::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqScriptOrModule_0(*unique_ptr_TqScriptOrModule::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_0257(__u: *mut unique_ptr_TqSeqOneByteString) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqSeqOneByteString::release(__u)).base.base.base.base.base.base };
        _ = default_delete_TqObject::new_TqSeqOneByteString_0(*unique_ptr_TqSeqOneByteString::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_7e81(__u: *mut unique_ptr_TqSeqTwoByteString) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqSeqTwoByteString::release(__u)).base.base.base.base.base.base };
        _ = default_delete_TqObject::new_TqSeqTwoByteString_0(*unique_ptr_TqSeqTwoByteString::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_09ff(__u: *mut unique_ptr_TqSharedFunctionInfo) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqSharedFunctionInfo::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqSharedFunctionInfo_0(*unique_ptr_TqSharedFunctionInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_b163(__u: *mut unique_ptr_TqSharedFunctionInfoWrapper) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqSharedFunctionInfoWrapper::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqSharedFunctionInfoWrapper_0(
            *unique_ptr_TqSharedFunctionInfoWrapper::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqSlicedString_b0cd(__u: *mut unique_ptr_TqSlicedString) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqSlicedString::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqSlicedString_0(*unique_ptr_TqSlicedString::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_0585(__u: *mut unique_ptr_TqSloppyArgumentsElements) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqSloppyArgumentsElements::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqSloppyArgumentsElements_0(
            *unique_ptr_TqSloppyArgumentsElements::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_9b6d(__u: *mut unique_ptr_TqSmallOrderedHashMap) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqSmallOrderedHashMap::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqSmallOrderedHashMap_0(*unique_ptr_TqSmallOrderedHashMap::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_8b93(__u: *mut unique_ptr_TqSmallOrderedHashSet) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqSmallOrderedHashSet::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqSmallOrderedHashSet_0(*unique_ptr_TqSmallOrderedHashSet::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_b5c2(__u: *mut unique_ptr_TqSmallOrderedHashTable) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqSmallOrderedHashTable::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqSmallOrderedHashTable_0(*unique_ptr_TqSmallOrderedHashTable::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_4dc9(__u: *mut unique_ptr_TqSmallOrderedNameDictionary) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqSmallOrderedNameDictionary::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqSmallOrderedNameDictionary_0(
            *unique_ptr_TqSmallOrderedNameDictionary::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqSortState_912b(__u: *mut unique_ptr_TqSortState) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqSortState::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqSortState_0(*unique_ptr_TqSortState::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_06ff(__u: *mut unique_ptr_TqSourceTextModule) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqSourceTextModule::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqSourceTextModule_0(*unique_ptr_TqSourceTextModule::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_1165(__u: *mut unique_ptr_TqSourceTextModuleInfoEntry) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqSourceTextModuleInfoEntry::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqSourceTextModuleInfoEntry_0(
            *unique_ptr_TqSourceTextModuleInfoEntry::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqStackFrameInfo_77bf(__u: *mut unique_ptr_TqStackFrameInfo) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqStackFrameInfo::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqStackFrameInfo_0(*unique_ptr_TqStackFrameInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqStackTraceInfo_defa(__u: *mut unique_ptr_TqStackTraceInfo) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqStackTraceInfo::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqStackTraceInfo_0(*unique_ptr_TqStackTraceInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqString_438d(__u: *mut unique_ptr_TqString) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqString::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqString_0(*unique_ptr_TqString::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqStruct_ff40(__u: *mut unique_ptr_TqStruct) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqStruct::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqStruct_0(*unique_ptr_TqStruct::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_2de6(__u: *mut unique_ptr_TqSwissNameDictionary) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqSwissNameDictionary::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqSwissNameDictionary_0(*unique_ptr_TqSwissNameDictionary::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqSymbol_3fd3(__u: *mut unique_ptr_TqSymbol) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqSymbol::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqSymbol_0(*unique_ptr_TqSymbol::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_1b06(__u: *mut unique_ptr_TqSyntheticModule) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqSyntheticModule::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqSyntheticModule_0(*unique_ptr_TqSyntheticModule::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqTemplateInfo_6836(__u: *mut unique_ptr_TqTemplateInfo) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqTemplateInfo::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqTemplateInfo_0(*unique_ptr_TqTemplateInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_1e77(__u: *mut unique_ptr_TqTemplateInfoWithProperties) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqTemplateInfoWithProperties::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqTemplateInfoWithProperties_0(
            *unique_ptr_TqTemplateInfoWithProperties::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_4820(__u: *mut unique_ptr_TqTemplateObjectDescription) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqTemplateObjectDescription::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqTemplateObjectDescription_0(
            *unique_ptr_TqTemplateObjectDescription::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqThinString_7f68(__u: *mut unique_ptr_TqThinString) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqThinString::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqThinString_0(*unique_ptr_TqThinString::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_af51(__u: *mut unique_ptr_TqTrustedByteArray) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqTrustedByteArray::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqTrustedByteArray_0(*unique_ptr_TqTrustedByteArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_92c8(__u: *mut unique_ptr_TqTrustedFixedArray) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqTrustedFixedArray::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqTrustedFixedArray_0(*unique_ptr_TqTrustedFixedArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_6cc6(__u: *mut unique_ptr_TqTrustedFixedArrayBase) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqTrustedFixedArrayBase::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqTrustedFixedArrayBase_0(*unique_ptr_TqTrustedFixedArrayBase::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_TqTrustedForeign_2e6c(__u: *mut unique_ptr_TqTrustedForeign) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqTrustedForeign::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqTrustedForeign_0(*unique_ptr_TqTrustedForeign::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqTrustedObject_88f2(__u: *mut unique_ptr_TqTrustedObject) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqTrustedObject::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqTrustedObject_0(*unique_ptr_TqTrustedObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_1fe1(__u: *mut unique_ptr_TqTrustedWeakFixedArray) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqTrustedWeakFixedArray::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqTrustedWeakFixedArray_0(*unique_ptr_TqTrustedWeakFixedArray::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_f20a(__u: *mut unique_ptr_TqTurbofanBitsetType) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqTurbofanBitsetType::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqTurbofanBitsetType_0(*unique_ptr_TqTurbofanBitsetType::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_fd5a(__u: *mut unique_ptr_TqTurbofanHeapConstantType) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqTurbofanHeapConstantType::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqTurbofanHeapConstantType_0(
            *unique_ptr_TqTurbofanHeapConstantType::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_dad0(__u: *mut unique_ptr_cfa2) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_cfa2::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_cf8c(*unique_ptr_cfa2::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_b56a(__u: *mut unique_ptr_TqTurbofanRangeType) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqTurbofanRangeType::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqTurbofanRangeType_0(*unique_ptr_TqTurbofanRangeType::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqTurbofanType_d0f9(__u: *mut unique_ptr_TqTurbofanType) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqTurbofanType::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqTurbofanType_0(*unique_ptr_TqTurbofanType::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_d1ff(__u: *mut unique_ptr_TqTurbofanUnionType) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqTurbofanUnionType::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqTurbofanUnionType_0(*unique_ptr_TqTurbofanUnionType::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_d6c1(__u: *mut unique_ptr_TqTurboshaftFloat64RangeType) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqTurboshaftFloat64RangeType::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqTurboshaftFloat64RangeType_0(
            *unique_ptr_TqTurboshaftFloat64RangeType::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_8c67(__u: *mut unique_ptr_TqTurboshaftFloat64SetType) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqTurboshaftFloat64SetType::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqTurboshaftFloat64SetType_0(
            *unique_ptr_TqTurboshaftFloat64SetType::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_7107(__u: *mut unique_ptr_TqTurboshaftFloat64Type) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqTurboshaftFloat64Type::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqTurboshaftFloat64Type_0(*unique_ptr_TqTurboshaftFloat64Type::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_TqTurboshaftType_307a(__u: *mut unique_ptr_TqTurboshaftType) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqTurboshaftType::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqTurboshaftType_0(*unique_ptr_TqTurboshaftType::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_352f(__u: *mut unique_ptr_TqTurboshaftWord32RangeType) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqTurboshaftWord32RangeType::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqTurboshaftWord32RangeType_0(
            *unique_ptr_TqTurboshaftWord32RangeType::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_04a6(__u: *mut unique_ptr_TqTurboshaftWord32SetType) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqTurboshaftWord32SetType::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqTurboshaftWord32SetType_0(
            *unique_ptr_TqTurboshaftWord32SetType::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_96d1(__u: *mut unique_ptr_TqTurboshaftWord32Type) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqTurboshaftWord32Type::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqTurboshaftWord32Type_0(*unique_ptr_TqTurboshaftWord32Type::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_148f(__u: *mut unique_ptr_TqTurboshaftWord64RangeType) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqTurboshaftWord64RangeType::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqTurboshaftWord64RangeType_0(
            *unique_ptr_TqTurboshaftWord64RangeType::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_fb70(__u: *mut unique_ptr_TqTurboshaftWord64SetType) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqTurboshaftWord64SetType::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqTurboshaftWord64SetType_0(
            *unique_ptr_TqTurboshaftWord64SetType::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_81c3(__u: *mut unique_ptr_TqTurboshaftWord64Type) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqTurboshaftWord64Type::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqTurboshaftWord64Type_0(*unique_ptr_TqTurboshaftWord64Type::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqUncompiledData_bde5(__u: *mut unique_ptr_TqUncompiledData) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqUncompiledData::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqUncompiledData_0(*unique_ptr_TqUncompiledData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_1d70(__u: *mut unique_ptr_TqUncompiledDataWithPreparseData) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TqUncompiledDataWithPreparseData::release(__u)).base.base.base.base.base,
        };
        _ = default_delete_TqObject::new_bffd(*unique_ptr_TqUncompiledDataWithPreparseData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_173c(__u: *mut unique_ptr_b927) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_b927::release(__u)).base.base.base.base.base.base };
        _ = default_delete_TqObject::new_dac7(*unique_ptr_b927::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_76aa(__u: *mut unique_ptr_5d6f) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_5d6f::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_c2f2(*unique_ptr_5d6f::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_e33e(__u: *mut unique_ptr_0e67) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_0e67::release(__u)).base.base.base.base.base.base };
        _ = default_delete_TqObject::new_e2b0(*unique_ptr_0e67::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_0ec7(__u: *mut unique_ptr_TqUninitializedHeapNumber) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqUninitializedHeapNumber::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqUninitializedHeapNumber_0(
            *unique_ptr_TqUninitializedHeapNumber::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_TqWasmArray_6183(__u: *mut unique_ptr_TqWasmArray) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWasmArray::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqWasmArray_0(*unique_ptr_TqWasmArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_38cd(__u: *mut unique_ptr_TqWasmCapiFunctionData) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqWasmCapiFunctionData::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqWasmCapiFunctionData_0(*unique_ptr_TqWasmCapiFunctionData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_987b(__u: *mut unique_ptr_TqWasmContinuationObject) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWasmContinuationObject::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqWasmContinuationObject_0(*unique_ptr_TqWasmContinuationObject::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_TqWasmCustomMap_f081(__u: *mut unique_ptr_TqWasmCustomMap) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWasmCustomMap::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqWasmCustomMap_0(*unique_ptr_TqWasmCustomMap::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_fbfd(__u: *mut unique_ptr_TqWasmCustomMapWrapper) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWasmCustomMapWrapper::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqWasmCustomMapWrapper_0(*unique_ptr_TqWasmCustomMapWrapper::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_c3ab(__u: *mut unique_ptr_TqWasmExceptionTag) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWasmExceptionTag::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqWasmExceptionTag_0(*unique_ptr_TqWasmExceptionTag::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_7fad(__u: *mut unique_ptr_TqWasmExportedFunctionData) -> Self {
        let this =
            Self { __ptr_: &raw mut (*unique_ptr_TqWasmExportedFunctionData::release(__u)).base.base.base.base.base };
        _ = default_delete_TqObject::new_TqWasmExportedFunctionData_0(
            *unique_ptr_TqWasmExportedFunctionData::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_9c05(__u: *mut unique_ptr_TqWasmFastApiCallData) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWasmFastApiCallData::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqWasmFastApiCallData_0(*unique_ptr_TqWasmFastApiCallData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqWasmFuncRef_1507(__u: *mut unique_ptr_TqWasmFuncRef) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWasmFuncRef::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqWasmFuncRef_0(*unique_ptr_TqWasmFuncRef::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_9270(__u: *mut unique_ptr_TqWasmFunctionData) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWasmFunctionData::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqWasmFunctionData_0(*unique_ptr_TqWasmFunctionData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_510b(__u: *mut unique_ptr_TqWasmGlobalObject) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWasmGlobalObject::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqWasmGlobalObject_0(*unique_ptr_TqWasmGlobalObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqWasmImportData_1516(__u: *mut unique_ptr_TqWasmImportData) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWasmImportData::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqWasmImportData_0(*unique_ptr_TqWasmImportData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_5c86(__u: *mut unique_ptr_TqWasmInstanceObject) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWasmInstanceObject::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqWasmInstanceObject_0(*unique_ptr_TqWasmInstanceObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_e47e(__u: *mut unique_ptr_TqWasmInternalFunction) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWasmInternalFunction::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqWasmInternalFunction_0(*unique_ptr_TqWasmInternalFunction::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_cb1e(__u: *mut unique_ptr_TqWasmMemoryObject) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWasmMemoryObject::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqWasmMemoryObject_0(*unique_ptr_TqWasmMemoryObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_58c6(__u: *mut unique_ptr_TqWasmModuleObject) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWasmModuleObject::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqWasmModuleObject_0(*unique_ptr_TqWasmModuleObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqWasmObject_0863(__u: *mut unique_ptr_TqWasmObject) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWasmObject::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqWasmObject_0(*unique_ptr_TqWasmObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqWasmResumeData_fbfe(__u: *mut unique_ptr_TqWasmResumeData) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWasmResumeData::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqWasmResumeData_0(*unique_ptr_TqWasmResumeData::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_e63b(__u: *mut unique_ptr_TqWasmStackObject) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWasmStackObject::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqWasmStackObject_0(*unique_ptr_TqWasmStackObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_b100(__u: *mut unique_ptr_TqWasmStringViewIter) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWasmStringViewIter::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqWasmStringViewIter_0(*unique_ptr_TqWasmStringViewIter::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqWasmStruct_9f50(__u: *mut unique_ptr_TqWasmStruct) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWasmStruct::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqWasmStruct_0(*unique_ptr_TqWasmStruct::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_fbb0(__u: *mut unique_ptr_TqWasmSuspenderObject) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWasmSuspenderObject::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqWasmSuspenderObject_0(*unique_ptr_TqWasmSuspenderObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_37d0(__u: *mut unique_ptr_TqWasmSuspendingObject) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWasmSuspendingObject::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqWasmSuspendingObject_0(*unique_ptr_TqWasmSuspendingObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_a75d(__u: *mut unique_ptr_TqWasmTableObject) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWasmTableObject::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqWasmTableObject_0(*unique_ptr_TqWasmTableObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqWasmTagObject_7043(__u: *mut unique_ptr_TqWasmTagObject) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWasmTagObject::release(__u)).base.base.base.base };
        _ = default_delete_TqObject::new_TqWasmTagObject_0(*unique_ptr_TqWasmTagObject::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqWasmTypeInfo_3414(__u: *mut unique_ptr_TqWasmTypeInfo) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWasmTypeInfo::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqWasmTypeInfo_0(*unique_ptr_TqWasmTypeInfo::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqWeakArrayList_f670(__u: *mut unique_ptr_TqWeakArrayList) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWeakArrayList::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqWeakArrayList_0(*unique_ptr_TqWeakArrayList::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqWeakCell_f92d(__u: *mut unique_ptr_TqWeakCell) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWeakCell::release(__u)).base.base };
        _ = default_delete_TqObject::new_TqWeakCell_0(*unique_ptr_TqWeakCell::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TqWeakFixedArray_b505(__u: *mut unique_ptr_TqWeakFixedArray) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWeakFixedArray::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqWeakFixedArray_0(*unique_ptr_TqWeakFixedArray::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_3180(__u: *mut unique_ptr_TqWeakHomomorphicFixedArray) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TqWeakHomomorphicFixedArray::release(__u)).base.base.base };
        _ = default_delete_TqObject::new_TqWeakHomomorphicFixedArray_0(
            *unique_ptr_TqWeakHomomorphicFixedArray::get_deleter(__u),
        );
        this
    }
}

impl unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_TqObject {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_ObjectPropertiesResult {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ObjectPropertiesResult>()); }
}

impl unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ObjectProperty>()); }
}

impl unique_ptr_StackFrameResult {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<StackFrameResult>()); }
}

impl unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<StructProperty>()); }
}

impl unique_ptr_TqAccessCheckInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqAccessCheckInfo>()); }
}

impl unique_ptr_TqAccessorInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqAccessorInfo>()); }
}

impl unique_ptr_TqAliasedArgumentsEntry {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqAliasedArgumentsEntry>()); }
}

impl unique_ptr_TqArrayBoilerplateDescription {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqArrayBoilerplateDescription>()); }
}

impl unique_ptr_TqArrayList {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqArrayList>()); }
}

impl unique_ptr_TqAsyncGeneratorRequest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqAsyncGeneratorRequest>()); }
}

impl unique_ptr_TqAsyncResumeTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqAsyncResumeTask>()); }
}

impl unique_ptr_TqAtomRegExpData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqAtomRegExpData>()); }
}

impl unique_ptr_TqBreakPoint {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqBreakPoint>()); }
}

impl unique_ptr_TqBreakPointInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqBreakPointInfo>()); }
}

impl unique_ptr_TqByteArray {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqByteArray>()); }
}

impl unique_ptr_TqBytecodeArray {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqBytecodeArray>()); }
}

impl unique_ptr_TqBytecodeWrapper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqBytecodeWrapper>()); }
}

impl unique_ptr_TqCallSiteInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqCallSiteInfo>()); }
}

impl unique_ptr_TqCallableTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqCallableTask>()); }
}

impl unique_ptr_TqCallbackTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqCallbackTask>()); }
}

impl unique_ptr_TqCell {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqCell>()); }
}

impl unique_ptr_TqClassBoilerplate {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqClassBoilerplate>()); }
}

impl unique_ptr_TqClosureFeedbackCellArray {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqClosureFeedbackCellArray>()); }
}

impl unique_ptr_TqConsString {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqConsString>()); }
}

impl unique_ptr_TqContext {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqContext>()); }
}

impl unique_ptr_TqContextCell {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqContextCell>()); }
}

impl unique_ptr_TqCoverageInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqCoverageInfo>()); }
}

impl unique_ptr_TqCppGCManagedBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqCppGCManagedBase>()); }
}

impl unique_ptr_TqCppHeapExternalObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqCppHeapExternalObject>()); }
}

impl unique_ptr_TqDataHandler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqDataHandler>()); }
}

impl unique_ptr_TqDebugInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqDebugInfo>()); }
}

impl unique_ptr_TqDebugScriptScopeInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqDebugScriptScopeInfo>()); }
}

impl unique_ptr_TqDescriptorArray {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqDescriptorArray>()); }
}

impl unique_ptr_TqDictionaryTemplateInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqDictionaryTemplateInfo>()); }
}

impl unique_ptr_TqEmbedderDataArray {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqEmbedderDataArray>()); }
}

impl unique_ptr_TqEnumCache {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqEnumCache>()); }
}

impl unique_ptr_TqErrorStackData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqErrorStackData>()); }
}

impl unique_ptr_TqExposedTrustedObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqExposedTrustedObject>()); }
}

impl unique_ptr_TqExternalOneByteString {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqExternalOneByteString>()); }
}

impl unique_ptr_TqExternalTwoByteString {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqExternalTwoByteString>()); }
}

impl unique_ptr_TqFeedbackCell {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqFeedbackCell>()); }
}

impl unique_ptr_TqFeedbackMetadata {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqFeedbackMetadata>()); }
}

impl unique_ptr_TqFeedbackVector {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqFeedbackVector>()); }
}

impl unique_ptr_TqFixedArray {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqFixedArray>()); }
}

impl unique_ptr_TqFixedArrayBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqFixedArrayBase>()); }
}

impl unique_ptr_TqFixedDoubleArray {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqFixedDoubleArray>()); }
}

impl unique_ptr_TqForInEnumeratorHolder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqForInEnumeratorHolder>()); }
}

impl unique_ptr_TqForeign {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqForeign>()); }
}

impl unique_ptr_TqFunctionTemplateInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqFunctionTemplateInfo>()); }
}

impl unique_ptr_TqFunctionTemplateRareData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqFunctionTemplateRareData>()); }
}

impl unique_ptr_TqHeapNumber {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqHeapNumber>()); }
}

impl unique_ptr_TqHeapObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqHeapObject>()); }
}

impl unique_ptr_TqInterceptorInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqInterceptorInfo>()); }
}

impl unique_ptr_TqInterpreterData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqInterpreterData>()); }
}

impl unique_ptr_TqIrRegExpData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqIrRegExpData>()); }
}

impl unique_ptr_TqJSAPIObjectWithEmbedderSlots {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSAPIObjectWithEmbedderSlots>()); }
}

impl unique_ptr_TqJSArgumentsObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSArgumentsObject>()); }
}

impl unique_ptr_TqJSArray {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSArray>()); }
}

impl unique_ptr_TqJSArrayBuffer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSArrayBuffer>()); }
}

impl unique_ptr_TqJSArrayBufferView {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSArrayBufferView>()); }
}

impl unique_ptr_TqJSArrayIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSArrayIterator>()); }
}

impl unique_ptr_TqJSAsyncDisposableStack {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSAsyncDisposableStack>()); }
}

impl unique_ptr_TqJSAsyncFromSyncIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSAsyncFromSyncIterator>()); }
}

impl unique_ptr_TqJSAsyncFunctionObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSAsyncFunctionObject>()); }
}

impl unique_ptr_TqJSAsyncGeneratorObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSAsyncGeneratorObject>()); }
}

impl unique_ptr_TqJSBoundFunction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSBoundFunction>()); }
}

impl unique_ptr_TqJSCollator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSCollator>()); }
}

impl unique_ptr_TqJSCollection {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSCollection>()); }
}

impl unique_ptr_TqJSCollectionIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSCollectionIterator>()); }
}

impl unique_ptr_TqJSCustomElementsObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSCustomElementsObject>()); }
}

impl unique_ptr_TqJSDataView {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSDataView>()); }
}

impl unique_ptr_TqJSDataViewOrRabGsabDataView {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSDataViewOrRabGsabDataView>()); }
}

impl unique_ptr_TqJSDate {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSDate>()); }
}

impl unique_ptr_TqJSDateTimeFormat {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSDateTimeFormat>()); }
}

impl unique_ptr_TqJSDeferredModuleNamespace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSDeferredModuleNamespace>()); }
}

impl unique_ptr_TqJSDetachedTypedArray {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSDetachedTypedArray>()); }
}

impl unique_ptr_TqJSDisplayNames {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSDisplayNames>()); }
}

impl unique_ptr_TqJSDisposableStackBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSDisposableStackBase>()); }
}

impl unique_ptr_TqJSDurationFormat {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSDurationFormat>()); }
}

impl unique_ptr_TqJSExternalObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSExternalObject>()); }
}

impl unique_ptr_TqJSFinalizationRegistry {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSFinalizationRegistry>()); }
}

impl unique_ptr_TqJSFunction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSFunction>()); }
}

impl unique_ptr_30c3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TqJSFunctionOrBoundFunctionOrWrappedFunction>());
    }
}

impl unique_ptr_TqJSFunctionWithPrototype {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSFunctionWithPrototype>()); }
}

impl unique_ptr_TqJSFunctionWithoutPrototype {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSFunctionWithoutPrototype>()); }
}

impl unique_ptr_TqJSGeneratorObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSGeneratorObject>()); }
}

impl unique_ptr_TqJSGlobalObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSGlobalObject>()); }
}

impl unique_ptr_TqJSGlobalProxy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSGlobalProxy>()); }
}

impl unique_ptr_TqJSIteratorConcatHelper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSIteratorConcatHelper>()); }
}

impl unique_ptr_TqJSIteratorDropHelper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSIteratorDropHelper>()); }
}

impl unique_ptr_TqJSIteratorFilterHelper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSIteratorFilterHelper>()); }
}

impl unique_ptr_TqJSIteratorFlatMapHelper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSIteratorFlatMapHelper>()); }
}

impl unique_ptr_TqJSIteratorHelper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSIteratorHelper>()); }
}

impl unique_ptr_TqJSIteratorHelperSimple {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSIteratorHelperSimple>()); }
}

impl unique_ptr_TqJSIteratorMapHelper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSIteratorMapHelper>()); }
}

impl unique_ptr_TqJSIteratorTakeHelper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSIteratorTakeHelper>()); }
}

impl unique_ptr_TqJSIteratorZipHelper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSIteratorZipHelper>()); }
}

impl unique_ptr_TqJSIteratorZipKeyedHelper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSIteratorZipKeyedHelper>()); }
}

impl unique_ptr_TqJSListFormat {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSListFormat>()); }
}

impl unique_ptr_TqJSLocale {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSLocale>()); }
}

impl unique_ptr_TqJSMap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSMap>()); }
}

impl unique_ptr_TqJSMapIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSMapIterator>()); }
}

impl unique_ptr_TqJSMessageObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSMessageObject>()); }
}

impl unique_ptr_TqJSModuleNamespace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSModuleNamespace>()); }
}

impl unique_ptr_TqJSNumberFormat {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSNumberFormat>()); }
}

impl unique_ptr_TqJSObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSObject>()); }
}

impl unique_ptr_TqJSObjectWithEmbedderSlots {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSObjectWithEmbedderSlots>()); }
}

impl unique_ptr_TqJSPluralRules {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSPluralRules>()); }
}

impl unique_ptr_TqJSPrimitiveWrapper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSPrimitiveWrapper>()); }
}

impl unique_ptr_TqJSPromise {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSPromise>()); }
}

impl unique_ptr_TqJSProxy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSProxy>()); }
}

impl unique_ptr_TqJSRabGsabDataView {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSRabGsabDataView>()); }
}

impl unique_ptr_TqJSRawJson {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSRawJson>()); }
}

impl unique_ptr_TqJSReceiver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSReceiver>()); }
}

impl unique_ptr_TqJSRegExp {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSRegExp>()); }
}

impl unique_ptr_TqJSRegExpStringIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSRegExpStringIterator>()); }
}

impl unique_ptr_TqJSRelativeTimeFormat {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSRelativeTimeFormat>()); }
}

impl unique_ptr_TqJSSegmentIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSSegmentIterator>()); }
}

impl unique_ptr_TqJSSegmenter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSSegmenter>()); }
}

impl unique_ptr_TqJSSegments {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSSegments>()); }
}

impl unique_ptr_TqJSSet {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSSet>()); }
}

impl unique_ptr_TqJSSetIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSSetIterator>()); }
}

impl unique_ptr_TqJSShadowRealm {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSShadowRealm>()); }
}

impl unique_ptr_TqJSSpecialObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSSpecialObject>()); }
}

impl unique_ptr_TqJSStringIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSStringIterator>()); }
}

impl unique_ptr_TqJSSyncDisposableStack {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSSyncDisposableStack>()); }
}

impl unique_ptr_TqJSTemporalDuration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSTemporalDuration>()); }
}

impl unique_ptr_TqJSTemporalInstant {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSTemporalInstant>()); }
}

impl unique_ptr_TqJSTemporalPlainDate {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSTemporalPlainDate>()); }
}

impl unique_ptr_TqJSTemporalPlainDateTime {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSTemporalPlainDateTime>()); }
}

impl unique_ptr_TqJSTemporalPlainMonthDay {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSTemporalPlainMonthDay>()); }
}

impl unique_ptr_TqJSTemporalPlainTime {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSTemporalPlainTime>()); }
}

impl unique_ptr_TqJSTemporalPlainYearMonth {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSTemporalPlainYearMonth>()); }
}

impl unique_ptr_TqJSTemporalZonedDateTime {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSTemporalZonedDateTime>()); }
}

impl unique_ptr_TqJSTypedArray {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSTypedArray>()); }
}

impl unique_ptr_TqJSV8BreakIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSV8BreakIterator>()); }
}

impl unique_ptr_TqJSValidIteratorWrapper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSValidIteratorWrapper>()); }
}

impl unique_ptr_TqJSWeakCollection {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSWeakCollection>()); }
}

impl unique_ptr_TqJSWeakMap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSWeakMap>()); }
}

impl unique_ptr_TqJSWeakRef {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSWeakRef>()); }
}

impl unique_ptr_TqJSWeakSet {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSWeakSet>()); }
}

impl unique_ptr_TqJSWrappedFunction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqJSWrappedFunction>()); }
}

impl unique_ptr_TqMap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqMap>()); }
}

impl unique_ptr_TqMegaDomHandler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqMegaDomHandler>()); }
}

impl unique_ptr_TqMicrotask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqMicrotask>()); }
}

impl unique_ptr_TqModule {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqModule>()); }
}

impl unique_ptr_TqModuleRequest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqModuleRequest>()); }
}

impl unique_ptr_TqName {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqName>()); }
}

impl unique_ptr_TqObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqObject>()); }
}

impl unique_ptr_TqObjectBoilerplateDescription {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqObjectBoilerplateDescription>()); }
}

impl unique_ptr_TqObjectTemplateInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqObjectTemplateInfo>()); }
}

impl unique_ptr_TqOddball {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqOddball>()); }
}

impl unique_ptr_TqOnHeapBasicBlockProfilerData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqOnHeapBasicBlockProfilerData>()); }
}

impl unique_ptr_TqPreparseData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqPreparseData>()); }
}

impl unique_ptr_TqPrimitiveHeapObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqPrimitiveHeapObject>()); }
}

impl unique_ptr_TqPromiseCapability {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqPromiseCapability>()); }
}

impl unique_ptr_TqPromiseFulfillReactionJobTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqPromiseFulfillReactionJobTask>()); }
}

impl unique_ptr_TqPromiseReaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqPromiseReaction>()); }
}

impl unique_ptr_TqPromiseReactionJobTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqPromiseReactionJobTask>()); }
}

impl unique_ptr_TqPromiseRejectReactionJobTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqPromiseRejectReactionJobTask>()); }
}

impl unique_ptr_TqPromiseResolveThenableJobTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqPromiseResolveThenableJobTask>()); }
}

impl unique_ptr_TqPropertyArray {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqPropertyArray>()); }
}

impl unique_ptr_TqPropertyCell {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqPropertyCell>()); }
}

impl unique_ptr_TqPropertyDescriptorObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqPropertyDescriptorObject>()); }
}

impl unique_ptr_TqProtectedFixedArray {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqProtectedFixedArray>()); }
}

impl unique_ptr_TqProtectedWeakFixedArray {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqProtectedWeakFixedArray>()); }
}

impl unique_ptr_TqPrototypeInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqPrototypeInfo>()); }
}

impl unique_ptr_TqPrototypeSharedClosureInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqPrototypeSharedClosureInfo>()); }
}

impl unique_ptr_TqRegExpBoilerplateDescription {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqRegExpBoilerplateDescription>()); }
}

impl unique_ptr_TqRegExpData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqRegExpData>()); }
}

impl unique_ptr_TqRegExpDataWrapper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqRegExpDataWrapper>()); }
}

impl unique_ptr_TqRegExpMatchInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqRegExpMatchInfo>()); }
}

impl unique_ptr_TqScopeInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqScopeInfo>()); }
}

impl unique_ptr_TqScript {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqScript>()); }
}

impl unique_ptr_TqScriptContextTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqScriptContextTable>()); }
}

impl unique_ptr_TqScriptOrModule {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqScriptOrModule>()); }
}

impl unique_ptr_TqSeqOneByteString {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqSeqOneByteString>()); }
}

impl unique_ptr_TqSeqTwoByteString {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqSeqTwoByteString>()); }
}

impl unique_ptr_TqSharedFunctionInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqSharedFunctionInfo>()); }
}

impl unique_ptr_TqSharedFunctionInfoWrapper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqSharedFunctionInfoWrapper>()); }
}

impl unique_ptr_TqSlicedString {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqSlicedString>()); }
}

impl unique_ptr_TqSloppyArgumentsElements {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqSloppyArgumentsElements>()); }
}

impl unique_ptr_TqSmallOrderedHashMap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqSmallOrderedHashMap>()); }
}

impl unique_ptr_TqSmallOrderedHashSet {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqSmallOrderedHashSet>()); }
}

impl unique_ptr_TqSmallOrderedHashTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqSmallOrderedHashTable>()); }
}

impl unique_ptr_TqSmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqSmallOrderedNameDictionary>()); }
}

impl unique_ptr_TqSortState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqSortState>()); }
}

impl unique_ptr_TqSourceTextModule {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqSourceTextModule>()); }
}

impl unique_ptr_TqSourceTextModuleInfoEntry {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqSourceTextModuleInfoEntry>()); }
}

impl unique_ptr_TqStackFrameInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqStackFrameInfo>()); }
}

impl unique_ptr_TqStackTraceInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqStackTraceInfo>()); }
}

impl unique_ptr_TqString {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqString>()); }
}

impl unique_ptr_TqStruct {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqStruct>()); }
}

impl unique_ptr_TqSwissNameDictionary {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqSwissNameDictionary>()); }
}

impl unique_ptr_TqSymbol {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqSymbol>()); }
}

impl unique_ptr_TqSyntheticModule {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqSyntheticModule>()); }
}

impl unique_ptr_TqTemplateInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqTemplateInfo>()); }
}

impl unique_ptr_TqTemplateInfoWithProperties {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqTemplateInfoWithProperties>()); }
}

impl unique_ptr_TqTemplateObjectDescription {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqTemplateObjectDescription>()); }
}

impl unique_ptr_TqThinString {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqThinString>()); }
}

impl unique_ptr_TqTrustedByteArray {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqTrustedByteArray>()); }
}

impl unique_ptr_TqTrustedFixedArray {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqTrustedFixedArray>()); }
}

impl unique_ptr_TqTrustedFixedArrayBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqTrustedFixedArrayBase>()); }
}

impl unique_ptr_TqTrustedForeign {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqTrustedForeign>()); }
}

impl unique_ptr_TqTrustedObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqTrustedObject>()); }
}

impl unique_ptr_TqTrustedWeakFixedArray {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqTrustedWeakFixedArray>()); }
}

impl unique_ptr_TqTurbofanBitsetType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqTurbofanBitsetType>()); }
}

impl unique_ptr_TqTurbofanHeapConstantType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqTurbofanHeapConstantType>()); }
}

impl unique_ptr_cfa2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TqTurbofanOtherNumberConstantType>());
    }
}

impl unique_ptr_TqTurbofanRangeType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqTurbofanRangeType>()); }
}

impl unique_ptr_TqTurbofanType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqTurbofanType>()); }
}

impl unique_ptr_TqTurbofanUnionType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqTurbofanUnionType>()); }
}

impl unique_ptr_TqTurboshaftFloat64RangeType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqTurboshaftFloat64RangeType>()); }
}

impl unique_ptr_TqTurboshaftFloat64SetType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqTurboshaftFloat64SetType>()); }
}

impl unique_ptr_TqTurboshaftFloat64Type {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqTurboshaftFloat64Type>()); }
}

impl unique_ptr_TqTurboshaftType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqTurboshaftType>()); }
}

impl unique_ptr_TqTurboshaftWord32RangeType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqTurboshaftWord32RangeType>()); }
}

impl unique_ptr_TqTurboshaftWord32SetType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqTurboshaftWord32SetType>()); }
}

impl unique_ptr_TqTurboshaftWord32Type {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqTurboshaftWord32Type>()); }
}

impl unique_ptr_TqTurboshaftWord64RangeType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqTurboshaftWord64RangeType>()); }
}

impl unique_ptr_TqTurboshaftWord64SetType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqTurboshaftWord64SetType>()); }
}

impl unique_ptr_TqTurboshaftWord64Type {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqTurboshaftWord64Type>()); }
}

impl unique_ptr_TqUncompiledData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqUncompiledData>()); }
}

impl unique_ptr_TqUncompiledDataWithPreparseData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqUncompiledDataWithPreparseData>()); }
}

impl unique_ptr_b927 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TqUncompiledDataWithPreparseDataAndJob>());
    }
}

impl unique_ptr_5d6f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TqUncompiledDataWithoutPreparseData>());
    }
}

impl unique_ptr_0e67 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<TqUncompiledDataWithoutPreparseDataWithJob>());
    }
}

impl unique_ptr_TqUninitializedHeapNumber {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqUninitializedHeapNumber>()); }
}

impl unique_ptr_TqWasmArray {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmArray>()); }
}

impl unique_ptr_TqWasmCapiFunctionData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmCapiFunctionData>()); }
}

impl unique_ptr_TqWasmContinuationObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmContinuationObject>()); }
}

impl unique_ptr_TqWasmCustomMap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmCustomMap>()); }
}

impl unique_ptr_TqWasmCustomMapWrapper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmCustomMapWrapper>()); }
}

impl unique_ptr_TqWasmExceptionTag {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmExceptionTag>()); }
}

impl unique_ptr_TqWasmExportedFunctionData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmExportedFunctionData>()); }
}

impl unique_ptr_TqWasmFastApiCallData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmFastApiCallData>()); }
}

impl unique_ptr_TqWasmFuncRef {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmFuncRef>()); }
}

impl unique_ptr_TqWasmFunctionData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmFunctionData>()); }
}

impl unique_ptr_TqWasmGlobalObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmGlobalObject>()); }
}

impl unique_ptr_TqWasmImportData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmImportData>()); }
}

impl unique_ptr_TqWasmInstanceObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmInstanceObject>()); }
}

impl unique_ptr_TqWasmInternalFunction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmInternalFunction>()); }
}

impl unique_ptr_TqWasmMemoryObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmMemoryObject>()); }
}

impl unique_ptr_TqWasmModuleObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmModuleObject>()); }
}

impl unique_ptr_TqWasmObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmObject>()); }
}

impl unique_ptr_TqWasmResumeData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmResumeData>()); }
}

impl unique_ptr_TqWasmStackObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmStackObject>()); }
}

impl unique_ptr_TqWasmStringViewIter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmStringViewIter>()); }
}

impl unique_ptr_TqWasmStruct {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmStruct>()); }
}

impl unique_ptr_TqWasmSuspenderObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmSuspenderObject>()); }
}

impl unique_ptr_TqWasmSuspendingObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmSuspendingObject>()); }
}

impl unique_ptr_TqWasmTableObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmTableObject>()); }
}

impl unique_ptr_TqWasmTagObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmTagObject>()); }
}

impl unique_ptr_TqWasmTypeInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWasmTypeInfo>()); }
}

impl unique_ptr_TqWeakArrayList {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWeakArrayList>()); }
}

impl unique_ptr_TqWeakCell {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWeakCell>()); }
}

impl unique_ptr_TqWeakFixedArray {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWeakFixedArray>()); }
}

impl unique_ptr_TqWeakHomomorphicFixedArray {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TqWeakHomomorphicFixedArray>()); }
}

impl unique_ptr_ObjectPropertiesResult {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ObjectPropertiesResult { self.__ptr_ }
}

impl unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ObjectProperty { self.__ptr_ }
}

impl unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut StructProperty { self.__ptr_ }
}

impl unique_ptr_TqHeapObject {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut TqHeapObject { self.__ptr_ }
}

impl unique_ptr_TqObject {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut TqObject { self.__ptr_ }

    #[inline]
    pub unsafe fn get(self) -> *mut TqObject { self.__ptr_ }
}

impl unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ObjectProperty {
        this as *mut default_delete_ObjectProperty
    }
}

impl unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_StructProperty {
        this as *mut default_delete_StructProperty
    }
}

impl unique_ptr_TqAccessCheckInfo {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqAccessCheckInfo {
        this as *mut default_delete_TqAccessCheckInfo
    }
}

impl unique_ptr_TqAccessorInfo {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqAccessorInfo {
        this as *mut default_delete_TqAccessorInfo
    }
}

impl unique_ptr_TqAliasedArgumentsEntry {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqAliasedArgumentsEntry {
        this as *mut default_delete_TqAliasedArgumentsEntry
    }
}

impl unique_ptr_TqArrayBoilerplateDescription {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqArrayBoilerplateDescription {
        this as *mut default_delete_TqArrayBoilerplateDescription
    }
}

impl unique_ptr_TqArrayList {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqArrayList {
        this as *mut default_delete_TqArrayList
    }
}

impl unique_ptr_TqAsyncGeneratorRequest {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqAsyncGeneratorRequest {
        this as *mut default_delete_TqAsyncGeneratorRequest
    }
}

impl unique_ptr_TqAsyncResumeTask {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqAsyncResumeTask {
        this as *mut default_delete_TqAsyncResumeTask
    }
}

impl unique_ptr_TqAtomRegExpData {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqAtomRegExpData {
        this as *mut default_delete_TqAtomRegExpData
    }
}

impl unique_ptr_TqBreakPoint {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqBreakPoint {
        this as *mut default_delete_TqBreakPoint
    }
}

impl unique_ptr_TqBreakPointInfo {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqBreakPointInfo {
        this as *mut default_delete_TqBreakPointInfo
    }
}

impl unique_ptr_TqByteArray {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqByteArray {
        this as *mut default_delete_TqByteArray
    }
}

impl unique_ptr_TqBytecodeArray {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqBytecodeArray {
        this as *mut default_delete_TqBytecodeArray
    }
}

impl unique_ptr_TqBytecodeWrapper {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqBytecodeWrapper {
        this as *mut default_delete_TqBytecodeWrapper
    }
}

impl unique_ptr_TqCallSiteInfo {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqCallSiteInfo {
        this as *mut default_delete_TqCallSiteInfo
    }
}

impl unique_ptr_TqCallableTask {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqCallableTask {
        this as *mut default_delete_TqCallableTask
    }
}

impl unique_ptr_TqCallbackTask {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqCallbackTask {
        this as *mut default_delete_TqCallbackTask
    }
}

impl unique_ptr_TqCell {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqCell { this as *mut default_delete_TqCell }
}

impl unique_ptr_TqClassBoilerplate {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqClassBoilerplate {
        this as *mut default_delete_TqClassBoilerplate
    }
}

impl unique_ptr_TqClosureFeedbackCellArray {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqClosureFeedbackCellArray {
        this as *mut default_delete_TqClosureFeedbackCellArray
    }
}

impl unique_ptr_TqConsString {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqConsString {
        this as *mut default_delete_TqConsString
    }
}

impl unique_ptr_TqContext {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqContext {
        this as *mut default_delete_TqContext
    }
}

impl unique_ptr_TqContextCell {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqContextCell {
        this as *mut default_delete_TqContextCell
    }
}

impl unique_ptr_TqCoverageInfo {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqCoverageInfo {
        this as *mut default_delete_TqCoverageInfo
    }
}

impl unique_ptr_TqCppGCManagedBase {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqCppGCManagedBase {
        this as *mut default_delete_TqCppGCManagedBase
    }
}

impl unique_ptr_TqCppHeapExternalObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqCppHeapExternalObject {
        this as *mut default_delete_TqCppHeapExternalObject
    }
}

impl unique_ptr_TqDataHandler {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqDataHandler {
        this as *mut default_delete_TqDataHandler
    }
}

impl unique_ptr_TqDebugInfo {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqDebugInfo {
        this as *mut default_delete_TqDebugInfo
    }
}

impl unique_ptr_TqDebugScriptScopeInfo {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqDebugScriptScopeInfo {
        this as *mut default_delete_TqDebugScriptScopeInfo
    }
}

impl unique_ptr_TqDescriptorArray {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqDescriptorArray {
        this as *mut default_delete_TqDescriptorArray
    }
}

impl unique_ptr_TqDictionaryTemplateInfo {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqDictionaryTemplateInfo {
        this as *mut default_delete_TqDictionaryTemplateInfo
    }
}

impl unique_ptr_TqEmbedderDataArray {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqEmbedderDataArray {
        this as *mut default_delete_TqEmbedderDataArray
    }
}

impl unique_ptr_TqEnumCache {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqEnumCache {
        this as *mut default_delete_TqEnumCache
    }
}

impl unique_ptr_TqErrorStackData {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqErrorStackData {
        this as *mut default_delete_TqErrorStackData
    }
}

impl unique_ptr_TqExposedTrustedObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqExposedTrustedObject {
        this as *mut default_delete_TqExposedTrustedObject
    }
}

impl unique_ptr_TqExternalOneByteString {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqExternalOneByteString {
        this as *mut default_delete_TqExternalOneByteString
    }
}

impl unique_ptr_TqExternalTwoByteString {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqExternalTwoByteString {
        this as *mut default_delete_TqExternalTwoByteString
    }
}

impl unique_ptr_TqFeedbackCell {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqFeedbackCell {
        this as *mut default_delete_TqFeedbackCell
    }
}

impl unique_ptr_TqFeedbackMetadata {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqFeedbackMetadata {
        this as *mut default_delete_TqFeedbackMetadata
    }
}

impl unique_ptr_TqFeedbackVector {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqFeedbackVector {
        this as *mut default_delete_TqFeedbackVector
    }
}

impl unique_ptr_TqFixedArray {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqFixedArray {
        this as *mut default_delete_TqFixedArray
    }
}

impl unique_ptr_TqFixedArrayBase {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqFixedArrayBase {
        this as *mut default_delete_TqFixedArrayBase
    }
}

impl unique_ptr_TqFixedDoubleArray {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqFixedDoubleArray {
        this as *mut default_delete_TqFixedDoubleArray
    }
}

impl unique_ptr_TqForInEnumeratorHolder {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqForInEnumeratorHolder {
        this as *mut default_delete_TqForInEnumeratorHolder
    }
}

impl unique_ptr_TqForeign {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqForeign {
        this as *mut default_delete_TqForeign
    }
}

impl unique_ptr_TqFunctionTemplateInfo {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqFunctionTemplateInfo {
        this as *mut default_delete_TqFunctionTemplateInfo
    }
}

impl unique_ptr_TqFunctionTemplateRareData {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqFunctionTemplateRareData {
        this as *mut default_delete_TqFunctionTemplateRareData
    }
}

impl unique_ptr_TqHeapNumber {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqHeapNumber {
        this as *mut default_delete_TqHeapNumber
    }
}

impl unique_ptr_TqHeapObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqHeapObject {
        this as *mut default_delete_TqHeapObject
    }
}

impl unique_ptr_TqInterceptorInfo {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqInterceptorInfo {
        this as *mut default_delete_TqInterceptorInfo
    }
}

impl unique_ptr_TqInterpreterData {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqInterpreterData {
        this as *mut default_delete_TqInterpreterData
    }
}

impl unique_ptr_TqIrRegExpData {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqIrRegExpData {
        this as *mut default_delete_TqIrRegExpData
    }
}

impl unique_ptr_TqJSAPIObjectWithEmbedderSlots {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSAPIObjectWithEmbedderSlots {
        this as *mut default_delete_TqJSAPIObjectWithEmbedderSlots
    }
}

impl unique_ptr_TqJSArgumentsObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSArgumentsObject {
        this as *mut default_delete_TqJSArgumentsObject
    }
}

impl unique_ptr_TqJSArray {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSArray {
        this as *mut default_delete_TqJSArray
    }
}

impl unique_ptr_TqJSArrayBuffer {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSArrayBuffer {
        this as *mut default_delete_TqJSArrayBuffer
    }
}

impl unique_ptr_TqJSArrayBufferView {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSArrayBufferView {
        this as *mut default_delete_TqJSArrayBufferView
    }
}

impl unique_ptr_TqJSArrayIterator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSArrayIterator {
        this as *mut default_delete_TqJSArrayIterator
    }
}

impl unique_ptr_TqJSAsyncDisposableStack {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSAsyncDisposableStack {
        this as *mut default_delete_TqJSAsyncDisposableStack
    }
}

impl unique_ptr_TqJSAsyncFromSyncIterator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSAsyncFromSyncIterator {
        this as *mut default_delete_TqJSAsyncFromSyncIterator
    }
}

impl unique_ptr_TqJSAsyncFunctionObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSAsyncFunctionObject {
        this as *mut default_delete_TqJSAsyncFunctionObject
    }
}

impl unique_ptr_TqJSAsyncGeneratorObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSAsyncGeneratorObject {
        this as *mut default_delete_TqJSAsyncGeneratorObject
    }
}

impl unique_ptr_TqJSBoundFunction {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSBoundFunction {
        this as *mut default_delete_TqJSBoundFunction
    }
}

impl unique_ptr_TqJSCollator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSCollator {
        this as *mut default_delete_TqJSCollator
    }
}

impl unique_ptr_TqJSCollection {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSCollection {
        this as *mut default_delete_TqJSCollection
    }
}

impl unique_ptr_TqJSCollectionIterator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSCollectionIterator {
        this as *mut default_delete_TqJSCollectionIterator
    }
}

impl unique_ptr_TqJSCustomElementsObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSCustomElementsObject {
        this as *mut default_delete_TqJSCustomElementsObject
    }
}

impl unique_ptr_TqJSDataView {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSDataView {
        this as *mut default_delete_TqJSDataView
    }
}

impl unique_ptr_TqJSDataViewOrRabGsabDataView {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSDataViewOrRabGsabDataView {
        this as *mut default_delete_TqJSDataViewOrRabGsabDataView
    }
}

impl unique_ptr_TqJSDate {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSDate { this as *mut default_delete_TqJSDate }
}

impl unique_ptr_TqJSDateTimeFormat {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSDateTimeFormat {
        this as *mut default_delete_TqJSDateTimeFormat
    }
}

impl unique_ptr_TqJSDeferredModuleNamespace {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSDeferredModuleNamespace {
        this as *mut default_delete_TqJSDeferredModuleNamespace
    }
}

impl unique_ptr_TqJSDetachedTypedArray {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSDetachedTypedArray {
        this as *mut default_delete_TqJSDetachedTypedArray
    }
}

impl unique_ptr_TqJSDisplayNames {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSDisplayNames {
        this as *mut default_delete_TqJSDisplayNames
    }
}

impl unique_ptr_TqJSDisposableStackBase {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSDisposableStackBase {
        this as *mut default_delete_TqJSDisposableStackBase
    }
}

impl unique_ptr_TqJSDurationFormat {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSDurationFormat {
        this as *mut default_delete_TqJSDurationFormat
    }
}

impl unique_ptr_TqJSExternalObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSExternalObject {
        this as *mut default_delete_TqJSExternalObject
    }
}

impl unique_ptr_TqJSFinalizationRegistry {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSFinalizationRegistry {
        this as *mut default_delete_TqJSFinalizationRegistry
    }
}

impl unique_ptr_TqJSFunction {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSFunction {
        this as *mut default_delete_TqJSFunction
    }
}

impl unique_ptr_30c3 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_0957 { this as *mut default_delete_0957 }
}

impl unique_ptr_TqJSFunctionWithPrototype {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSFunctionWithPrototype {
        this as *mut default_delete_TqJSFunctionWithPrototype
    }
}

impl unique_ptr_TqJSFunctionWithoutPrototype {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSFunctionWithoutPrototype {
        this as *mut default_delete_TqJSFunctionWithoutPrototype
    }
}

impl unique_ptr_TqJSGeneratorObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSGeneratorObject {
        this as *mut default_delete_TqJSGeneratorObject
    }
}

impl unique_ptr_TqJSGlobalObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSGlobalObject {
        this as *mut default_delete_TqJSGlobalObject
    }
}

impl unique_ptr_TqJSGlobalProxy {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSGlobalProxy {
        this as *mut default_delete_TqJSGlobalProxy
    }
}

impl unique_ptr_TqJSIteratorConcatHelper {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSIteratorConcatHelper {
        this as *mut default_delete_TqJSIteratorConcatHelper
    }
}

impl unique_ptr_TqJSIteratorDropHelper {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSIteratorDropHelper {
        this as *mut default_delete_TqJSIteratorDropHelper
    }
}

impl unique_ptr_TqJSIteratorFilterHelper {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSIteratorFilterHelper {
        this as *mut default_delete_TqJSIteratorFilterHelper
    }
}

impl unique_ptr_TqJSIteratorFlatMapHelper {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSIteratorFlatMapHelper {
        this as *mut default_delete_TqJSIteratorFlatMapHelper
    }
}

impl unique_ptr_TqJSIteratorHelper {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSIteratorHelper {
        this as *mut default_delete_TqJSIteratorHelper
    }
}

impl unique_ptr_TqJSIteratorHelperSimple {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSIteratorHelperSimple {
        this as *mut default_delete_TqJSIteratorHelperSimple
    }
}

impl unique_ptr_TqJSIteratorMapHelper {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSIteratorMapHelper {
        this as *mut default_delete_TqJSIteratorMapHelper
    }
}

impl unique_ptr_TqJSIteratorTakeHelper {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSIteratorTakeHelper {
        this as *mut default_delete_TqJSIteratorTakeHelper
    }
}

impl unique_ptr_TqJSIteratorZipHelper {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSIteratorZipHelper {
        this as *mut default_delete_TqJSIteratorZipHelper
    }
}

impl unique_ptr_TqJSIteratorZipKeyedHelper {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSIteratorZipKeyedHelper {
        this as *mut default_delete_TqJSIteratorZipKeyedHelper
    }
}

impl unique_ptr_TqJSListFormat {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSListFormat {
        this as *mut default_delete_TqJSListFormat
    }
}

impl unique_ptr_TqJSLocale {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSLocale {
        this as *mut default_delete_TqJSLocale
    }
}

impl unique_ptr_TqJSMap {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSMap { this as *mut default_delete_TqJSMap }
}

impl unique_ptr_TqJSMapIterator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSMapIterator {
        this as *mut default_delete_TqJSMapIterator
    }
}

impl unique_ptr_TqJSMessageObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSMessageObject {
        this as *mut default_delete_TqJSMessageObject
    }
}

impl unique_ptr_TqJSModuleNamespace {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSModuleNamespace {
        this as *mut default_delete_TqJSModuleNamespace
    }
}

impl unique_ptr_TqJSNumberFormat {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSNumberFormat {
        this as *mut default_delete_TqJSNumberFormat
    }
}

impl unique_ptr_TqJSObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSObject {
        this as *mut default_delete_TqJSObject
    }
}

impl unique_ptr_TqJSObjectWithEmbedderSlots {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSObjectWithEmbedderSlots {
        this as *mut default_delete_TqJSObjectWithEmbedderSlots
    }
}

impl unique_ptr_TqJSPluralRules {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSPluralRules {
        this as *mut default_delete_TqJSPluralRules
    }
}

impl unique_ptr_TqJSPrimitiveWrapper {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSPrimitiveWrapper {
        this as *mut default_delete_TqJSPrimitiveWrapper
    }
}

impl unique_ptr_TqJSPromise {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSPromise {
        this as *mut default_delete_TqJSPromise
    }
}

impl unique_ptr_TqJSProxy {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSProxy {
        this as *mut default_delete_TqJSProxy
    }
}

impl unique_ptr_TqJSRabGsabDataView {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSRabGsabDataView {
        this as *mut default_delete_TqJSRabGsabDataView
    }
}

impl unique_ptr_TqJSRawJson {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSRawJson {
        this as *mut default_delete_TqJSRawJson
    }
}

impl unique_ptr_TqJSReceiver {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSReceiver {
        this as *mut default_delete_TqJSReceiver
    }
}

impl unique_ptr_TqJSRegExp {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSRegExp {
        this as *mut default_delete_TqJSRegExp
    }
}

impl unique_ptr_TqJSRegExpStringIterator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSRegExpStringIterator {
        this as *mut default_delete_TqJSRegExpStringIterator
    }
}

impl unique_ptr_TqJSRelativeTimeFormat {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSRelativeTimeFormat {
        this as *mut default_delete_TqJSRelativeTimeFormat
    }
}

impl unique_ptr_TqJSSegmentIterator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSSegmentIterator {
        this as *mut default_delete_TqJSSegmentIterator
    }
}

impl unique_ptr_TqJSSegmenter {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSSegmenter {
        this as *mut default_delete_TqJSSegmenter
    }
}

impl unique_ptr_TqJSSegments {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSSegments {
        this as *mut default_delete_TqJSSegments
    }
}

impl unique_ptr_TqJSSet {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSSet { this as *mut default_delete_TqJSSet }
}

impl unique_ptr_TqJSSetIterator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSSetIterator {
        this as *mut default_delete_TqJSSetIterator
    }
}

impl unique_ptr_TqJSShadowRealm {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSShadowRealm {
        this as *mut default_delete_TqJSShadowRealm
    }
}

impl unique_ptr_TqJSSpecialObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSSpecialObject {
        this as *mut default_delete_TqJSSpecialObject
    }
}

impl unique_ptr_TqJSStringIterator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSStringIterator {
        this as *mut default_delete_TqJSStringIterator
    }
}

impl unique_ptr_TqJSSyncDisposableStack {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSSyncDisposableStack {
        this as *mut default_delete_TqJSSyncDisposableStack
    }
}

impl unique_ptr_TqJSTemporalDuration {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSTemporalDuration {
        this as *mut default_delete_TqJSTemporalDuration
    }
}

impl unique_ptr_TqJSTemporalInstant {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSTemporalInstant {
        this as *mut default_delete_TqJSTemporalInstant
    }
}

impl unique_ptr_TqJSTemporalPlainDate {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSTemporalPlainDate {
        this as *mut default_delete_TqJSTemporalPlainDate
    }
}

impl unique_ptr_TqJSTemporalPlainDateTime {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSTemporalPlainDateTime {
        this as *mut default_delete_TqJSTemporalPlainDateTime
    }
}

impl unique_ptr_TqJSTemporalPlainMonthDay {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSTemporalPlainMonthDay {
        this as *mut default_delete_TqJSTemporalPlainMonthDay
    }
}

impl unique_ptr_TqJSTemporalPlainTime {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSTemporalPlainTime {
        this as *mut default_delete_TqJSTemporalPlainTime
    }
}

impl unique_ptr_TqJSTemporalPlainYearMonth {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSTemporalPlainYearMonth {
        this as *mut default_delete_TqJSTemporalPlainYearMonth
    }
}

impl unique_ptr_TqJSTemporalZonedDateTime {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSTemporalZonedDateTime {
        this as *mut default_delete_TqJSTemporalZonedDateTime
    }
}

impl unique_ptr_TqJSTypedArray {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSTypedArray {
        this as *mut default_delete_TqJSTypedArray
    }
}

impl unique_ptr_TqJSV8BreakIterator {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSV8BreakIterator {
        this as *mut default_delete_TqJSV8BreakIterator
    }
}

impl unique_ptr_TqJSValidIteratorWrapper {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSValidIteratorWrapper {
        this as *mut default_delete_TqJSValidIteratorWrapper
    }
}

impl unique_ptr_TqJSWeakCollection {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSWeakCollection {
        this as *mut default_delete_TqJSWeakCollection
    }
}

impl unique_ptr_TqJSWeakMap {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSWeakMap {
        this as *mut default_delete_TqJSWeakMap
    }
}

impl unique_ptr_TqJSWeakRef {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSWeakRef {
        this as *mut default_delete_TqJSWeakRef
    }
}

impl unique_ptr_TqJSWeakSet {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSWeakSet {
        this as *mut default_delete_TqJSWeakSet
    }
}

impl unique_ptr_TqJSWrappedFunction {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqJSWrappedFunction {
        this as *mut default_delete_TqJSWrappedFunction
    }
}

impl unique_ptr_TqMap {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqMap { this as *mut default_delete_TqMap }
}

impl unique_ptr_TqMegaDomHandler {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqMegaDomHandler {
        this as *mut default_delete_TqMegaDomHandler
    }
}

impl unique_ptr_TqMicrotask {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqMicrotask {
        this as *mut default_delete_TqMicrotask
    }
}

impl unique_ptr_TqModule {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqModule { this as *mut default_delete_TqModule }
}

impl unique_ptr_TqModuleRequest {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqModuleRequest {
        this as *mut default_delete_TqModuleRequest
    }
}

impl unique_ptr_TqName {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqName { this as *mut default_delete_TqName }
}

impl unique_ptr_TqObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqObject { this as *mut default_delete_TqObject }
}

impl unique_ptr_TqObjectBoilerplateDescription {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqObjectBoilerplateDescription {
        this as *mut default_delete_TqObjectBoilerplateDescription
    }
}

impl unique_ptr_TqObjectTemplateInfo {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqObjectTemplateInfo {
        this as *mut default_delete_TqObjectTemplateInfo
    }
}

impl unique_ptr_TqOddball {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqOddball {
        this as *mut default_delete_TqOddball
    }
}

impl unique_ptr_TqOnHeapBasicBlockProfilerData {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqOnHeapBasicBlockProfilerData {
        this as *mut default_delete_TqOnHeapBasicBlockProfilerData
    }
}

impl unique_ptr_TqPreparseData {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqPreparseData {
        this as *mut default_delete_TqPreparseData
    }
}

impl unique_ptr_TqPrimitiveHeapObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqPrimitiveHeapObject {
        this as *mut default_delete_TqPrimitiveHeapObject
    }
}

impl unique_ptr_TqPromiseCapability {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqPromiseCapability {
        this as *mut default_delete_TqPromiseCapability
    }
}

impl unique_ptr_TqPromiseFulfillReactionJobTask {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqPromiseFulfillReactionJobTask {
        this as *mut default_delete_TqPromiseFulfillReactionJobTask
    }
}

impl unique_ptr_TqPromiseReaction {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqPromiseReaction {
        this as *mut default_delete_TqPromiseReaction
    }
}

impl unique_ptr_TqPromiseReactionJobTask {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqPromiseReactionJobTask {
        this as *mut default_delete_TqPromiseReactionJobTask
    }
}

impl unique_ptr_TqPromiseRejectReactionJobTask {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqPromiseRejectReactionJobTask {
        this as *mut default_delete_TqPromiseRejectReactionJobTask
    }
}

impl unique_ptr_TqPromiseResolveThenableJobTask {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqPromiseResolveThenableJobTask {
        this as *mut default_delete_TqPromiseResolveThenableJobTask
    }
}

impl unique_ptr_TqPropertyArray {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqPropertyArray {
        this as *mut default_delete_TqPropertyArray
    }
}

impl unique_ptr_TqPropertyCell {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqPropertyCell {
        this as *mut default_delete_TqPropertyCell
    }
}

impl unique_ptr_TqPropertyDescriptorObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqPropertyDescriptorObject {
        this as *mut default_delete_TqPropertyDescriptorObject
    }
}

impl unique_ptr_TqProtectedFixedArray {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqProtectedFixedArray {
        this as *mut default_delete_TqProtectedFixedArray
    }
}

impl unique_ptr_TqProtectedWeakFixedArray {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqProtectedWeakFixedArray {
        this as *mut default_delete_TqProtectedWeakFixedArray
    }
}

impl unique_ptr_TqPrototypeInfo {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqPrototypeInfo {
        this as *mut default_delete_TqPrototypeInfo
    }
}

impl unique_ptr_TqPrototypeSharedClosureInfo {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqPrototypeSharedClosureInfo {
        this as *mut default_delete_TqPrototypeSharedClosureInfo
    }
}

impl unique_ptr_TqRegExpBoilerplateDescription {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqRegExpBoilerplateDescription {
        this as *mut default_delete_TqRegExpBoilerplateDescription
    }
}

impl unique_ptr_TqRegExpData {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqRegExpData {
        this as *mut default_delete_TqRegExpData
    }
}

impl unique_ptr_TqRegExpDataWrapper {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqRegExpDataWrapper {
        this as *mut default_delete_TqRegExpDataWrapper
    }
}

impl unique_ptr_TqRegExpMatchInfo {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqRegExpMatchInfo {
        this as *mut default_delete_TqRegExpMatchInfo
    }
}

impl unique_ptr_TqScopeInfo {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqScopeInfo {
        this as *mut default_delete_TqScopeInfo
    }
}

impl unique_ptr_TqScript {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqScript { this as *mut default_delete_TqScript }
}

impl unique_ptr_TqScriptContextTable {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqScriptContextTable {
        this as *mut default_delete_TqScriptContextTable
    }
}

impl unique_ptr_TqScriptOrModule {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqScriptOrModule {
        this as *mut default_delete_TqScriptOrModule
    }
}

impl unique_ptr_TqSeqOneByteString {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqSeqOneByteString {
        this as *mut default_delete_TqSeqOneByteString
    }
}

impl unique_ptr_TqSeqTwoByteString {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqSeqTwoByteString {
        this as *mut default_delete_TqSeqTwoByteString
    }
}

impl unique_ptr_TqSharedFunctionInfo {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqSharedFunctionInfo {
        this as *mut default_delete_TqSharedFunctionInfo
    }
}

impl unique_ptr_TqSharedFunctionInfoWrapper {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqSharedFunctionInfoWrapper {
        this as *mut default_delete_TqSharedFunctionInfoWrapper
    }
}

impl unique_ptr_TqSlicedString {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqSlicedString {
        this as *mut default_delete_TqSlicedString
    }
}

impl unique_ptr_TqSloppyArgumentsElements {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqSloppyArgumentsElements {
        this as *mut default_delete_TqSloppyArgumentsElements
    }
}

impl unique_ptr_TqSmallOrderedHashMap {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqSmallOrderedHashMap {
        this as *mut default_delete_TqSmallOrderedHashMap
    }
}

impl unique_ptr_TqSmallOrderedHashSet {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqSmallOrderedHashSet {
        this as *mut default_delete_TqSmallOrderedHashSet
    }
}

impl unique_ptr_TqSmallOrderedHashTable {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqSmallOrderedHashTable {
        this as *mut default_delete_TqSmallOrderedHashTable
    }
}

impl unique_ptr_TqSmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqSmallOrderedNameDictionary {
        this as *mut default_delete_TqSmallOrderedNameDictionary
    }
}

impl unique_ptr_TqSortState {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqSortState {
        this as *mut default_delete_TqSortState
    }
}

impl unique_ptr_TqSourceTextModule {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqSourceTextModule {
        this as *mut default_delete_TqSourceTextModule
    }
}

impl unique_ptr_TqSourceTextModuleInfoEntry {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqSourceTextModuleInfoEntry {
        this as *mut default_delete_TqSourceTextModuleInfoEntry
    }
}

impl unique_ptr_TqStackFrameInfo {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqStackFrameInfo {
        this as *mut default_delete_TqStackFrameInfo
    }
}

impl unique_ptr_TqStackTraceInfo {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqStackTraceInfo {
        this as *mut default_delete_TqStackTraceInfo
    }
}

impl unique_ptr_TqString {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqString { this as *mut default_delete_TqString }
}

impl unique_ptr_TqStruct {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqStruct { this as *mut default_delete_TqStruct }
}

impl unique_ptr_TqSwissNameDictionary {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqSwissNameDictionary {
        this as *mut default_delete_TqSwissNameDictionary
    }
}

impl unique_ptr_TqSymbol {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqSymbol { this as *mut default_delete_TqSymbol }
}

impl unique_ptr_TqSyntheticModule {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqSyntheticModule {
        this as *mut default_delete_TqSyntheticModule
    }
}

impl unique_ptr_TqTemplateInfo {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqTemplateInfo {
        this as *mut default_delete_TqTemplateInfo
    }
}

impl unique_ptr_TqTemplateInfoWithProperties {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqTemplateInfoWithProperties {
        this as *mut default_delete_TqTemplateInfoWithProperties
    }
}

impl unique_ptr_TqTemplateObjectDescription {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqTemplateObjectDescription {
        this as *mut default_delete_TqTemplateObjectDescription
    }
}

impl unique_ptr_TqThinString {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqThinString {
        this as *mut default_delete_TqThinString
    }
}

impl unique_ptr_TqTrustedByteArray {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqTrustedByteArray {
        this as *mut default_delete_TqTrustedByteArray
    }
}

impl unique_ptr_TqTrustedFixedArray {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqTrustedFixedArray {
        this as *mut default_delete_TqTrustedFixedArray
    }
}

impl unique_ptr_TqTrustedFixedArrayBase {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqTrustedFixedArrayBase {
        this as *mut default_delete_TqTrustedFixedArrayBase
    }
}

impl unique_ptr_TqTrustedForeign {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqTrustedForeign {
        this as *mut default_delete_TqTrustedForeign
    }
}

impl unique_ptr_TqTrustedObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqTrustedObject {
        this as *mut default_delete_TqTrustedObject
    }
}

impl unique_ptr_TqTrustedWeakFixedArray {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqTrustedWeakFixedArray {
        this as *mut default_delete_TqTrustedWeakFixedArray
    }
}

impl unique_ptr_TqTurbofanBitsetType {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqTurbofanBitsetType {
        this as *mut default_delete_TqTurbofanBitsetType
    }
}

impl unique_ptr_TqTurbofanHeapConstantType {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqTurbofanHeapConstantType {
        this as *mut default_delete_TqTurbofanHeapConstantType
    }
}

impl unique_ptr_cfa2 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_8152 { this as *mut default_delete_8152 }
}

impl unique_ptr_TqTurbofanRangeType {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqTurbofanRangeType {
        this as *mut default_delete_TqTurbofanRangeType
    }
}

impl unique_ptr_TqTurbofanType {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqTurbofanType {
        this as *mut default_delete_TqTurbofanType
    }
}

impl unique_ptr_TqTurbofanUnionType {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqTurbofanUnionType {
        this as *mut default_delete_TqTurbofanUnionType
    }
}

impl unique_ptr_TqTurboshaftFloat64RangeType {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqTurboshaftFloat64RangeType {
        this as *mut default_delete_TqTurboshaftFloat64RangeType
    }
}

impl unique_ptr_TqTurboshaftFloat64SetType {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqTurboshaftFloat64SetType {
        this as *mut default_delete_TqTurboshaftFloat64SetType
    }
}

impl unique_ptr_TqTurboshaftFloat64Type {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqTurboshaftFloat64Type {
        this as *mut default_delete_TqTurboshaftFloat64Type
    }
}

impl unique_ptr_TqTurboshaftType {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqTurboshaftType {
        this as *mut default_delete_TqTurboshaftType
    }
}

impl unique_ptr_TqTurboshaftWord32RangeType {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqTurboshaftWord32RangeType {
        this as *mut default_delete_TqTurboshaftWord32RangeType
    }
}

impl unique_ptr_TqTurboshaftWord32SetType {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqTurboshaftWord32SetType {
        this as *mut default_delete_TqTurboshaftWord32SetType
    }
}

impl unique_ptr_TqTurboshaftWord32Type {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqTurboshaftWord32Type {
        this as *mut default_delete_TqTurboshaftWord32Type
    }
}

impl unique_ptr_TqTurboshaftWord64RangeType {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqTurboshaftWord64RangeType {
        this as *mut default_delete_TqTurboshaftWord64RangeType
    }
}

impl unique_ptr_TqTurboshaftWord64SetType {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqTurboshaftWord64SetType {
        this as *mut default_delete_TqTurboshaftWord64SetType
    }
}

impl unique_ptr_TqTurboshaftWord64Type {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqTurboshaftWord64Type {
        this as *mut default_delete_TqTurboshaftWord64Type
    }
}

impl unique_ptr_TqUncompiledData {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqUncompiledData {
        this as *mut default_delete_TqUncompiledData
    }
}

impl unique_ptr_TqUncompiledDataWithPreparseData {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqUncompiledDataWithPreparseData {
        this as *mut default_delete_TqUncompiledDataWithPreparseData
    }
}

impl unique_ptr_b927 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_c134 { this as *mut default_delete_c134 }
}

impl unique_ptr_5d6f {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_57af { this as *mut default_delete_57af }
}

impl unique_ptr_0e67 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_3914 { this as *mut default_delete_3914 }
}

impl unique_ptr_TqUninitializedHeapNumber {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqUninitializedHeapNumber {
        this as *mut default_delete_TqUninitializedHeapNumber
    }
}

impl unique_ptr_TqWasmArray {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmArray {
        this as *mut default_delete_TqWasmArray
    }
}

impl unique_ptr_TqWasmCapiFunctionData {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmCapiFunctionData {
        this as *mut default_delete_TqWasmCapiFunctionData
    }
}

impl unique_ptr_TqWasmContinuationObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmContinuationObject {
        this as *mut default_delete_TqWasmContinuationObject
    }
}

impl unique_ptr_TqWasmCustomMap {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmCustomMap {
        this as *mut default_delete_TqWasmCustomMap
    }
}

impl unique_ptr_TqWasmCustomMapWrapper {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmCustomMapWrapper {
        this as *mut default_delete_TqWasmCustomMapWrapper
    }
}

impl unique_ptr_TqWasmExceptionTag {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmExceptionTag {
        this as *mut default_delete_TqWasmExceptionTag
    }
}

impl unique_ptr_TqWasmExportedFunctionData {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmExportedFunctionData {
        this as *mut default_delete_TqWasmExportedFunctionData
    }
}

impl unique_ptr_TqWasmFastApiCallData {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmFastApiCallData {
        this as *mut default_delete_TqWasmFastApiCallData
    }
}

impl unique_ptr_TqWasmFuncRef {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmFuncRef {
        this as *mut default_delete_TqWasmFuncRef
    }
}

impl unique_ptr_TqWasmFunctionData {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmFunctionData {
        this as *mut default_delete_TqWasmFunctionData
    }
}

impl unique_ptr_TqWasmGlobalObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmGlobalObject {
        this as *mut default_delete_TqWasmGlobalObject
    }
}

impl unique_ptr_TqWasmImportData {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmImportData {
        this as *mut default_delete_TqWasmImportData
    }
}

impl unique_ptr_TqWasmInstanceObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmInstanceObject {
        this as *mut default_delete_TqWasmInstanceObject
    }
}

impl unique_ptr_TqWasmInternalFunction {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmInternalFunction {
        this as *mut default_delete_TqWasmInternalFunction
    }
}

impl unique_ptr_TqWasmMemoryObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmMemoryObject {
        this as *mut default_delete_TqWasmMemoryObject
    }
}

impl unique_ptr_TqWasmModuleObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmModuleObject {
        this as *mut default_delete_TqWasmModuleObject
    }
}

impl unique_ptr_TqWasmObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmObject {
        this as *mut default_delete_TqWasmObject
    }
}

impl unique_ptr_TqWasmResumeData {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmResumeData {
        this as *mut default_delete_TqWasmResumeData
    }
}

impl unique_ptr_TqWasmStackObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmStackObject {
        this as *mut default_delete_TqWasmStackObject
    }
}

impl unique_ptr_TqWasmStringViewIter {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmStringViewIter {
        this as *mut default_delete_TqWasmStringViewIter
    }
}

impl unique_ptr_TqWasmStruct {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmStruct {
        this as *mut default_delete_TqWasmStruct
    }
}

impl unique_ptr_TqWasmSuspenderObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmSuspenderObject {
        this as *mut default_delete_TqWasmSuspenderObject
    }
}

impl unique_ptr_TqWasmSuspendingObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmSuspendingObject {
        this as *mut default_delete_TqWasmSuspendingObject
    }
}

impl unique_ptr_TqWasmTableObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmTableObject {
        this as *mut default_delete_TqWasmTableObject
    }
}

impl unique_ptr_TqWasmTagObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmTagObject {
        this as *mut default_delete_TqWasmTagObject
    }
}

impl unique_ptr_TqWasmTypeInfo {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWasmTypeInfo {
        this as *mut default_delete_TqWasmTypeInfo
    }
}

impl unique_ptr_TqWeakArrayList {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWeakArrayList {
        this as *mut default_delete_TqWeakArrayList
    }
}

impl unique_ptr_TqWeakCell {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWeakCell {
        this as *mut default_delete_TqWeakCell
    }
}

impl unique_ptr_TqWeakFixedArray {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWeakFixedArray {
        this as *mut default_delete_TqWeakFixedArray
    }
}

impl unique_ptr_TqWeakHomomorphicFixedArray {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TqWeakHomomorphicFixedArray {
        this as *mut default_delete_TqWeakHomomorphicFixedArray
    }
}

impl unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_ObjectPropertiesResult {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ObjectPropertiesResult {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ObjectPropertiesResult>();
        t
    }
}

impl unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ObjectProperty {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ObjectProperty>();
        t
    }
}

impl unique_ptr_StackFrameResult {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut StackFrameResult {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<StackFrameResult>();
        t
    }
}

impl unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut StructProperty {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<StructProperty>();
        t
    }
}

impl unique_ptr_TqAccessCheckInfo {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqAccessCheckInfo {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqAccessCheckInfo>();
        t
    }
}

impl unique_ptr_TqAccessorInfo {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqAccessorInfo {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqAccessorInfo>();
        t
    }
}

impl unique_ptr_TqAliasedArgumentsEntry {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqAliasedArgumentsEntry {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqAliasedArgumentsEntry>();
        t
    }
}

impl unique_ptr_TqArrayBoilerplateDescription {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqArrayBoilerplateDescription {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqArrayBoilerplateDescription>();
        t
    }
}

impl unique_ptr_TqArrayList {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqArrayList {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqArrayList>();
        t
    }
}

impl unique_ptr_TqAsyncGeneratorRequest {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqAsyncGeneratorRequest {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqAsyncGeneratorRequest>();
        t
    }
}

impl unique_ptr_TqAsyncResumeTask {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqAsyncResumeTask {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqAsyncResumeTask>();
        t
    }
}

impl unique_ptr_TqAtomRegExpData {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqAtomRegExpData {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqAtomRegExpData>();
        t
    }
}

impl unique_ptr_TqBreakPoint {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqBreakPoint {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqBreakPoint>();
        t
    }
}

impl unique_ptr_TqBreakPointInfo {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqBreakPointInfo {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqBreakPointInfo>();
        t
    }
}

impl unique_ptr_TqByteArray {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqByteArray {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqByteArray>();
        t
    }
}

impl unique_ptr_TqBytecodeArray {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqBytecodeArray {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqBytecodeArray>();
        t
    }
}

impl unique_ptr_TqBytecodeWrapper {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqBytecodeWrapper {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqBytecodeWrapper>();
        t
    }
}

impl unique_ptr_TqCallSiteInfo {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqCallSiteInfo {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqCallSiteInfo>();
        t
    }
}

impl unique_ptr_TqCallableTask {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqCallableTask {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqCallableTask>();
        t
    }
}

impl unique_ptr_TqCallbackTask {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqCallbackTask {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqCallbackTask>();
        t
    }
}

impl unique_ptr_TqCell {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqCell {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqCell>();
        t
    }
}

impl unique_ptr_TqClassBoilerplate {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqClassBoilerplate {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqClassBoilerplate>();
        t
    }
}

impl unique_ptr_TqClosureFeedbackCellArray {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqClosureFeedbackCellArray {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqClosureFeedbackCellArray>();
        t
    }
}

impl unique_ptr_TqConsString {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqConsString {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqConsString>();
        t
    }
}

impl unique_ptr_TqContext {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqContext {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqContext>();
        t
    }
}

impl unique_ptr_TqContextCell {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqContextCell {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqContextCell>();
        t
    }
}

impl unique_ptr_TqCoverageInfo {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqCoverageInfo {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqCoverageInfo>();
        t
    }
}

impl unique_ptr_TqCppGCManagedBase {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqCppGCManagedBase {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqCppGCManagedBase>();
        t
    }
}

impl unique_ptr_TqCppHeapExternalObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqCppHeapExternalObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqCppHeapExternalObject>();
        t
    }
}

impl unique_ptr_TqDataHandler {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqDataHandler {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqDataHandler>();
        t
    }
}

impl unique_ptr_TqDebugInfo {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqDebugInfo {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqDebugInfo>();
        t
    }
}

impl unique_ptr_TqDebugScriptScopeInfo {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqDebugScriptScopeInfo {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqDebugScriptScopeInfo>();
        t
    }
}

impl unique_ptr_TqDescriptorArray {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqDescriptorArray {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqDescriptorArray>();
        t
    }
}

impl unique_ptr_TqDictionaryTemplateInfo {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqDictionaryTemplateInfo {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqDictionaryTemplateInfo>();
        t
    }
}

impl unique_ptr_TqEmbedderDataArray {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqEmbedderDataArray {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqEmbedderDataArray>();
        t
    }
}

impl unique_ptr_TqEnumCache {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqEnumCache {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqEnumCache>();
        t
    }
}

impl unique_ptr_TqErrorStackData {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqErrorStackData {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqErrorStackData>();
        t
    }
}

impl unique_ptr_TqExposedTrustedObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqExposedTrustedObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqExposedTrustedObject>();
        t
    }
}

impl unique_ptr_TqExternalOneByteString {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqExternalOneByteString {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqExternalOneByteString>();
        t
    }
}

impl unique_ptr_TqExternalTwoByteString {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqExternalTwoByteString {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqExternalTwoByteString>();
        t
    }
}

impl unique_ptr_TqFeedbackCell {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqFeedbackCell {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqFeedbackCell>();
        t
    }
}

impl unique_ptr_TqFeedbackMetadata {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqFeedbackMetadata {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqFeedbackMetadata>();
        t
    }
}

impl unique_ptr_TqFeedbackVector {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqFeedbackVector {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqFeedbackVector>();
        t
    }
}

impl unique_ptr_TqFixedArray {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqFixedArray {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqFixedArray>();
        t
    }
}

impl unique_ptr_TqFixedArrayBase {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqFixedArrayBase {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqFixedArrayBase>();
        t
    }
}

impl unique_ptr_TqFixedDoubleArray {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqFixedDoubleArray {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqFixedDoubleArray>();
        t
    }
}

impl unique_ptr_TqForInEnumeratorHolder {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqForInEnumeratorHolder {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqForInEnumeratorHolder>();
        t
    }
}

impl unique_ptr_TqForeign {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqForeign {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqForeign>();
        t
    }
}

impl unique_ptr_TqFunctionTemplateInfo {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqFunctionTemplateInfo {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqFunctionTemplateInfo>();
        t
    }
}

impl unique_ptr_TqFunctionTemplateRareData {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqFunctionTemplateRareData {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqFunctionTemplateRareData>();
        t
    }
}

impl unique_ptr_TqHeapNumber {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqHeapNumber {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqHeapNumber>();
        t
    }
}

impl unique_ptr_TqHeapObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqHeapObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqHeapObject>();
        t
    }
}

impl unique_ptr_TqInterceptorInfo {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqInterceptorInfo {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqInterceptorInfo>();
        t
    }
}

impl unique_ptr_TqInterpreterData {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqInterpreterData {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqInterpreterData>();
        t
    }
}

impl unique_ptr_TqIrRegExpData {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqIrRegExpData {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqIrRegExpData>();
        t
    }
}

impl unique_ptr_TqJSAPIObjectWithEmbedderSlots {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSAPIObjectWithEmbedderSlots {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSAPIObjectWithEmbedderSlots>();
        t
    }
}

impl unique_ptr_TqJSArgumentsObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSArgumentsObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSArgumentsObject>();
        t
    }
}

impl unique_ptr_TqJSArray {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSArray {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSArray>();
        t
    }
}

impl unique_ptr_TqJSArrayBuffer {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSArrayBuffer {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSArrayBuffer>();
        t
    }
}

impl unique_ptr_TqJSArrayBufferView {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSArrayBufferView {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSArrayBufferView>();
        t
    }
}

impl unique_ptr_TqJSArrayIterator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSArrayIterator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSArrayIterator>();
        t
    }
}

impl unique_ptr_TqJSAsyncDisposableStack {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSAsyncDisposableStack {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSAsyncDisposableStack>();
        t
    }
}

impl unique_ptr_TqJSAsyncFromSyncIterator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSAsyncFromSyncIterator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSAsyncFromSyncIterator>();
        t
    }
}

impl unique_ptr_TqJSAsyncFunctionObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSAsyncFunctionObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSAsyncFunctionObject>();
        t
    }
}

impl unique_ptr_TqJSAsyncGeneratorObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSAsyncGeneratorObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSAsyncGeneratorObject>();
        t
    }
}

impl unique_ptr_TqJSBoundFunction {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSBoundFunction {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSBoundFunction>();
        t
    }
}

impl unique_ptr_TqJSCollator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSCollator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSCollator>();
        t
    }
}

impl unique_ptr_TqJSCollection {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSCollection {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSCollection>();
        t
    }
}

impl unique_ptr_TqJSCollectionIterator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSCollectionIterator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSCollectionIterator>();
        t
    }
}

impl unique_ptr_TqJSCustomElementsObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSCustomElementsObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSCustomElementsObject>();
        t
    }
}

impl unique_ptr_TqJSDataView {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSDataView {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSDataView>();
        t
    }
}

impl unique_ptr_TqJSDataViewOrRabGsabDataView {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSDataViewOrRabGsabDataView {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSDataViewOrRabGsabDataView>();
        t
    }
}

impl unique_ptr_TqJSDate {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSDate {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSDate>();
        t
    }
}

impl unique_ptr_TqJSDateTimeFormat {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSDateTimeFormat {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSDateTimeFormat>();
        t
    }
}

impl unique_ptr_TqJSDeferredModuleNamespace {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSDeferredModuleNamespace {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSDeferredModuleNamespace>();
        t
    }
}

impl unique_ptr_TqJSDetachedTypedArray {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSDetachedTypedArray {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSDetachedTypedArray>();
        t
    }
}

impl unique_ptr_TqJSDisplayNames {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSDisplayNames {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSDisplayNames>();
        t
    }
}

impl unique_ptr_TqJSDisposableStackBase {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSDisposableStackBase {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSDisposableStackBase>();
        t
    }
}

impl unique_ptr_TqJSDurationFormat {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSDurationFormat {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSDurationFormat>();
        t
    }
}

impl unique_ptr_TqJSExternalObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSExternalObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSExternalObject>();
        t
    }
}

impl unique_ptr_TqJSFinalizationRegistry {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSFinalizationRegistry {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSFinalizationRegistry>();
        t
    }
}

impl unique_ptr_TqJSFunction {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSFunction {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSFunction>();
        t
    }
}

impl unique_ptr_30c3 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSFunctionOrBoundFunctionOrWrappedFunction {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSFunctionOrBoundFunctionOrWrappedFunction>();
        t
    }
}

impl unique_ptr_TqJSFunctionWithPrototype {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSFunctionWithPrototype {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSFunctionWithPrototype>();
        t
    }
}

impl unique_ptr_TqJSFunctionWithoutPrototype {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSFunctionWithoutPrototype {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSFunctionWithoutPrototype>();
        t
    }
}

impl unique_ptr_TqJSGeneratorObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSGeneratorObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSGeneratorObject>();
        t
    }
}

impl unique_ptr_TqJSGlobalObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSGlobalObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSGlobalObject>();
        t
    }
}

impl unique_ptr_TqJSGlobalProxy {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSGlobalProxy {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSGlobalProxy>();
        t
    }
}

impl unique_ptr_TqJSIteratorConcatHelper {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSIteratorConcatHelper {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSIteratorConcatHelper>();
        t
    }
}

impl unique_ptr_TqJSIteratorDropHelper {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSIteratorDropHelper {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSIteratorDropHelper>();
        t
    }
}

impl unique_ptr_TqJSIteratorFilterHelper {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSIteratorFilterHelper {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSIteratorFilterHelper>();
        t
    }
}

impl unique_ptr_TqJSIteratorFlatMapHelper {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSIteratorFlatMapHelper {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSIteratorFlatMapHelper>();
        t
    }
}

impl unique_ptr_TqJSIteratorHelper {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSIteratorHelper {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSIteratorHelper>();
        t
    }
}

impl unique_ptr_TqJSIteratorHelperSimple {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSIteratorHelperSimple {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSIteratorHelperSimple>();
        t
    }
}

impl unique_ptr_TqJSIteratorMapHelper {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSIteratorMapHelper {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSIteratorMapHelper>();
        t
    }
}

impl unique_ptr_TqJSIteratorTakeHelper {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSIteratorTakeHelper {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSIteratorTakeHelper>();
        t
    }
}

impl unique_ptr_TqJSIteratorZipHelper {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSIteratorZipHelper {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSIteratorZipHelper>();
        t
    }
}

impl unique_ptr_TqJSIteratorZipKeyedHelper {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSIteratorZipKeyedHelper {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSIteratorZipKeyedHelper>();
        t
    }
}

impl unique_ptr_TqJSListFormat {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSListFormat {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSListFormat>();
        t
    }
}

impl unique_ptr_TqJSLocale {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSLocale {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSLocale>();
        t
    }
}

impl unique_ptr_TqJSMap {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSMap {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSMap>();
        t
    }
}

impl unique_ptr_TqJSMapIterator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSMapIterator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSMapIterator>();
        t
    }
}

impl unique_ptr_TqJSMessageObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSMessageObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSMessageObject>();
        t
    }
}

impl unique_ptr_TqJSModuleNamespace {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSModuleNamespace {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSModuleNamespace>();
        t
    }
}

impl unique_ptr_TqJSNumberFormat {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSNumberFormat {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSNumberFormat>();
        t
    }
}

impl unique_ptr_TqJSObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSObject>();
        t
    }
}

impl unique_ptr_TqJSObjectWithEmbedderSlots {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSObjectWithEmbedderSlots {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSObjectWithEmbedderSlots>();
        t
    }
}

impl unique_ptr_TqJSPluralRules {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSPluralRules {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSPluralRules>();
        t
    }
}

impl unique_ptr_TqJSPrimitiveWrapper {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSPrimitiveWrapper {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSPrimitiveWrapper>();
        t
    }
}

impl unique_ptr_TqJSPromise {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSPromise {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSPromise>();
        t
    }
}

impl unique_ptr_TqJSProxy {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSProxy {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSProxy>();
        t
    }
}

impl unique_ptr_TqJSRabGsabDataView {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSRabGsabDataView {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSRabGsabDataView>();
        t
    }
}

impl unique_ptr_TqJSRawJson {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSRawJson {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSRawJson>();
        t
    }
}

impl unique_ptr_TqJSReceiver {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSReceiver {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSReceiver>();
        t
    }
}

impl unique_ptr_TqJSRegExp {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSRegExp {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSRegExp>();
        t
    }
}

impl unique_ptr_TqJSRegExpStringIterator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSRegExpStringIterator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSRegExpStringIterator>();
        t
    }
}

impl unique_ptr_TqJSRelativeTimeFormat {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSRelativeTimeFormat {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSRelativeTimeFormat>();
        t
    }
}

impl unique_ptr_TqJSSegmentIterator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSSegmentIterator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSSegmentIterator>();
        t
    }
}

impl unique_ptr_TqJSSegmenter {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSSegmenter {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSSegmenter>();
        t
    }
}

impl unique_ptr_TqJSSegments {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSSegments {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSSegments>();
        t
    }
}

impl unique_ptr_TqJSSet {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSSet {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSSet>();
        t
    }
}

impl unique_ptr_TqJSSetIterator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSSetIterator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSSetIterator>();
        t
    }
}

impl unique_ptr_TqJSShadowRealm {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSShadowRealm {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSShadowRealm>();
        t
    }
}

impl unique_ptr_TqJSSpecialObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSSpecialObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSSpecialObject>();
        t
    }
}

impl unique_ptr_TqJSStringIterator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSStringIterator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSStringIterator>();
        t
    }
}

impl unique_ptr_TqJSSyncDisposableStack {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSSyncDisposableStack {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSSyncDisposableStack>();
        t
    }
}

impl unique_ptr_TqJSTemporalDuration {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSTemporalDuration {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSTemporalDuration>();
        t
    }
}

impl unique_ptr_TqJSTemporalInstant {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSTemporalInstant {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSTemporalInstant>();
        t
    }
}

impl unique_ptr_TqJSTemporalPlainDate {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSTemporalPlainDate {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSTemporalPlainDate>();
        t
    }
}

impl unique_ptr_TqJSTemporalPlainDateTime {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSTemporalPlainDateTime {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSTemporalPlainDateTime>();
        t
    }
}

impl unique_ptr_TqJSTemporalPlainMonthDay {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSTemporalPlainMonthDay {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSTemporalPlainMonthDay>();
        t
    }
}

impl unique_ptr_TqJSTemporalPlainTime {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSTemporalPlainTime {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSTemporalPlainTime>();
        t
    }
}

impl unique_ptr_TqJSTemporalPlainYearMonth {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSTemporalPlainYearMonth {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSTemporalPlainYearMonth>();
        t
    }
}

impl unique_ptr_TqJSTemporalZonedDateTime {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSTemporalZonedDateTime {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSTemporalZonedDateTime>();
        t
    }
}

impl unique_ptr_TqJSTypedArray {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSTypedArray {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSTypedArray>();
        t
    }
}

impl unique_ptr_TqJSV8BreakIterator {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSV8BreakIterator {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSV8BreakIterator>();
        t
    }
}

impl unique_ptr_TqJSValidIteratorWrapper {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSValidIteratorWrapper {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSValidIteratorWrapper>();
        t
    }
}

impl unique_ptr_TqJSWeakCollection {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSWeakCollection {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSWeakCollection>();
        t
    }
}

impl unique_ptr_TqJSWeakMap {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSWeakMap {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSWeakMap>();
        t
    }
}

impl unique_ptr_TqJSWeakRef {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSWeakRef {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSWeakRef>();
        t
    }
}

impl unique_ptr_TqJSWeakSet {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSWeakSet {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSWeakSet>();
        t
    }
}

impl unique_ptr_TqJSWrappedFunction {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqJSWrappedFunction {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqJSWrappedFunction>();
        t
    }
}

impl unique_ptr_TqMap {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqMap {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqMap>();
        t
    }
}

impl unique_ptr_TqMegaDomHandler {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqMegaDomHandler {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqMegaDomHandler>();
        t
    }
}

impl unique_ptr_TqMicrotask {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqMicrotask {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqMicrotask>();
        t
    }
}

impl unique_ptr_TqModule {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqModule {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqModule>();
        t
    }
}

impl unique_ptr_TqModuleRequest {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqModuleRequest {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqModuleRequest>();
        t
    }
}

impl unique_ptr_TqName {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqName {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqName>();
        t
    }
}

impl unique_ptr_TqObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqObject>();
        t
    }
}

impl unique_ptr_TqObjectBoilerplateDescription {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqObjectBoilerplateDescription {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqObjectBoilerplateDescription>();
        t
    }
}

impl unique_ptr_TqObjectTemplateInfo {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqObjectTemplateInfo {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqObjectTemplateInfo>();
        t
    }
}

impl unique_ptr_TqOddball {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqOddball {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqOddball>();
        t
    }
}

impl unique_ptr_TqOnHeapBasicBlockProfilerData {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqOnHeapBasicBlockProfilerData {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqOnHeapBasicBlockProfilerData>();
        t
    }
}

impl unique_ptr_TqPreparseData {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqPreparseData {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqPreparseData>();
        t
    }
}

impl unique_ptr_TqPrimitiveHeapObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqPrimitiveHeapObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqPrimitiveHeapObject>();
        t
    }
}

impl unique_ptr_TqPromiseCapability {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqPromiseCapability {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqPromiseCapability>();
        t
    }
}

impl unique_ptr_TqPromiseFulfillReactionJobTask {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqPromiseFulfillReactionJobTask {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqPromiseFulfillReactionJobTask>();
        t
    }
}

impl unique_ptr_TqPromiseReaction {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqPromiseReaction {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqPromiseReaction>();
        t
    }
}

impl unique_ptr_TqPromiseReactionJobTask {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqPromiseReactionJobTask {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqPromiseReactionJobTask>();
        t
    }
}

impl unique_ptr_TqPromiseRejectReactionJobTask {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqPromiseRejectReactionJobTask {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqPromiseRejectReactionJobTask>();
        t
    }
}

impl unique_ptr_TqPromiseResolveThenableJobTask {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqPromiseResolveThenableJobTask {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqPromiseResolveThenableJobTask>();
        t
    }
}

impl unique_ptr_TqPropertyArray {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqPropertyArray {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqPropertyArray>();
        t
    }
}

impl unique_ptr_TqPropertyCell {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqPropertyCell {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqPropertyCell>();
        t
    }
}

impl unique_ptr_TqPropertyDescriptorObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqPropertyDescriptorObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqPropertyDescriptorObject>();
        t
    }
}

impl unique_ptr_TqProtectedFixedArray {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqProtectedFixedArray {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqProtectedFixedArray>();
        t
    }
}

impl unique_ptr_TqProtectedWeakFixedArray {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqProtectedWeakFixedArray {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqProtectedWeakFixedArray>();
        t
    }
}

impl unique_ptr_TqPrototypeInfo {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqPrototypeInfo {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqPrototypeInfo>();
        t
    }
}

impl unique_ptr_TqPrototypeSharedClosureInfo {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqPrototypeSharedClosureInfo {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqPrototypeSharedClosureInfo>();
        t
    }
}

impl unique_ptr_TqRegExpBoilerplateDescription {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqRegExpBoilerplateDescription {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqRegExpBoilerplateDescription>();
        t
    }
}

impl unique_ptr_TqRegExpData {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqRegExpData {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqRegExpData>();
        t
    }
}

impl unique_ptr_TqRegExpDataWrapper {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqRegExpDataWrapper {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqRegExpDataWrapper>();
        t
    }
}

impl unique_ptr_TqRegExpMatchInfo {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqRegExpMatchInfo {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqRegExpMatchInfo>();
        t
    }
}

impl unique_ptr_TqScopeInfo {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqScopeInfo {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqScopeInfo>();
        t
    }
}

impl unique_ptr_TqScript {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqScript {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqScript>();
        t
    }
}

impl unique_ptr_TqScriptContextTable {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqScriptContextTable {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqScriptContextTable>();
        t
    }
}

impl unique_ptr_TqScriptOrModule {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqScriptOrModule {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqScriptOrModule>();
        t
    }
}

impl unique_ptr_TqSeqOneByteString {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqSeqOneByteString {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqSeqOneByteString>();
        t
    }
}

impl unique_ptr_TqSeqTwoByteString {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqSeqTwoByteString {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqSeqTwoByteString>();
        t
    }
}

impl unique_ptr_TqSharedFunctionInfo {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqSharedFunctionInfo {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqSharedFunctionInfo>();
        t
    }
}

impl unique_ptr_TqSharedFunctionInfoWrapper {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqSharedFunctionInfoWrapper {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqSharedFunctionInfoWrapper>();
        t
    }
}

impl unique_ptr_TqSlicedString {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqSlicedString {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqSlicedString>();
        t
    }
}

impl unique_ptr_TqSloppyArgumentsElements {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqSloppyArgumentsElements {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqSloppyArgumentsElements>();
        t
    }
}

impl unique_ptr_TqSmallOrderedHashMap {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqSmallOrderedHashMap {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqSmallOrderedHashMap>();
        t
    }
}

impl unique_ptr_TqSmallOrderedHashSet {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqSmallOrderedHashSet {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqSmallOrderedHashSet>();
        t
    }
}

impl unique_ptr_TqSmallOrderedHashTable {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqSmallOrderedHashTable {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqSmallOrderedHashTable>();
        t
    }
}

impl unique_ptr_TqSmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqSmallOrderedNameDictionary {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqSmallOrderedNameDictionary>();
        t
    }
}

impl unique_ptr_TqSortState {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqSortState {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqSortState>();
        t
    }
}

impl unique_ptr_TqSourceTextModule {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqSourceTextModule {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqSourceTextModule>();
        t
    }
}

impl unique_ptr_TqSourceTextModuleInfoEntry {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqSourceTextModuleInfoEntry {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqSourceTextModuleInfoEntry>();
        t
    }
}

impl unique_ptr_TqStackFrameInfo {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqStackFrameInfo {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqStackFrameInfo>();
        t
    }
}

impl unique_ptr_TqStackTraceInfo {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqStackTraceInfo {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqStackTraceInfo>();
        t
    }
}

impl unique_ptr_TqString {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqString {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqString>();
        t
    }
}

impl unique_ptr_TqStruct {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqStruct {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqStruct>();
        t
    }
}

impl unique_ptr_TqSwissNameDictionary {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqSwissNameDictionary {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqSwissNameDictionary>();
        t
    }
}

impl unique_ptr_TqSymbol {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqSymbol {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqSymbol>();
        t
    }
}

impl unique_ptr_TqSyntheticModule {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqSyntheticModule {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqSyntheticModule>();
        t
    }
}

impl unique_ptr_TqTemplateInfo {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqTemplateInfo {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqTemplateInfo>();
        t
    }
}

impl unique_ptr_TqTemplateInfoWithProperties {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqTemplateInfoWithProperties {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqTemplateInfoWithProperties>();
        t
    }
}

impl unique_ptr_TqTemplateObjectDescription {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqTemplateObjectDescription {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqTemplateObjectDescription>();
        t
    }
}

impl unique_ptr_TqThinString {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqThinString {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqThinString>();
        t
    }
}

impl unique_ptr_TqTrustedByteArray {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqTrustedByteArray {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqTrustedByteArray>();
        t
    }
}

impl unique_ptr_TqTrustedFixedArray {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqTrustedFixedArray {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqTrustedFixedArray>();
        t
    }
}

impl unique_ptr_TqTrustedFixedArrayBase {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqTrustedFixedArrayBase {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqTrustedFixedArrayBase>();
        t
    }
}

impl unique_ptr_TqTrustedForeign {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqTrustedForeign {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqTrustedForeign>();
        t
    }
}

impl unique_ptr_TqTrustedObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqTrustedObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqTrustedObject>();
        t
    }
}

impl unique_ptr_TqTrustedWeakFixedArray {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqTrustedWeakFixedArray {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqTrustedWeakFixedArray>();
        t
    }
}

impl unique_ptr_TqTurbofanBitsetType {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqTurbofanBitsetType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqTurbofanBitsetType>();
        t
    }
}

impl unique_ptr_TqTurbofanHeapConstantType {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqTurbofanHeapConstantType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqTurbofanHeapConstantType>();
        t
    }
}

impl unique_ptr_cfa2 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqTurbofanOtherNumberConstantType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqTurbofanOtherNumberConstantType>();
        t
    }
}

impl unique_ptr_TqTurbofanRangeType {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqTurbofanRangeType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqTurbofanRangeType>();
        t
    }
}

impl unique_ptr_TqTurbofanType {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqTurbofanType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqTurbofanType>();
        t
    }
}

impl unique_ptr_TqTurbofanUnionType {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqTurbofanUnionType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqTurbofanUnionType>();
        t
    }
}

impl unique_ptr_TqTurboshaftFloat64RangeType {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqTurboshaftFloat64RangeType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqTurboshaftFloat64RangeType>();
        t
    }
}

impl unique_ptr_TqTurboshaftFloat64SetType {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqTurboshaftFloat64SetType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqTurboshaftFloat64SetType>();
        t
    }
}

impl unique_ptr_TqTurboshaftFloat64Type {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqTurboshaftFloat64Type {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqTurboshaftFloat64Type>();
        t
    }
}

impl unique_ptr_TqTurboshaftType {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqTurboshaftType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqTurboshaftType>();
        t
    }
}

impl unique_ptr_TqTurboshaftWord32RangeType {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqTurboshaftWord32RangeType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqTurboshaftWord32RangeType>();
        t
    }
}

impl unique_ptr_TqTurboshaftWord32SetType {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqTurboshaftWord32SetType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqTurboshaftWord32SetType>();
        t
    }
}

impl unique_ptr_TqTurboshaftWord32Type {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqTurboshaftWord32Type {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqTurboshaftWord32Type>();
        t
    }
}

impl unique_ptr_TqTurboshaftWord64RangeType {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqTurboshaftWord64RangeType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqTurboshaftWord64RangeType>();
        t
    }
}

impl unique_ptr_TqTurboshaftWord64SetType {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqTurboshaftWord64SetType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqTurboshaftWord64SetType>();
        t
    }
}

impl unique_ptr_TqTurboshaftWord64Type {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqTurboshaftWord64Type {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqTurboshaftWord64Type>();
        t
    }
}

impl unique_ptr_TqUncompiledData {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqUncompiledData {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqUncompiledData>();
        t
    }
}

impl unique_ptr_TqUncompiledDataWithPreparseData {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqUncompiledDataWithPreparseData {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqUncompiledDataWithPreparseData>();
        t
    }
}

impl unique_ptr_b927 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqUncompiledDataWithPreparseDataAndJob {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqUncompiledDataWithPreparseDataAndJob>();
        t
    }
}

impl unique_ptr_5d6f {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqUncompiledDataWithoutPreparseData {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqUncompiledDataWithoutPreparseData>();
        t
    }
}

impl unique_ptr_0e67 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqUncompiledDataWithoutPreparseDataWithJob {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqUncompiledDataWithoutPreparseDataWithJob>();
        t
    }
}

impl unique_ptr_TqUninitializedHeapNumber {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqUninitializedHeapNumber {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqUninitializedHeapNumber>();
        t
    }
}

impl unique_ptr_TqWasmArray {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmArray {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmArray>();
        t
    }
}

impl unique_ptr_TqWasmCapiFunctionData {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmCapiFunctionData {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmCapiFunctionData>();
        t
    }
}

impl unique_ptr_TqWasmContinuationObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmContinuationObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmContinuationObject>();
        t
    }
}

impl unique_ptr_TqWasmCustomMap {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmCustomMap {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmCustomMap>();
        t
    }
}

impl unique_ptr_TqWasmCustomMapWrapper {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmCustomMapWrapper {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmCustomMapWrapper>();
        t
    }
}

impl unique_ptr_TqWasmExceptionTag {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmExceptionTag {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmExceptionTag>();
        t
    }
}

impl unique_ptr_TqWasmExportedFunctionData {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmExportedFunctionData {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmExportedFunctionData>();
        t
    }
}

impl unique_ptr_TqWasmFastApiCallData {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmFastApiCallData {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmFastApiCallData>();
        t
    }
}

impl unique_ptr_TqWasmFuncRef {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmFuncRef {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmFuncRef>();
        t
    }
}

impl unique_ptr_TqWasmFunctionData {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmFunctionData {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmFunctionData>();
        t
    }
}

impl unique_ptr_TqWasmGlobalObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmGlobalObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmGlobalObject>();
        t
    }
}

impl unique_ptr_TqWasmImportData {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmImportData {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmImportData>();
        t
    }
}

impl unique_ptr_TqWasmInstanceObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmInstanceObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmInstanceObject>();
        t
    }
}

impl unique_ptr_TqWasmInternalFunction {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmInternalFunction {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmInternalFunction>();
        t
    }
}

impl unique_ptr_TqWasmMemoryObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmMemoryObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmMemoryObject>();
        t
    }
}

impl unique_ptr_TqWasmModuleObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmModuleObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmModuleObject>();
        t
    }
}

impl unique_ptr_TqWasmObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmObject>();
        t
    }
}

impl unique_ptr_TqWasmResumeData {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmResumeData {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmResumeData>();
        t
    }
}

impl unique_ptr_TqWasmStackObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmStackObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmStackObject>();
        t
    }
}

impl unique_ptr_TqWasmStringViewIter {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmStringViewIter {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmStringViewIter>();
        t
    }
}

impl unique_ptr_TqWasmStruct {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmStruct {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmStruct>();
        t
    }
}

impl unique_ptr_TqWasmSuspenderObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmSuspenderObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmSuspenderObject>();
        t
    }
}

impl unique_ptr_TqWasmSuspendingObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmSuspendingObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmSuspendingObject>();
        t
    }
}

impl unique_ptr_TqWasmTableObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmTableObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmTableObject>();
        t
    }
}

impl unique_ptr_TqWasmTagObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmTagObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmTagObject>();
        t
    }
}

impl unique_ptr_TqWasmTypeInfo {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWasmTypeInfo {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWasmTypeInfo>();
        t
    }
}

impl unique_ptr_TqWeakArrayList {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWeakArrayList {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWeakArrayList>();
        t
    }
}

impl unique_ptr_TqWeakCell {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWeakCell {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWeakCell>();
        t
    }
}

impl unique_ptr_TqWeakFixedArray {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWeakFixedArray {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWeakFixedArray>();
        t
    }
}

impl unique_ptr_TqWeakHomomorphicFixedArray {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TqWeakHomomorphicFixedArray {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TqWeakHomomorphicFixedArray>();
        t
    }
}

impl unique_ptr_ObjectPropertiesResult {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ObjectPropertiesResult) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ObjectPropertiesResult)).call(tmp);
        }
    }
}

impl unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ObjectProperty) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ObjectProperty)).call(tmp);
        }
    }
}

impl unique_ptr_StackFrameResult {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut StackFrameResult) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_StackFrameResult)).call(tmp);
        }
    }
}

impl unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut StructProperty) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_StructProperty)).call(tmp);
        }
    }
}

impl unique_ptr_TqAccessCheckInfo {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqAccessCheckInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqAccessCheckInfo)).call(tmp);
        }
    }
}

impl unique_ptr_TqAccessorInfo {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqAccessorInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqAccessorInfo)).call(tmp);
        }
    }
}

impl unique_ptr_TqAliasedArgumentsEntry {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqAliasedArgumentsEntry) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqAliasedArgumentsEntry)).call(tmp);
        }
    }
}

impl unique_ptr_TqArrayBoilerplateDescription {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqArrayBoilerplateDescription) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqArrayBoilerplateDescription)).call(tmp);
        }
    }
}

impl unique_ptr_TqArrayList {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqArrayList) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqArrayList)).call(tmp);
        }
    }
}

impl unique_ptr_TqAsyncGeneratorRequest {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqAsyncGeneratorRequest) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqAsyncGeneratorRequest)).call(tmp);
        }
    }
}

impl unique_ptr_TqAsyncResumeTask {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqAsyncResumeTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqAsyncResumeTask)).call(tmp);
        }
    }
}

impl unique_ptr_TqAtomRegExpData {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqAtomRegExpData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqAtomRegExpData)).call(tmp);
        }
    }
}

impl unique_ptr_TqBreakPoint {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqBreakPoint) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqBreakPoint)).call(tmp);
        }
    }
}

impl unique_ptr_TqBreakPointInfo {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqBreakPointInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqBreakPointInfo)).call(tmp);
        }
    }
}

impl unique_ptr_TqByteArray {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqByteArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqByteArray)).call(tmp);
        }
    }
}

impl unique_ptr_TqBytecodeArray {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqBytecodeArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqBytecodeArray)).call(tmp);
        }
    }
}

impl unique_ptr_TqBytecodeWrapper {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqBytecodeWrapper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqBytecodeWrapper)).call(tmp);
        }
    }
}

impl unique_ptr_TqCallSiteInfo {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqCallSiteInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqCallSiteInfo)).call(tmp);
        }
    }
}

impl unique_ptr_TqCallableTask {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqCallableTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqCallableTask)).call(tmp);
        }
    }
}

impl unique_ptr_TqCallbackTask {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqCallbackTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqCallbackTask)).call(tmp);
        }
    }
}

impl unique_ptr_TqCell {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqCell) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqCell)).call(tmp);
        }
    }
}

impl unique_ptr_TqClassBoilerplate {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqClassBoilerplate) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqClassBoilerplate)).call(tmp);
        }
    }
}

impl unique_ptr_TqClosureFeedbackCellArray {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqClosureFeedbackCellArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqClosureFeedbackCellArray)).call(tmp);
        }
    }
}

impl unique_ptr_TqConsString {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqConsString) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqConsString)).call(tmp);
        }
    }
}

impl unique_ptr_TqContext {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqContext) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqContext)).call(tmp);
        }
    }
}

impl unique_ptr_TqContextCell {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqContextCell) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqContextCell)).call(tmp);
        }
    }
}

impl unique_ptr_TqCoverageInfo {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqCoverageInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqCoverageInfo)).call(tmp);
        }
    }
}

impl unique_ptr_TqCppGCManagedBase {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqCppGCManagedBase) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqCppGCManagedBase)).call(tmp);
        }
    }
}

impl unique_ptr_TqCppHeapExternalObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqCppHeapExternalObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqCppHeapExternalObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqDataHandler {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqDataHandler) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqDataHandler)).call(tmp);
        }
    }
}

impl unique_ptr_TqDebugInfo {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqDebugInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqDebugInfo)).call(tmp);
        }
    }
}

impl unique_ptr_TqDebugScriptScopeInfo {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqDebugScriptScopeInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqDebugScriptScopeInfo)).call(tmp);
        }
    }
}

impl unique_ptr_TqDescriptorArray {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqDescriptorArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqDescriptorArray)).call(tmp);
        }
    }
}

impl unique_ptr_TqDictionaryTemplateInfo {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqDictionaryTemplateInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqDictionaryTemplateInfo)).call(tmp);
        }
    }
}

impl unique_ptr_TqEmbedderDataArray {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqEmbedderDataArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqEmbedderDataArray)).call(tmp);
        }
    }
}

impl unique_ptr_TqEnumCache {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqEnumCache) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqEnumCache)).call(tmp);
        }
    }
}

impl unique_ptr_TqErrorStackData {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqErrorStackData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqErrorStackData)).call(tmp);
        }
    }
}

impl unique_ptr_TqExposedTrustedObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqExposedTrustedObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqExposedTrustedObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqExternalOneByteString {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqExternalOneByteString) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqExternalOneByteString)).call(tmp);
        }
    }
}

impl unique_ptr_TqExternalTwoByteString {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqExternalTwoByteString) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqExternalTwoByteString)).call(tmp);
        }
    }
}

impl unique_ptr_TqFeedbackCell {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqFeedbackCell) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqFeedbackCell)).call(tmp);
        }
    }
}

impl unique_ptr_TqFeedbackMetadata {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqFeedbackMetadata) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqFeedbackMetadata)).call(tmp);
        }
    }
}

impl unique_ptr_TqFeedbackVector {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqFeedbackVector) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqFeedbackVector)).call(tmp);
        }
    }
}

impl unique_ptr_TqFixedArray {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqFixedArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqFixedArray)).call(tmp);
        }
    }
}

impl unique_ptr_TqFixedArrayBase {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqFixedArrayBase) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqFixedArrayBase)).call(tmp);
        }
    }
}

impl unique_ptr_TqFixedDoubleArray {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqFixedDoubleArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqFixedDoubleArray)).call(tmp);
        }
    }
}

impl unique_ptr_TqForInEnumeratorHolder {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqForInEnumeratorHolder) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqForInEnumeratorHolder)).call(tmp);
        }
    }
}

impl unique_ptr_TqForeign {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqForeign) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqForeign)).call(tmp);
        }
    }
}

impl unique_ptr_TqFunctionTemplateInfo {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqFunctionTemplateInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqFunctionTemplateInfo)).call(tmp);
        }
    }
}

impl unique_ptr_TqFunctionTemplateRareData {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqFunctionTemplateRareData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqFunctionTemplateRareData)).call(tmp);
        }
    }
}

impl unique_ptr_TqHeapNumber {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqHeapNumber) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqHeapNumber)).call(tmp);
        }
    }
}

impl unique_ptr_TqHeapObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqHeapObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqHeapObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqInterceptorInfo {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqInterceptorInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqInterceptorInfo)).call(tmp);
        }
    }
}

impl unique_ptr_TqInterpreterData {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqInterpreterData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqInterpreterData)).call(tmp);
        }
    }
}

impl unique_ptr_TqIrRegExpData {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqIrRegExpData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqIrRegExpData)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSAPIObjectWithEmbedderSlots {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSAPIObjectWithEmbedderSlots) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSAPIObjectWithEmbedderSlots)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSArgumentsObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSArgumentsObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSArgumentsObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSArray {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSArray)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSArrayBuffer {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSArrayBuffer) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSArrayBuffer)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSArrayBufferView {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSArrayBufferView) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSArrayBufferView)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSArrayIterator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSArrayIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSArrayIterator)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSAsyncDisposableStack {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSAsyncDisposableStack) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSAsyncDisposableStack)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSAsyncFromSyncIterator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSAsyncFromSyncIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSAsyncFromSyncIterator)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSAsyncFunctionObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSAsyncFunctionObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSAsyncFunctionObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSAsyncGeneratorObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSAsyncGeneratorObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSAsyncGeneratorObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSBoundFunction {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSBoundFunction) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSBoundFunction)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSCollator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSCollator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSCollator)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSCollection {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSCollection) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSCollection)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSCollectionIterator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSCollectionIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSCollectionIterator)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSCustomElementsObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSCustomElementsObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSCustomElementsObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSDataView {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSDataView) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSDataView)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSDataViewOrRabGsabDataView {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSDataViewOrRabGsabDataView) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSDataViewOrRabGsabDataView)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSDate {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSDate) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSDate)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSDateTimeFormat {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSDateTimeFormat) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSDateTimeFormat)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSDeferredModuleNamespace {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSDeferredModuleNamespace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSDeferredModuleNamespace)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSDetachedTypedArray {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSDetachedTypedArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSDetachedTypedArray)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSDisplayNames {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSDisplayNames) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSDisplayNames)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSDisposableStackBase {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSDisposableStackBase) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSDisposableStackBase)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSDurationFormat {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSDurationFormat) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSDurationFormat)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSExternalObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSExternalObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSExternalObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSFinalizationRegistry {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSFinalizationRegistry) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSFinalizationRegistry)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSFunction {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSFunction) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSFunction)).call(tmp);
        }
    }
}

impl unique_ptr_30c3 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSFunctionOrBoundFunctionOrWrappedFunction) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_0957)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSFunctionWithPrototype {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSFunctionWithPrototype) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSFunctionWithPrototype)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSFunctionWithoutPrototype {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSFunctionWithoutPrototype) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSFunctionWithoutPrototype)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSGeneratorObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSGeneratorObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSGeneratorObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSGlobalObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSGlobalObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSGlobalObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSGlobalProxy {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSGlobalProxy) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSGlobalProxy)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSIteratorConcatHelper {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSIteratorConcatHelper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSIteratorConcatHelper)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSIteratorDropHelper {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSIteratorDropHelper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSIteratorDropHelper)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSIteratorFilterHelper {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSIteratorFilterHelper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSIteratorFilterHelper)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSIteratorFlatMapHelper {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSIteratorFlatMapHelper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSIteratorFlatMapHelper)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSIteratorHelper {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSIteratorHelper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSIteratorHelper)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSIteratorHelperSimple {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSIteratorHelperSimple) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSIteratorHelperSimple)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSIteratorMapHelper {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSIteratorMapHelper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSIteratorMapHelper)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSIteratorTakeHelper {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSIteratorTakeHelper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSIteratorTakeHelper)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSIteratorZipHelper {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSIteratorZipHelper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSIteratorZipHelper)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSIteratorZipKeyedHelper {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSIteratorZipKeyedHelper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSIteratorZipKeyedHelper)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSListFormat {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSListFormat) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSListFormat)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSLocale {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSLocale) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSLocale)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSMap {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSMap) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSMap)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSMapIterator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSMapIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSMapIterator)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSMessageObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSMessageObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSMessageObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSModuleNamespace {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSModuleNamespace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSModuleNamespace)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSNumberFormat {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSNumberFormat) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSNumberFormat)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSObjectWithEmbedderSlots {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSObjectWithEmbedderSlots) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSObjectWithEmbedderSlots)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSPluralRules {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSPluralRules) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSPluralRules)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSPrimitiveWrapper {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSPrimitiveWrapper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSPrimitiveWrapper)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSPromise {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSPromise) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSPromise)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSProxy {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSProxy) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSProxy)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSRabGsabDataView {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSRabGsabDataView) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSRabGsabDataView)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSRawJson {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSRawJson) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSRawJson)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSReceiver {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSReceiver) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSReceiver)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSRegExp {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSRegExp) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSRegExp)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSRegExpStringIterator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSRegExpStringIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSRegExpStringIterator)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSRelativeTimeFormat {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSRelativeTimeFormat) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSRelativeTimeFormat)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSSegmentIterator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSSegmentIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSSegmentIterator)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSSegmenter {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSSegmenter) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSSegmenter)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSSegments {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSSegments) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSSegments)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSSet {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSSet) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSSet)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSSetIterator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSSetIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSSetIterator)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSShadowRealm {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSShadowRealm) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSShadowRealm)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSSpecialObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSSpecialObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSSpecialObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSStringIterator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSStringIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSStringIterator)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSSyncDisposableStack {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSSyncDisposableStack) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSSyncDisposableStack)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSTemporalDuration {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSTemporalDuration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSTemporalDuration)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSTemporalInstant {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSTemporalInstant) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSTemporalInstant)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSTemporalPlainDate {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSTemporalPlainDate) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSTemporalPlainDate)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSTemporalPlainDateTime {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSTemporalPlainDateTime) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSTemporalPlainDateTime)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSTemporalPlainMonthDay {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSTemporalPlainMonthDay) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSTemporalPlainMonthDay)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSTemporalPlainTime {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSTemporalPlainTime) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSTemporalPlainTime)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSTemporalPlainYearMonth {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSTemporalPlainYearMonth) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSTemporalPlainYearMonth)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSTemporalZonedDateTime {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSTemporalZonedDateTime) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSTemporalZonedDateTime)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSTypedArray {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSTypedArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSTypedArray)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSV8BreakIterator {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSV8BreakIterator) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSV8BreakIterator)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSValidIteratorWrapper {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSValidIteratorWrapper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSValidIteratorWrapper)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSWeakCollection {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSWeakCollection) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSWeakCollection)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSWeakMap {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSWeakMap) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSWeakMap)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSWeakRef {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSWeakRef) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSWeakRef)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSWeakSet {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSWeakSet) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSWeakSet)).call(tmp);
        }
    }
}

impl unique_ptr_TqJSWrappedFunction {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqJSWrappedFunction) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqJSWrappedFunction)).call(tmp);
        }
    }
}

impl unique_ptr_TqMap {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqMap) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqMap)).call(tmp);
        }
    }
}

impl unique_ptr_TqMegaDomHandler {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqMegaDomHandler) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqMegaDomHandler)).call(tmp);
        }
    }
}

impl unique_ptr_TqMicrotask {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqMicrotask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqMicrotask)).call(tmp);
        }
    }
}

impl unique_ptr_TqModule {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqModule) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqModule)).call(tmp);
        }
    }
}

impl unique_ptr_TqModuleRequest {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqModuleRequest) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqModuleRequest)).call(tmp);
        }
    }
}

impl unique_ptr_TqName {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqName) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqName)).call(tmp);
        }
    }
}

impl unique_ptr_TqObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqObjectBoilerplateDescription {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqObjectBoilerplateDescription) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqObjectBoilerplateDescription)).call(tmp);
        }
    }
}

impl unique_ptr_TqObjectTemplateInfo {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqObjectTemplateInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqObjectTemplateInfo)).call(tmp);
        }
    }
}

impl unique_ptr_TqOddball {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqOddball) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqOddball)).call(tmp);
        }
    }
}

impl unique_ptr_TqOnHeapBasicBlockProfilerData {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqOnHeapBasicBlockProfilerData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqOnHeapBasicBlockProfilerData)).call(tmp);
        }
    }
}

impl unique_ptr_TqPreparseData {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqPreparseData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqPreparseData)).call(tmp);
        }
    }
}

impl unique_ptr_TqPrimitiveHeapObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqPrimitiveHeapObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqPrimitiveHeapObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqPromiseCapability {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqPromiseCapability) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqPromiseCapability)).call(tmp);
        }
    }
}

impl unique_ptr_TqPromiseFulfillReactionJobTask {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqPromiseFulfillReactionJobTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqPromiseFulfillReactionJobTask)).call(tmp);
        }
    }
}

impl unique_ptr_TqPromiseReaction {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqPromiseReaction) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqPromiseReaction)).call(tmp);
        }
    }
}

impl unique_ptr_TqPromiseReactionJobTask {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqPromiseReactionJobTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqPromiseReactionJobTask)).call(tmp);
        }
    }
}

impl unique_ptr_TqPromiseRejectReactionJobTask {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqPromiseRejectReactionJobTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqPromiseRejectReactionJobTask)).call(tmp);
        }
    }
}

impl unique_ptr_TqPromiseResolveThenableJobTask {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqPromiseResolveThenableJobTask) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqPromiseResolveThenableJobTask)).call(tmp);
        }
    }
}

impl unique_ptr_TqPropertyArray {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqPropertyArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqPropertyArray)).call(tmp);
        }
    }
}

impl unique_ptr_TqPropertyCell {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqPropertyCell) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqPropertyCell)).call(tmp);
        }
    }
}

impl unique_ptr_TqPropertyDescriptorObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqPropertyDescriptorObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqPropertyDescriptorObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqProtectedFixedArray {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqProtectedFixedArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqProtectedFixedArray)).call(tmp);
        }
    }
}

impl unique_ptr_TqProtectedWeakFixedArray {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqProtectedWeakFixedArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqProtectedWeakFixedArray)).call(tmp);
        }
    }
}

impl unique_ptr_TqPrototypeInfo {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqPrototypeInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqPrototypeInfo)).call(tmp);
        }
    }
}

impl unique_ptr_TqPrototypeSharedClosureInfo {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqPrototypeSharedClosureInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqPrototypeSharedClosureInfo)).call(tmp);
        }
    }
}

impl unique_ptr_TqRegExpBoilerplateDescription {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqRegExpBoilerplateDescription) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqRegExpBoilerplateDescription)).call(tmp);
        }
    }
}

impl unique_ptr_TqRegExpData {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqRegExpData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqRegExpData)).call(tmp);
        }
    }
}

impl unique_ptr_TqRegExpDataWrapper {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqRegExpDataWrapper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqRegExpDataWrapper)).call(tmp);
        }
    }
}

impl unique_ptr_TqRegExpMatchInfo {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqRegExpMatchInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqRegExpMatchInfo)).call(tmp);
        }
    }
}

impl unique_ptr_TqScopeInfo {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqScopeInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqScopeInfo)).call(tmp);
        }
    }
}

impl unique_ptr_TqScript {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqScript) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqScript)).call(tmp);
        }
    }
}

impl unique_ptr_TqScriptContextTable {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqScriptContextTable) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqScriptContextTable)).call(tmp);
        }
    }
}

impl unique_ptr_TqScriptOrModule {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqScriptOrModule) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqScriptOrModule)).call(tmp);
        }
    }
}

impl unique_ptr_TqSeqOneByteString {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqSeqOneByteString) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqSeqOneByteString)).call(tmp);
        }
    }
}

impl unique_ptr_TqSeqTwoByteString {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqSeqTwoByteString) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqSeqTwoByteString)).call(tmp);
        }
    }
}

impl unique_ptr_TqSharedFunctionInfo {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqSharedFunctionInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqSharedFunctionInfo)).call(tmp);
        }
    }
}

impl unique_ptr_TqSharedFunctionInfoWrapper {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqSharedFunctionInfoWrapper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqSharedFunctionInfoWrapper)).call(tmp);
        }
    }
}

impl unique_ptr_TqSlicedString {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqSlicedString) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqSlicedString)).call(tmp);
        }
    }
}

impl unique_ptr_TqSloppyArgumentsElements {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqSloppyArgumentsElements) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqSloppyArgumentsElements)).call(tmp);
        }
    }
}

impl unique_ptr_TqSmallOrderedHashMap {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqSmallOrderedHashMap) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqSmallOrderedHashMap)).call(tmp);
        }
    }
}

impl unique_ptr_TqSmallOrderedHashSet {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqSmallOrderedHashSet) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqSmallOrderedHashSet)).call(tmp);
        }
    }
}

impl unique_ptr_TqSmallOrderedHashTable {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqSmallOrderedHashTable) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqSmallOrderedHashTable)).call(tmp);
        }
    }
}

impl unique_ptr_TqSmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqSmallOrderedNameDictionary) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqSmallOrderedNameDictionary)).call(tmp);
        }
    }
}

impl unique_ptr_TqSortState {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqSortState) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqSortState)).call(tmp);
        }
    }
}

impl unique_ptr_TqSourceTextModule {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqSourceTextModule) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqSourceTextModule)).call(tmp);
        }
    }
}

impl unique_ptr_TqSourceTextModuleInfoEntry {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqSourceTextModuleInfoEntry) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqSourceTextModuleInfoEntry)).call(tmp);
        }
    }
}

impl unique_ptr_TqStackFrameInfo {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqStackFrameInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqStackFrameInfo)).call(tmp);
        }
    }
}

impl unique_ptr_TqStackTraceInfo {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqStackTraceInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqStackTraceInfo)).call(tmp);
        }
    }
}

impl unique_ptr_TqString {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqString) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqString)).call(tmp);
        }
    }
}

impl unique_ptr_TqStruct {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqStruct) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqStruct)).call(tmp);
        }
    }
}

impl unique_ptr_TqSwissNameDictionary {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqSwissNameDictionary) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqSwissNameDictionary)).call(tmp);
        }
    }
}

impl unique_ptr_TqSymbol {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqSymbol) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqSymbol)).call(tmp);
        }
    }
}

impl unique_ptr_TqSyntheticModule {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqSyntheticModule) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqSyntheticModule)).call(tmp);
        }
    }
}

impl unique_ptr_TqTemplateInfo {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqTemplateInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqTemplateInfo)).call(tmp);
        }
    }
}

impl unique_ptr_TqTemplateInfoWithProperties {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqTemplateInfoWithProperties) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqTemplateInfoWithProperties)).call(tmp);
        }
    }
}

impl unique_ptr_TqTemplateObjectDescription {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqTemplateObjectDescription) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqTemplateObjectDescription)).call(tmp);
        }
    }
}

impl unique_ptr_TqThinString {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqThinString) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqThinString)).call(tmp);
        }
    }
}

impl unique_ptr_TqTrustedByteArray {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqTrustedByteArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqTrustedByteArray)).call(tmp);
        }
    }
}

impl unique_ptr_TqTrustedFixedArray {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqTrustedFixedArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqTrustedFixedArray)).call(tmp);
        }
    }
}

impl unique_ptr_TqTrustedFixedArrayBase {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqTrustedFixedArrayBase) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqTrustedFixedArrayBase)).call(tmp);
        }
    }
}

impl unique_ptr_TqTrustedForeign {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqTrustedForeign) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqTrustedForeign)).call(tmp);
        }
    }
}

impl unique_ptr_TqTrustedObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqTrustedObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqTrustedObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqTrustedWeakFixedArray {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqTrustedWeakFixedArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqTrustedWeakFixedArray)).call(tmp);
        }
    }
}

impl unique_ptr_TqTurbofanBitsetType {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqTurbofanBitsetType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqTurbofanBitsetType)).call(tmp);
        }
    }
}

impl unique_ptr_TqTurbofanHeapConstantType {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqTurbofanHeapConstantType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqTurbofanHeapConstantType)).call(tmp);
        }
    }
}

impl unique_ptr_cfa2 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqTurbofanOtherNumberConstantType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_8152)).call(tmp);
        }
    }
}

impl unique_ptr_TqTurbofanRangeType {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqTurbofanRangeType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqTurbofanRangeType)).call(tmp);
        }
    }
}

impl unique_ptr_TqTurbofanType {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqTurbofanType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqTurbofanType)).call(tmp);
        }
    }
}

impl unique_ptr_TqTurbofanUnionType {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqTurbofanUnionType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqTurbofanUnionType)).call(tmp);
        }
    }
}

impl unique_ptr_TqTurboshaftFloat64RangeType {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqTurboshaftFloat64RangeType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqTurboshaftFloat64RangeType)).call(tmp);
        }
    }
}

impl unique_ptr_TqTurboshaftFloat64SetType {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqTurboshaftFloat64SetType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqTurboshaftFloat64SetType)).call(tmp);
        }
    }
}

impl unique_ptr_TqTurboshaftFloat64Type {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqTurboshaftFloat64Type) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqTurboshaftFloat64Type)).call(tmp);
        }
    }
}

impl unique_ptr_TqTurboshaftType {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqTurboshaftType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqTurboshaftType)).call(tmp);
        }
    }
}

impl unique_ptr_TqTurboshaftWord32RangeType {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqTurboshaftWord32RangeType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqTurboshaftWord32RangeType)).call(tmp);
        }
    }
}

impl unique_ptr_TqTurboshaftWord32SetType {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqTurboshaftWord32SetType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqTurboshaftWord32SetType)).call(tmp);
        }
    }
}

impl unique_ptr_TqTurboshaftWord32Type {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqTurboshaftWord32Type) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqTurboshaftWord32Type)).call(tmp);
        }
    }
}

impl unique_ptr_TqTurboshaftWord64RangeType {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqTurboshaftWord64RangeType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqTurboshaftWord64RangeType)).call(tmp);
        }
    }
}

impl unique_ptr_TqTurboshaftWord64SetType {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqTurboshaftWord64SetType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqTurboshaftWord64SetType)).call(tmp);
        }
    }
}

impl unique_ptr_TqTurboshaftWord64Type {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqTurboshaftWord64Type) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqTurboshaftWord64Type)).call(tmp);
        }
    }
}

impl unique_ptr_TqUncompiledData {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqUncompiledData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqUncompiledData)).call(tmp);
        }
    }
}

impl unique_ptr_TqUncompiledDataWithPreparseData {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqUncompiledDataWithPreparseData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqUncompiledDataWithPreparseData)).call(tmp);
        }
    }
}

impl unique_ptr_b927 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqUncompiledDataWithPreparseDataAndJob) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_c134)).call(tmp);
        }
    }
}

impl unique_ptr_5d6f {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqUncompiledDataWithoutPreparseData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_57af)).call(tmp);
        }
    }
}

impl unique_ptr_0e67 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqUncompiledDataWithoutPreparseDataWithJob) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_3914)).call(tmp);
        }
    }
}

impl unique_ptr_TqUninitializedHeapNumber {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqUninitializedHeapNumber) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqUninitializedHeapNumber)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmArray {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmArray)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmCapiFunctionData {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmCapiFunctionData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmCapiFunctionData)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmContinuationObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmContinuationObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmContinuationObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmCustomMap {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmCustomMap) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmCustomMap)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmCustomMapWrapper {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmCustomMapWrapper) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmCustomMapWrapper)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmExceptionTag {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmExceptionTag) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmExceptionTag)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmExportedFunctionData {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmExportedFunctionData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmExportedFunctionData)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmFastApiCallData {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmFastApiCallData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmFastApiCallData)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmFuncRef {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmFuncRef) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmFuncRef)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmFunctionData {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmFunctionData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmFunctionData)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmGlobalObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmGlobalObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmGlobalObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmImportData {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmImportData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmImportData)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmInstanceObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmInstanceObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmInstanceObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmInternalFunction {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmInternalFunction) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmInternalFunction)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmMemoryObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmMemoryObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmMemoryObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmModuleObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmModuleObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmModuleObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmResumeData {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmResumeData) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmResumeData)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmStackObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmStackObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmStackObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmStringViewIter {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmStringViewIter) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmStringViewIter)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmStruct {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmStruct) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmStruct)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmSuspenderObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmSuspenderObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmSuspenderObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmSuspendingObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmSuspendingObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmSuspendingObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmTableObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmTableObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmTableObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmTagObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmTagObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmTagObject)).call(tmp);
        }
    }
}

impl unique_ptr_TqWasmTypeInfo {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWasmTypeInfo) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWasmTypeInfo)).call(tmp);
        }
    }
}

impl unique_ptr_TqWeakArrayList {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWeakArrayList) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWeakArrayList)).call(tmp);
        }
    }
}

impl unique_ptr_TqWeakCell {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWeakCell) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWeakCell)).call(tmp);
        }
    }
}

impl unique_ptr_TqWeakFixedArray {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWeakFixedArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWeakFixedArray)).call(tmp);
        }
    }
}

impl unique_ptr_TqWeakHomomorphicFixedArray {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TqWeakHomomorphicFixedArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TqWeakHomomorphicFixedArray)).call(tmp);
        }
    }
}

#[inline]
pub unsafe fn make_unique_53ed(
    __args: TypeCheckResult,
    __args_2: *mut string,
    __args_3: *mut *const i8,
    __args_4: *mut vector_unique_ptr_ObjectProperty,
    __args_5: *mut vector_string,
) -> unique_ptr_ObjectPropertiesResult {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_ObjectProperty);
    rt::temp!(t_5, vector_string);
    let p_1 = rt::operator_new(size_of::<ObjectPropertiesResult>()) as *mut ObjectPropertiesResult;
    ObjectPropertiesResult::ctor_vector_unique_ptr_ObjectProperty(
        p_1,
        __args,
        {
            string::__Cr_ctor_string_ref_366d5(t_2.p(), __args_2);
            t_2.live()
        },
        {
            string::ctor_0(t_3.p(), *__args_3, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        {
            *t_4.p() = vector_unique_ptr_ObjectProperty::new_vector_unique_ptr_ObjectProperty_ref(__args_4);
            t_4.live()
        },
        {
            *t_5.p() = vector_string::__Cr_new_vector_string_ref_d24a5(__args_5);
            t_5.live()
        },
    );
    unique_ptr_ObjectPropertiesResult::new_621f(p_1)
}

#[inline]
pub unsafe fn make_unique_a6cb(
    __args: TypeCheckResult,
    __args_2: *const [i8; 17],
    __args_3: *const [i8; 25],
) -> unique_ptr_ObjectPropertiesResult {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<ObjectPropertiesResult>()) as *mut ObjectPropertiesResult;
    ObjectPropertiesResult::ctor(
        p_1,
        __args,
        {
            string::ctor_0(t_2.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_2.live()
        },
        {
            string::ctor_0(t_3.p(), __args_3 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
    );
    unique_ptr_ObjectPropertiesResult::new_621f(p_1)
}

#[inline]
pub unsafe fn make_unique_d8d8(
    __args: TypeCheckResult,
    __args_2: *mut string,
    __args_3: *const [i8; 26],
) -> unique_ptr_ObjectPropertiesResult {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<ObjectPropertiesResult>()) as *mut ObjectPropertiesResult;
    ObjectPropertiesResult::ctor(
        p_1,
        __args,
        {
            string::__Cr_ctor_string_ref_366d5(t_2.p(), __args_2);
            t_2.live()
        },
        {
            string::ctor_0(t_3.p(), __args_3 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
    );
    unique_ptr_ObjectPropertiesResult::new_621f(p_1)
}

#[inline]
pub unsafe fn make_unique_7e32(
    __args: TypeCheckResult,
    __args_2: *mut string,
    __args_3: *const [i8; 18],
) -> unique_ptr_ObjectPropertiesResult {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<ObjectPropertiesResult>()) as *mut ObjectPropertiesResult;
    ObjectPropertiesResult::ctor(
        p_1,
        __args,
        {
            string::__Cr_ctor_string_ref_c350e(t_2.p(), __args_2);
            t_2.live()
        },
        {
            string::ctor_0(t_3.p(), __args_3 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
    );
    unique_ptr_ObjectPropertiesResult::new_621f(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_437b(
    __args: *const [i8; 10],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_9ded(
    __args: *const [i8; 10],
    __args_2: *const [i8; 52],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_109d(
    __args: *const [i8; 10],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_8825(
    __args: *const [i8; 10],
    __args_2: *const [i8; 56],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_704b(
    __args: *const [i8; 10],
    __args_2: *const [i8; 58],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_d33f(
    __args: *const [i8; 10],
    __args_2: *const [i8; 59],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_3c11(
    __args: *const [i8; 10],
    __args_2: *const [i8; 60],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_c3eb(
    __args: *const [i8; 10],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_eb93(
    __args: *const [i8; 10],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut isize,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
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
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_9d08(
    __args: *const [i8; 11],
    __args_2: *const [i8; 1],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_0577(
    __args: *const [i8; 11],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_e334(
    __args: *const [i8; 11],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut isize,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_4d61(
    __args: *const [i8; 11],
    __args_2: *const [i8; 50],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_e963(
    __args: *const [i8; 11],
    __args_2: *const [i8; 52],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_b828(
    __args: *const [i8; 11],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_dfc8(
    __args: *const [i8; 11],
    __args_2: *const [i8; 59],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_eb9f(
    __args: *const [i8; 11],
    __args_2: *const [i8; 62],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_d7a1(
    __args: *const [i8; 11],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_8d72(
    __args: *const [i8; 12],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *const i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_7a97(
    __args: *const [i8; 12],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_1ef4(
    __args: *const [i8; 12],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_d717(
    __args: *const [i8; 12],
    __args_2: *const [i8; 57],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_2520(
    __args: *const [i8; 12],
    __args_2: *const [i8; 61],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_e375(
    __args: *const [i8; 12],
    __args_2: *const [i8; 62],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_3302(
    __args: *const [i8; 12],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_88f0(
    __args: *const [i8; 13],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_ad75(
    __args: *const [i8; 13],
    __args_2: *const [i8; 50],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_a711(
    __args: *const [i8; 13],
    __args_2: *const [i8; 52],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_0241(
    __args: *const [i8; 13],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_6a86(
    __args: *const [i8; 13],
    __args_2: *const [i8; 56],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_c63e(
    __args: *const [i8; 13],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_f99e(
    __args: *const [i8; 14],
    __args_2: *const [i8; 1],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_07e7(
    __args: *const [i8; 14],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *const i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_e4bc(
    __args: *const [i8; 14],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_e7e9(
    __args: *const [i8; 14],
    __args_2: *const [i8; 50],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_a88a(
    __args: *const [i8; 14],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_9947(
    __args: *const [i8; 14],
    __args_2: *const [i8; 55],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_7303(
    __args: *const [i8; 14],
    __args_2: *const [i8; 59],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_c908(
    __args: *const [i8; 14],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_e101(
    __args: *const [i8; 15],
    __args_2: *const [i8; 1],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_1777(
    __args: *const [i8; 15],
    __args_2: *const [i8; 46],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_7475(
    __args: *const [i8; 15],
    __args_2: *const [i8; 47],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_a704(
    __args: *const [i8; 15],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_cb0c(
    __args: *const [i8; 15],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut isize,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_21db(
    __args: *const [i8; 15],
    __args_2: *const [i8; 51],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_5145(
    __args: *const [i8; 15],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_8720(
    __args: *const [i8; 15],
    __args_2: *const [i8; 56],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_cfe3(
    __args: *const [i8; 15],
    __args_2: *const [i8; 62],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_7b7d(
    __args: *const [i8; 15],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_9021(
    __args: *const [i8; 15],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_d020(
    __args: *const [i8; 16],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_b5ee(
    __args: *const [i8; 16],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_fc09(
    __args: *const [i8; 16],
    __args_2: *const [i8; 59],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_1df3(
    __args: *const [i8; 16],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_65ae(
    __args: *const [i8; 17],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_d0a0(
    __args: *const [i8; 17],
    __args_2: *const [i8; 50],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_8a69(
    __args: *const [i8; 17],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_381b(
    __args: *const [i8; 17],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_1834(
    __args: *const [i8; 17],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut isize,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_240e(
    __args: *const [i8; 18],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_02d2(
    __args: *const [i8; 18],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_8c21(
    __args: *const [i8; 18],
    __args_2: *const [i8; 57],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_f62d(
    __args: *const [i8; 18],
    __args_2: *const [i8; 58],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_97f9(
    __args: *const [i8; 18],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_02fa(
    __args: *const [i8; 19],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_5615(
    __args: *const [i8; 19],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut isize,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_4c10(
    __args: *const [i8; 19],
    __args_2: *const [i8; 50],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_9536(
    __args: *const [i8; 19],
    __args_2: *const [i8; 52],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_853c(
    __args: *const [i8; 19],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_3ce6(
    __args: *const [i8; 19],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_3f33(
    __args: *const [i8; 20],
    __args_2: *const [i8; 1],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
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
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_8cbe(
    __args: *const [i8; 20],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_21d9(
    __args: *const [i8; 20],
    __args_2: *const [i8; 50],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_9707(
    __args: *const [i8; 20],
    __args_2: *const [i8; 58],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_0304(
    __args: *const [i8; 20],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *const i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_35b3(
    __args: *const [i8; 20],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_7950(
    __args: *const [i8; 21],
    __args_2: *const [i8; 46],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_659a(
    __args: *const [i8; 21],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *const i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_cd02(
    __args: *const [i8; 21],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_a837(
    __args: *const [i8; 21],
    __args_2: *const [i8; 50],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_d5b7(
    __args: *const [i8; 21],
    __args_2: *const [i8; 52],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_db1d(
    __args: *const [i8; 21],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_8e71(
    __args: *const [i8; 21],
    __args_2: *const [i8; 55],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_1e99(
    __args: *const [i8; 21],
    __args_2: *const [i8; 56],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_2573(
    __args: *const [i8; 21],
    __args_2: *const [i8; 61],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_6f90(
    __args: *const [i8; 21],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_570e(
    __args: *const [i8; 22],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_c29c(
    __args: *const [i8; 22],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_9942(
    __args: *const [i8; 22],
    __args_2: *const [i8; 59],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_3ede(
    __args: *const [i8; 22],
    __args_2: *const [i8; 65],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_8d3e(
    __args: *const [i8; 22],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_af0f(
    __args: *const [i8; 23],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_3d77(
    __args: *const [i8; 23],
    __args_2: *const [i8; 50],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_f087(
    __args: *const [i8; 23],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_0aff(
    __args: *const [i8; 23],
    __args_2: *const [i8; 59],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_37e9(
    __args: *const [i8; 23],
    __args_2: *const [i8; 63],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_9bf7(
    __args: *const [i8; 23],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_81f5(
    __args: *const [i8; 24],
    __args_2: *const [i8; 47],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_cf4f(
    __args: *const [i8; 24],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_934d(
    __args: *const [i8; 24],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_bc73(
    __args: *const [i8; 24],
    __args_2: *const [i8; 71],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_3c0f(
    __args: *const [i8; 24],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_e547(
    __args: *const [i8; 25],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_4687(
    __args: *const [i8; 25],
    __args_2: *const [i8; 50],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_8754(
    __args: *const [i8; 25],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_7605(
    __args: *const [i8; 26],
    __args_2: *const [i8; 1],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_364e(
    __args: *const [i8; 26],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_2a20(
    __args: *const [i8; 26],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_bc16(
    __args: *const [i8; 26],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut isize,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_bfaf(
    __args: *const [i8; 27],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_f817(
    __args: *const [i8; 27],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_8fc7(
    __args: *const [i8; 27],
    __args_2: *const [i8; 56],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_8c33(
    __args: *const [i8; 27],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_1659(
    __args: *const [i8; 28],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_1cdd(
    __args: *const [i8; 28],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_bffd(
    __args: *const [i8; 28],
    __args_2: *const [i8; 67],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_4d75(
    __args: *const [i8; 29],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_21e4(
    __args: *const [i8; 29],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_a810(
    __args: *const [i8; 30],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_9323(
    __args: *const [i8; 30],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_ae4d(
    __args: *const [i8; 31],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_3043(
    __args: *const [i8; 31],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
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
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_6b38(
    __args: *const [i8; 33],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_c9bf(
    __args: *const [i8; 34],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_8b3d(
    __args: *const [i8; 35],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_1011(
    __args: *const [i8; 37],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_1aa0(
    __args: *const [i8; 38],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_c16e(
    __args: *const [i8; 38],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_2f64(
    __args: *const [i8; 3],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_4400(
    __args: *const [i8; 3],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_f7af(
    __args: *const [i8; 42],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_9878(
    __args: *const [i8; 46],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_675d(
    __args: *const [i8; 48],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_726b(
    __args: *const [i8; 4],
    __args_2: *const [i8; 46],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_d337(
    __args: *const [i8; 4],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_4747(
    __args: *const [i8; 4],
    __args_2: *const [i8; 50],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_08ca(
    __args: *const [i8; 4],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_6204(
    __args: *const [i8; 4],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_7e1b(
    __args: *const [i8; 56],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_6cf5(
    __args: *const [i8; 5],
    __args_2: *const [i8; 47],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_4cf7(
    __args: *const [i8; 5],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_e612(
    __args: *const [i8; 5],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_04e8(
    __args: *const [i8; 5],
    __args_2: *const [i8; 59],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_f409(
    __args: *const [i8; 5],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_72dd(
    __args: *const [i8; 6],
    __args_2: *const [i8; 1],
    __args_3: *mut usize,
    __args_4: *mut isize,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_799f(
    __args: *const [i8; 6],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_1348(
    __args: *const [i8; 6],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_bb3b(
    __args: *const [i8; 6],
    __args_2: *const [i8; 55],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_0f25(
    __args: *const [i8; 6],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_c0a3(
    __args: *const [i8; 6],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut isize,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_a92f(
    __args: *const [i8; 7],
    __args_2: *const [i8; 1],
    __args_3: *mut usize,
    __args_4: *mut isize,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_b625(
    __args: *const [i8; 7],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_ab51(
    __args: *const [i8; 7],
    __args_2: *const [i8; 52],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_9062(
    __args: *const [i8; 7],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_3370(
    __args: *const [i8; 7],
    __args_2: *const [i8; 56],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_eee8(
    __args: *const [i8; 7],
    __args_2: *const [i8; 57],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_9541(
    __args: *const [i8; 7],
    __args_2: *const [i8; 61],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_3243(
    __args: *const [i8; 7],
    __args_2: *const [i8; 62],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_b72a(
    __args: *const [i8; 7],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_f750(
    __args: *const [i8; 7],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut isize,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_680e(
    __args: *const [i8; 8],
    __args_2: *const [i8; 1],
    __args_3: *mut usize,
    __args_4: *mut isize,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_1385(
    __args: *const [i8; 8],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_ebcc(
    __args: *const [i8; 8],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut isize,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_8046(
    __args: *const [i8; 8],
    __args_2: *const [i8; 50],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_cc79(
    __args: *const [i8; 8],
    __args_2: *const [i8; 50],
    __args_3: *mut usize,
    __args_4: *mut isize,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_7517(
    __args: *const [i8; 8],
    __args_2: *const [i8; 52],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_47c1(
    __args: *const [i8; 8],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_3302_i8_array_ref(
    __args: *const [i8; 8],
    __args_2: *const [i8; 55],
    __args_3: *mut usize,
    __args_4: *mut isize,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_e479(
    __args: *const [i8; 8],
    __args_2: *const [i8; 56],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_490b(
    __args: *const [i8; 8],
    __args_2: *const [i8; 58],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_3347(
    __args: *const [i8; 8],
    __args_2: *const [i8; 59],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_3e1c(
    __args: *const [i8; 8],
    __args_2: *const [i8; 60],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_1bce(
    __args: *const [i8; 8],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_837d(
    __args: *const [i8; 8],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut isize,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_ba17(
    __args: *const [i8; 9],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_3a3d(
    __args: *const [i8; 9],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *mut isize,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_ac9f(
    __args: *const [i8; 9],
    __args_2: *const [i8; 50],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_90f4(
    __args: *const [i8; 9],
    __args_2: *const [i8; 52],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_d5f4(
    __args: *const [i8; 9],
    __args_2: *const [i8; 53],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_6677(
    __args: *const [i8; 9],
    __args_2: *const [i8; 54],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_7ac3(
    __args: *const [i8; 9],
    __args_2: *const [i8; 57],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_fb19(
    __args: *const [i8; 9],
    __args_2: *const [i8; 59],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_7876(
    __args: *const [i8; 9],
    __args_2: *const [i8; 62],
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_0f06(
    __args: *const [i8; 9],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *const i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_895c(
    __args: *const [i8; 9],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_ObjectProperty_c97b(
    __args: *const [i8; 9],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut isize,
    __args_5: *mut i32,
    __args_6: *mut vector_unique_ptr_StructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr_ObjectProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, vector_unique_ptr_StructProperty);
    let p_1 = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    ObjectProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_4.p() = vector_unique_ptr_StructProperty::new_vector_unique_ptr_StructProperty_ref(__args_6);
            t_4.live()
        },
        *__args_7,
    );
    unique_ptr_ObjectProperty::new_default_delete_ObjectProperty_0_ObjectProperty_ptr(p_1)
}

#[inline]
pub unsafe fn make_unique_StackFrameResult_1066(
    __args: *mut vector_unique_ptr_ObjectProperty,
) -> unique_ptr_StackFrameResult {
    rt::temp!(t_2, vector_unique_ptr_ObjectProperty);
    let p_1 = rt::operator_new(size_of::<StackFrameResult>()) as *mut StackFrameResult;
    *t_2.p() = vector_unique_ptr_ObjectProperty::new_vector_unique_ptr_ObjectProperty_ref(__args);
    StackFrameResult::ctor(p_1, t_2.live());
    unique_ptr_StackFrameResult::new_2a21(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_4ccb(
    __args: *const [i8; 10],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_ecd1(
    __args: *const [i8; 11],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_c4cf(
    __args: *const [i8; 12],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_3ef6(
    __args: *const [i8; 13],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_4f24(
    __args: *const [i8; 14],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_a928(
    __args: *const [i8; 15],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_23b4(
    __args: *const [i8; 16],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_c566(
    __args: *const [i8; 17],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_100d(
    __args: *const [i8; 18],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_27c6(
    __args: *const [i8; 19],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_fb69(
    __args: *const [i8; 20],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_202f(
    __args: *const [i8; 21],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_2c8a(
    __args: *const [i8; 22],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_cbef(
    __args: *const [i8; 23],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_807c(
    __args: *const [i8; 24],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_f3c5(
    __args: *const [i8; 25],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_529f(
    __args: *const [i8; 26],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_6c47(
    __args: *const [i8; 27],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_e460(
    __args: *const [i8; 28],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_003e(
    __args: *const [i8; 29],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_6775(
    __args: *const [i8; 30],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_9553(
    __args: *const [i8; 31],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_d4d4(
    __args: *const [i8; 32],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_c289(
    __args: *const [i8; 33],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_c1a5(
    __args: *const [i8; 36],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_1978(
    __args: *const [i8; 38],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_8f1a(
    __args: *const [i8; 40],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_556d(
    __args: *const [i8; 41],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_de45(
    __args: *const [i8; 43],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_d15e(
    __args: *const [i8; 4],
    __args_2: *const [i8; 49],
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_708d(
    __args: *const [i8; 4],
    __args_2: *const [i8; 62],
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_4195(
    __args: *const [i8; 4],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_c5bb(
    __args: *const [i8; 5],
    __args_2: *const [i8; 49],
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_08e7(
    __args: *const [i8; 5],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_724e(
    __args: *const [i8; 6],
    __args_2: *const [i8; 49],
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_08da(
    __args: *const [i8; 6],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_c9ed(
    __args: *const [i8; 7],
    __args_2: *const [i8; 53],
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_0604(
    __args: *const [i8; 7],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_636b(
    __args: *const [i8; 8],
    __args_2: *const [i8; 49],
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), __args_2 as *const i8, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_9c75(
    __args: *const [i8; 8],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_f3ca(
    __args: *const [i8; 9],
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *mut i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_StructProperty_4d63(
    __args: *const i8,
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *const i32,
    __args_5: *mut i32,
) -> unique_ptr_StructProperty {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    let p_1 = rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty;
    string::ctor_0(t_2.p(), __args, rt::zeroed!(allocator_i8));
    StructProperty::ctor(
        p_1,
        t_2.live(),
        {
            string::ctor_0(t_3.p(), *__args_2, rt::zeroed!(allocator_i8));
            t_3.live()
        },
        *__args_3 as usize,
        *__args_4 as u8,
        *__args_5 as u8,
    );
    unique_ptr_StructProperty::new_default_delete_StructProperty_0(p_1)
}

#[inline]
pub unsafe fn make_unique_TqAccessCheckInfo_usize_ref_0(__args: usize) -> unique_ptr_TqAccessCheckInfo {
    unique_ptr_TqAccessCheckInfo::new_8629(rt::new_at(
        rt::operator_new(size_of::<TqAccessCheckInfo>()) as *mut TqAccessCheckInfo,
        TqAccessCheckInfo::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqAccessorInfo_usize_ref_0(__args: usize) -> unique_ptr_TqAccessorInfo {
    unique_ptr_TqAccessorInfo::new_default_delete_TqAccessorInfo_0(rt::new_at(
        rt::operator_new(size_of::<TqAccessorInfo>()) as *mut TqAccessorInfo,
        TqAccessorInfo::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_6fb4(__args: usize) -> unique_ptr_TqAliasedArgumentsEntry {
    unique_ptr_TqAliasedArgumentsEntry::new_542e(rt::new_at(
        rt::operator_new(size_of::<TqAliasedArgumentsEntry>()) as *mut TqAliasedArgumentsEntry,
        TqAliasedArgumentsEntry::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_e11f(__args: usize) -> unique_ptr_TqArrayBoilerplateDescription {
    unique_ptr_TqArrayBoilerplateDescription::new_4b1c(rt::new_at(
        rt::operator_new(size_of::<TqArrayBoilerplateDescription>()) as *mut TqArrayBoilerplateDescription,
        TqArrayBoilerplateDescription::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqArrayList_usize_ref_0(__args: usize) -> unique_ptr_TqArrayList {
    unique_ptr_TqArrayList::new_default_delete_TqArrayList_0(rt::new_at(
        rt::operator_new(size_of::<TqArrayList>()) as *mut TqArrayList,
        TqArrayList::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_5fe8(__args: usize) -> unique_ptr_TqAsyncGeneratorRequest {
    unique_ptr_TqAsyncGeneratorRequest::new_98f4(rt::new_at(
        rt::operator_new(size_of::<TqAsyncGeneratorRequest>()) as *mut TqAsyncGeneratorRequest,
        TqAsyncGeneratorRequest::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqAsyncResumeTask_usize_ref_0(__args: usize) -> unique_ptr_TqAsyncResumeTask {
    unique_ptr_TqAsyncResumeTask::new_a772(rt::new_at(
        rt::operator_new(size_of::<TqAsyncResumeTask>()) as *mut TqAsyncResumeTask,
        TqAsyncResumeTask::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqAtomRegExpData_usize_ref_0(__args: usize) -> unique_ptr_TqAtomRegExpData {
    unique_ptr_TqAtomRegExpData::new_4db1(rt::new_at(
        rt::operator_new(size_of::<TqAtomRegExpData>()) as *mut TqAtomRegExpData,
        TqAtomRegExpData::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqBreakPoint_usize_ref_0(__args: usize) -> unique_ptr_TqBreakPoint {
    unique_ptr_TqBreakPoint::new_default_delete_TqBreakPoint_0(rt::new_at(
        rt::operator_new(size_of::<TqBreakPoint>()) as *mut TqBreakPoint,
        TqBreakPoint::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqBreakPointInfo_usize_ref_0(__args: usize) -> unique_ptr_TqBreakPointInfo {
    unique_ptr_TqBreakPointInfo::new_4bcf(rt::new_at(
        rt::operator_new(size_of::<TqBreakPointInfo>()) as *mut TqBreakPointInfo,
        TqBreakPointInfo::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqByteArray_usize_ref_0(__args: usize) -> unique_ptr_TqByteArray {
    unique_ptr_TqByteArray::new_default_delete_TqByteArray_0(rt::new_at(
        rt::operator_new(size_of::<TqByteArray>()) as *mut TqByteArray,
        TqByteArray::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqBytecodeArray_usize_ref_0(__args: usize) -> unique_ptr_TqBytecodeArray {
    unique_ptr_TqBytecodeArray::new_default_delete_TqBytecodeArray_0(rt::new_at(
        rt::operator_new(size_of::<TqBytecodeArray>()) as *mut TqBytecodeArray,
        TqBytecodeArray::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqBytecodeWrapper_usize_ref_0(__args: usize) -> unique_ptr_TqBytecodeWrapper {
    unique_ptr_TqBytecodeWrapper::new_8f41(rt::new_at(
        rt::operator_new(size_of::<TqBytecodeWrapper>()) as *mut TqBytecodeWrapper,
        TqBytecodeWrapper::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqCallSiteInfo_usize_ref_0(__args: usize) -> unique_ptr_TqCallSiteInfo {
    unique_ptr_TqCallSiteInfo::new_default_delete_TqCallSiteInfo_0(rt::new_at(
        rt::operator_new(size_of::<TqCallSiteInfo>()) as *mut TqCallSiteInfo,
        TqCallSiteInfo::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqCallableTask_usize_ref_0(__args: usize) -> unique_ptr_TqCallableTask {
    unique_ptr_TqCallableTask::new_default_delete_TqCallableTask_0(rt::new_at(
        rt::operator_new(size_of::<TqCallableTask>()) as *mut TqCallableTask,
        TqCallableTask::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqCallbackTask_usize_ref_0(__args: usize) -> unique_ptr_TqCallbackTask {
    unique_ptr_TqCallbackTask::new_default_delete_TqCallbackTask_0(rt::new_at(
        rt::operator_new(size_of::<TqCallbackTask>()) as *mut TqCallbackTask,
        TqCallbackTask::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqCell_usize_ref_0(__args: usize) -> unique_ptr_TqCell {
    unique_ptr_TqCell::new_default_delete_TqCell_0(rt::new_at(
        rt::operator_new(size_of::<TqCell>()) as *mut TqCell,
        TqCell::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqClassBoilerplate_usize_ref_0(__args: usize) -> unique_ptr_TqClassBoilerplate {
    unique_ptr_TqClassBoilerplate::new_daa7(rt::new_at(
        rt::operator_new(size_of::<TqClassBoilerplate>()) as *mut TqClassBoilerplate,
        TqClassBoilerplate::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_3108(__args: usize) -> unique_ptr_TqClosureFeedbackCellArray {
    unique_ptr_TqClosureFeedbackCellArray::new_1195(rt::new_at(
        rt::operator_new(size_of::<TqClosureFeedbackCellArray>()) as *mut TqClosureFeedbackCellArray,
        TqClosureFeedbackCellArray::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqConsString_usize_ref_0(__args: usize) -> unique_ptr_TqConsString {
    unique_ptr_TqConsString::new_default_delete_TqConsString_0(rt::new_at(
        rt::operator_new(size_of::<TqConsString>()) as *mut TqConsString,
        TqConsString::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqContext_usize_ref_0(__args: usize) -> unique_ptr_TqContext {
    unique_ptr_TqContext::new_default_delete_TqContext_0(rt::new_at(
        rt::operator_new(size_of::<TqContext>()) as *mut TqContext,
        TqContext::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqContextCell_usize_ref_0(__args: usize) -> unique_ptr_TqContextCell {
    unique_ptr_TqContextCell::new_default_delete_TqContextCell_0(rt::new_at(
        rt::operator_new(size_of::<TqContextCell>()) as *mut TqContextCell,
        TqContextCell::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqCoverageInfo_usize_ref_0(__args: usize) -> unique_ptr_TqCoverageInfo {
    unique_ptr_TqCoverageInfo::new_default_delete_TqCoverageInfo_0(rt::new_at(
        rt::operator_new(size_of::<TqCoverageInfo>()) as *mut TqCoverageInfo,
        TqCoverageInfo::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqCppGCManagedBase_usize_ref_0(__args: usize) -> unique_ptr_TqCppGCManagedBase {
    unique_ptr_TqCppGCManagedBase::new_31f1(rt::new_at(
        rt::operator_new(size_of::<TqCppGCManagedBase>()) as *mut TqCppGCManagedBase,
        TqCppGCManagedBase::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_4caf(__args: usize) -> unique_ptr_TqCppHeapExternalObject {
    unique_ptr_TqCppHeapExternalObject::new_7b5b(rt::new_at(
        rt::operator_new(size_of::<TqCppHeapExternalObject>()) as *mut TqCppHeapExternalObject,
        TqCppHeapExternalObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqDataHandler_usize_ref_0(__args: usize) -> unique_ptr_TqDataHandler {
    unique_ptr_TqDataHandler::new_default_delete_TqDataHandler_0(rt::new_at(
        rt::operator_new(size_of::<TqDataHandler>()) as *mut TqDataHandler,
        TqDataHandler::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqDebugInfo_usize_ref_0(__args: usize) -> unique_ptr_TqDebugInfo {
    unique_ptr_TqDebugInfo::new_default_delete_TqDebugInfo_0(rt::new_at(
        rt::operator_new(size_of::<TqDebugInfo>()) as *mut TqDebugInfo,
        TqDebugInfo::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_a90b(__args: usize) -> unique_ptr_TqDebugScriptScopeInfo {
    unique_ptr_TqDebugScriptScopeInfo::new_c802(rt::new_at(
        rt::operator_new(size_of::<TqDebugScriptScopeInfo>()) as *mut TqDebugScriptScopeInfo,
        TqDebugScriptScopeInfo::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqDescriptorArray_usize_ref_0(__args: usize) -> unique_ptr_TqDescriptorArray {
    unique_ptr_TqDescriptorArray::new_0778(rt::new_at(
        rt::operator_new(size_of::<TqDescriptorArray>()) as *mut TqDescriptorArray,
        TqDescriptorArray::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_ff46(__args: usize) -> unique_ptr_TqDictionaryTemplateInfo {
    unique_ptr_TqDictionaryTemplateInfo::new_906d(rt::new_at(
        rt::operator_new(size_of::<TqDictionaryTemplateInfo>()) as *mut TqDictionaryTemplateInfo,
        TqDictionaryTemplateInfo::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqEmbedderDataArray_usize_ref_0(__args: usize) -> unique_ptr_TqEmbedderDataArray {
    unique_ptr_TqEmbedderDataArray::new_7868(rt::new_at(
        rt::operator_new(size_of::<TqEmbedderDataArray>()) as *mut TqEmbedderDataArray,
        TqEmbedderDataArray::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqEnumCache_usize_ref_0(__args: usize) -> unique_ptr_TqEnumCache {
    unique_ptr_TqEnumCache::new_default_delete_TqEnumCache_0(rt::new_at(
        rt::operator_new(size_of::<TqEnumCache>()) as *mut TqEnumCache,
        TqEnumCache::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqErrorStackData_usize_ref_0(__args: usize) -> unique_ptr_TqErrorStackData {
    unique_ptr_TqErrorStackData::new_6f32(rt::new_at(
        rt::operator_new(size_of::<TqErrorStackData>()) as *mut TqErrorStackData,
        TqErrorStackData::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_90d6(__args: usize) -> unique_ptr_TqExposedTrustedObject {
    unique_ptr_TqExposedTrustedObject::new_b0c8(rt::new_at(
        rt::operator_new(size_of::<TqExposedTrustedObject>()) as *mut TqExposedTrustedObject,
        TqExposedTrustedObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_202e(__args: usize) -> unique_ptr_TqExternalOneByteString {
    unique_ptr_TqExternalOneByteString::new_5dc7(rt::new_at(
        rt::operator_new(size_of::<TqExternalOneByteString>()) as *mut TqExternalOneByteString,
        TqExternalOneByteString::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_a48e(__args: usize) -> unique_ptr_TqExternalTwoByteString {
    unique_ptr_TqExternalTwoByteString::new_70b9(rt::new_at(
        rt::operator_new(size_of::<TqExternalTwoByteString>()) as *mut TqExternalTwoByteString,
        TqExternalTwoByteString::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqFeedbackCell_usize_ref_0(__args: usize) -> unique_ptr_TqFeedbackCell {
    unique_ptr_TqFeedbackCell::new_default_delete_TqFeedbackCell_0(rt::new_at(
        rt::operator_new(size_of::<TqFeedbackCell>()) as *mut TqFeedbackCell,
        TqFeedbackCell::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqFeedbackMetadata_usize_ref_0(__args: usize) -> unique_ptr_TqFeedbackMetadata {
    unique_ptr_TqFeedbackMetadata::new_b758(rt::new_at(
        rt::operator_new(size_of::<TqFeedbackMetadata>()) as *mut TqFeedbackMetadata,
        TqFeedbackMetadata::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqFeedbackVector_usize_ref_0(__args: usize) -> unique_ptr_TqFeedbackVector {
    unique_ptr_TqFeedbackVector::new_cb0d(rt::new_at(
        rt::operator_new(size_of::<TqFeedbackVector>()) as *mut TqFeedbackVector,
        TqFeedbackVector::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqFixedArray_usize_ref_0(__args: usize) -> unique_ptr_TqFixedArray {
    unique_ptr_TqFixedArray::new_default_delete_TqFixedArray_0(rt::new_at(
        rt::operator_new(size_of::<TqFixedArray>()) as *mut TqFixedArray,
        TqFixedArray::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqFixedArrayBase_usize_ref_0(__args: usize) -> unique_ptr_TqFixedArrayBase {
    unique_ptr_TqFixedArrayBase::new_6c73(rt::new_at(
        rt::operator_new(size_of::<TqFixedArrayBase>()) as *mut TqFixedArrayBase,
        TqFixedArrayBase::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqFixedDoubleArray_usize_ref_0(__args: usize) -> unique_ptr_TqFixedDoubleArray {
    unique_ptr_TqFixedDoubleArray::new_e91f(rt::new_at(
        rt::operator_new(size_of::<TqFixedDoubleArray>()) as *mut TqFixedDoubleArray,
        TqFixedDoubleArray::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_a4b8(__args: usize) -> unique_ptr_TqForInEnumeratorHolder {
    unique_ptr_TqForInEnumeratorHolder::new_2da1(rt::new_at(
        rt::operator_new(size_of::<TqForInEnumeratorHolder>()) as *mut TqForInEnumeratorHolder,
        TqForInEnumeratorHolder::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqForeign_usize_ref_0(__args: usize) -> unique_ptr_TqForeign {
    unique_ptr_TqForeign::new_default_delete_TqForeign_0(rt::new_at(
        rt::operator_new(size_of::<TqForeign>()) as *mut TqForeign,
        TqForeign::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_c2db(__args: usize) -> unique_ptr_TqFunctionTemplateInfo {
    unique_ptr_TqFunctionTemplateInfo::new_c374(rt::new_at(
        rt::operator_new(size_of::<TqFunctionTemplateInfo>()) as *mut TqFunctionTemplateInfo,
        TqFunctionTemplateInfo::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_11ee(__args: usize) -> unique_ptr_TqFunctionTemplateRareData {
    unique_ptr_TqFunctionTemplateRareData::new_c5b4(rt::new_at(
        rt::operator_new(size_of::<TqFunctionTemplateRareData>()) as *mut TqFunctionTemplateRareData,
        TqFunctionTemplateRareData::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqHeapNumber_usize_ref_0(__args: usize) -> unique_ptr_TqHeapNumber {
    unique_ptr_TqHeapNumber::new_default_delete_TqHeapNumber_0(rt::new_at(
        rt::operator_new(size_of::<TqHeapNumber>()) as *mut TqHeapNumber,
        TqHeapNumber::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqHeapObject_usize_ref_0(__args: usize) -> unique_ptr_TqHeapObject {
    unique_ptr_TqHeapObject::new_default_delete_TqHeapObject_0(rt::new_at(
        rt::operator_new(size_of::<TqHeapObject>()) as *mut TqHeapObject,
        TqHeapObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqInterceptorInfo_usize_ref_0(__args: usize) -> unique_ptr_TqInterceptorInfo {
    unique_ptr_TqInterceptorInfo::new_c790(rt::new_at(
        rt::operator_new(size_of::<TqInterceptorInfo>()) as *mut TqInterceptorInfo,
        TqInterceptorInfo::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqInterpreterData_usize_ref_0(__args: usize) -> unique_ptr_TqInterpreterData {
    unique_ptr_TqInterpreterData::new_3ece(rt::new_at(
        rt::operator_new(size_of::<TqInterpreterData>()) as *mut TqInterpreterData,
        TqInterpreterData::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqIrRegExpData_usize_ref_0(__args: usize) -> unique_ptr_TqIrRegExpData {
    unique_ptr_TqIrRegExpData::new_default_delete_TqIrRegExpData_0(rt::new_at(
        rt::operator_new(size_of::<TqIrRegExpData>()) as *mut TqIrRegExpData,
        TqIrRegExpData::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_5ce4(__args: usize) -> unique_ptr_TqJSAPIObjectWithEmbedderSlots {
    unique_ptr_TqJSAPIObjectWithEmbedderSlots::new_4ddf(rt::new_at(
        rt::operator_new(size_of::<TqJSAPIObjectWithEmbedderSlots>()) as *mut TqJSAPIObjectWithEmbedderSlots,
        TqJSAPIObjectWithEmbedderSlots::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSArgumentsObject_usize_ref_0(__args: usize) -> unique_ptr_TqJSArgumentsObject {
    unique_ptr_TqJSArgumentsObject::new_f2d6(rt::new_at(
        rt::operator_new(size_of::<TqJSArgumentsObject>()) as *mut TqJSArgumentsObject,
        TqJSArgumentsObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSArray_usize_ref_0(__args: usize) -> unique_ptr_TqJSArray {
    unique_ptr_TqJSArray::new_default_delete_TqJSArray_0(rt::new_at(
        rt::operator_new(size_of::<TqJSArray>()) as *mut TqJSArray,
        TqJSArray::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSArrayBuffer_usize_ref_0(__args: usize) -> unique_ptr_TqJSArrayBuffer {
    unique_ptr_TqJSArrayBuffer::new_default_delete_TqJSArrayBuffer_0(rt::new_at(
        rt::operator_new(size_of::<TqJSArrayBuffer>()) as *mut TqJSArrayBuffer,
        TqJSArrayBuffer::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSArrayBufferView_usize_ref_0(__args: usize) -> unique_ptr_TqJSArrayBufferView {
    unique_ptr_TqJSArrayBufferView::new_e099(rt::new_at(
        rt::operator_new(size_of::<TqJSArrayBufferView>()) as *mut TqJSArrayBufferView,
        TqJSArrayBufferView::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSArrayIterator_usize_ref_0(__args: usize) -> unique_ptr_TqJSArrayIterator {
    unique_ptr_TqJSArrayIterator::new_ef8f(rt::new_at(
        rt::operator_new(size_of::<TqJSArrayIterator>()) as *mut TqJSArrayIterator,
        TqJSArrayIterator::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_ff6e(__args: usize) -> unique_ptr_TqJSAsyncDisposableStack {
    unique_ptr_TqJSAsyncDisposableStack::new_8cc2(rt::new_at(
        rt::operator_new(size_of::<TqJSAsyncDisposableStack>()) as *mut TqJSAsyncDisposableStack,
        TqJSAsyncDisposableStack::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_5d8d(__args: usize) -> unique_ptr_TqJSAsyncFromSyncIterator {
    unique_ptr_TqJSAsyncFromSyncIterator::new_b26c(rt::new_at(
        rt::operator_new(size_of::<TqJSAsyncFromSyncIterator>()) as *mut TqJSAsyncFromSyncIterator,
        TqJSAsyncFromSyncIterator::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_6ad5(__args: usize) -> unique_ptr_TqJSAsyncFunctionObject {
    unique_ptr_TqJSAsyncFunctionObject::new_8979(rt::new_at(
        rt::operator_new(size_of::<TqJSAsyncFunctionObject>()) as *mut TqJSAsyncFunctionObject,
        TqJSAsyncFunctionObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_48e2(__args: usize) -> unique_ptr_TqJSAsyncGeneratorObject {
    unique_ptr_TqJSAsyncGeneratorObject::new_e8a1(rt::new_at(
        rt::operator_new(size_of::<TqJSAsyncGeneratorObject>()) as *mut TqJSAsyncGeneratorObject,
        TqJSAsyncGeneratorObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSBoundFunction_usize_ref_0(__args: usize) -> unique_ptr_TqJSBoundFunction {
    unique_ptr_TqJSBoundFunction::new_aeb9(rt::new_at(
        rt::operator_new(size_of::<TqJSBoundFunction>()) as *mut TqJSBoundFunction,
        TqJSBoundFunction::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSCollator_usize_ref_0(__args: usize) -> unique_ptr_TqJSCollator {
    unique_ptr_TqJSCollator::new_default_delete_TqJSCollator_0(rt::new_at(
        rt::operator_new(size_of::<TqJSCollator>()) as *mut TqJSCollator,
        TqJSCollator::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSCollection_usize_ref_0(__args: usize) -> unique_ptr_TqJSCollection {
    unique_ptr_TqJSCollection::new_default_delete_TqJSCollection_0(rt::new_at(
        rt::operator_new(size_of::<TqJSCollection>()) as *mut TqJSCollection,
        TqJSCollection::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_222f(__args: usize) -> unique_ptr_TqJSCollectionIterator {
    unique_ptr_TqJSCollectionIterator::new_6de2(rt::new_at(
        rt::operator_new(size_of::<TqJSCollectionIterator>()) as *mut TqJSCollectionIterator,
        TqJSCollectionIterator::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_89b3(__args: usize) -> unique_ptr_TqJSCustomElementsObject {
    unique_ptr_TqJSCustomElementsObject::new_724e(rt::new_at(
        rt::operator_new(size_of::<TqJSCustomElementsObject>()) as *mut TqJSCustomElementsObject,
        TqJSCustomElementsObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSDataView_usize_ref_0(__args: usize) -> unique_ptr_TqJSDataView {
    unique_ptr_TqJSDataView::new_default_delete_TqJSDataView_0(rt::new_at(
        rt::operator_new(size_of::<TqJSDataView>()) as *mut TqJSDataView,
        TqJSDataView::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_bbc6(__args: usize) -> unique_ptr_TqJSDataViewOrRabGsabDataView {
    unique_ptr_TqJSDataViewOrRabGsabDataView::new_a495(rt::new_at(
        rt::operator_new(size_of::<TqJSDataViewOrRabGsabDataView>()) as *mut TqJSDataViewOrRabGsabDataView,
        TqJSDataViewOrRabGsabDataView::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSDate_usize_ref_0(__args: usize) -> unique_ptr_TqJSDate {
    unique_ptr_TqJSDate::new_default_delete_TqJSDate_0(rt::new_at(
        rt::operator_new(size_of::<TqJSDate>()) as *mut TqJSDate,
        TqJSDate::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSDateTimeFormat_usize_ref_0(__args: usize) -> unique_ptr_TqJSDateTimeFormat {
    unique_ptr_TqJSDateTimeFormat::new_4cd2(rt::new_at(
        rt::operator_new(size_of::<TqJSDateTimeFormat>()) as *mut TqJSDateTimeFormat,
        TqJSDateTimeFormat::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_f799(__args: usize) -> unique_ptr_TqJSDeferredModuleNamespace {
    unique_ptr_TqJSDeferredModuleNamespace::new_c628(rt::new_at(
        rt::operator_new(size_of::<TqJSDeferredModuleNamespace>()) as *mut TqJSDeferredModuleNamespace,
        TqJSDeferredModuleNamespace::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_cf37(__args: usize) -> unique_ptr_TqJSDetachedTypedArray {
    unique_ptr_TqJSDetachedTypedArray::new_bcaf(rt::new_at(
        rt::operator_new(size_of::<TqJSDetachedTypedArray>()) as *mut TqJSDetachedTypedArray,
        TqJSDetachedTypedArray::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSDisplayNames_usize_ref_0(__args: usize) -> unique_ptr_TqJSDisplayNames {
    unique_ptr_TqJSDisplayNames::new_24b0(rt::new_at(
        rt::operator_new(size_of::<TqJSDisplayNames>()) as *mut TqJSDisplayNames,
        TqJSDisplayNames::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_ca6e(__args: usize) -> unique_ptr_TqJSDisposableStackBase {
    unique_ptr_TqJSDisposableStackBase::new_922f(rt::new_at(
        rt::operator_new(size_of::<TqJSDisposableStackBase>()) as *mut TqJSDisposableStackBase,
        TqJSDisposableStackBase::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSDurationFormat_usize_ref_0(__args: usize) -> unique_ptr_TqJSDurationFormat {
    unique_ptr_TqJSDurationFormat::new_7243(rt::new_at(
        rt::operator_new(size_of::<TqJSDurationFormat>()) as *mut TqJSDurationFormat,
        TqJSDurationFormat::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSExternalObject_usize_ref_0(__args: usize) -> unique_ptr_TqJSExternalObject {
    unique_ptr_TqJSExternalObject::new_63d0(rt::new_at(
        rt::operator_new(size_of::<TqJSExternalObject>()) as *mut TqJSExternalObject,
        TqJSExternalObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_5720(__args: usize) -> unique_ptr_TqJSFinalizationRegistry {
    unique_ptr_TqJSFinalizationRegistry::new_b93e(rt::new_at(
        rt::operator_new(size_of::<TqJSFinalizationRegistry>()) as *mut TqJSFinalizationRegistry,
        TqJSFinalizationRegistry::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSFunction_usize_ref_0(__args: usize) -> unique_ptr_TqJSFunction {
    unique_ptr_TqJSFunction::new_default_delete_TqJSFunction_0(rt::new_at(
        rt::operator_new(size_of::<TqJSFunction>()) as *mut TqJSFunction,
        TqJSFunction::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_80e1(__args: usize) -> unique_ptr_30c3 {
    unique_ptr_30c3::new_abf7(rt::new_at(
        rt::operator_new(size_of::<TqJSFunctionOrBoundFunctionOrWrappedFunction>())
            as *mut TqJSFunctionOrBoundFunctionOrWrappedFunction,
        TqJSFunctionOrBoundFunctionOrWrappedFunction::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_8676(__args: usize) -> unique_ptr_TqJSFunctionWithPrototype {
    unique_ptr_TqJSFunctionWithPrototype::new_7be2(rt::new_at(
        rt::operator_new(size_of::<TqJSFunctionWithPrototype>()) as *mut TqJSFunctionWithPrototype,
        TqJSFunctionWithPrototype::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_9999(__args: usize) -> unique_ptr_TqJSFunctionWithoutPrototype {
    unique_ptr_TqJSFunctionWithoutPrototype::new_5eb5(rt::new_at(
        rt::operator_new(size_of::<TqJSFunctionWithoutPrototype>()) as *mut TqJSFunctionWithoutPrototype,
        TqJSFunctionWithoutPrototype::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSGeneratorObject_usize_ref_0(__args: usize) -> unique_ptr_TqJSGeneratorObject {
    unique_ptr_TqJSGeneratorObject::new_e5f0(rt::new_at(
        rt::operator_new(size_of::<TqJSGeneratorObject>()) as *mut TqJSGeneratorObject,
        TqJSGeneratorObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSGlobalObject_usize_ref_0(__args: usize) -> unique_ptr_TqJSGlobalObject {
    unique_ptr_TqJSGlobalObject::new_8716(rt::new_at(
        rt::operator_new(size_of::<TqJSGlobalObject>()) as *mut TqJSGlobalObject,
        TqJSGlobalObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSGlobalProxy_usize_ref_0(__args: usize) -> unique_ptr_TqJSGlobalProxy {
    unique_ptr_TqJSGlobalProxy::new_default_delete_TqJSGlobalProxy_0(rt::new_at(
        rt::operator_new(size_of::<TqJSGlobalProxy>()) as *mut TqJSGlobalProxy,
        TqJSGlobalProxy::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_f378(__args: usize) -> unique_ptr_TqJSIteratorConcatHelper {
    unique_ptr_TqJSIteratorConcatHelper::new_29ca(rt::new_at(
        rt::operator_new(size_of::<TqJSIteratorConcatHelper>()) as *mut TqJSIteratorConcatHelper,
        TqJSIteratorConcatHelper::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_adf6(__args: usize) -> unique_ptr_TqJSIteratorDropHelper {
    unique_ptr_TqJSIteratorDropHelper::new_80be(rt::new_at(
        rt::operator_new(size_of::<TqJSIteratorDropHelper>()) as *mut TqJSIteratorDropHelper,
        TqJSIteratorDropHelper::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_5511(__args: usize) -> unique_ptr_TqJSIteratorFilterHelper {
    unique_ptr_TqJSIteratorFilterHelper::new_ffd0(rt::new_at(
        rt::operator_new(size_of::<TqJSIteratorFilterHelper>()) as *mut TqJSIteratorFilterHelper,
        TqJSIteratorFilterHelper::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_0b07(__args: usize) -> unique_ptr_TqJSIteratorFlatMapHelper {
    unique_ptr_TqJSIteratorFlatMapHelper::new_63d6(rt::new_at(
        rt::operator_new(size_of::<TqJSIteratorFlatMapHelper>()) as *mut TqJSIteratorFlatMapHelper,
        TqJSIteratorFlatMapHelper::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSIteratorHelper_usize_ref_0(__args: usize) -> unique_ptr_TqJSIteratorHelper {
    unique_ptr_TqJSIteratorHelper::new_f29f(rt::new_at(
        rt::operator_new(size_of::<TqJSIteratorHelper>()) as *mut TqJSIteratorHelper,
        TqJSIteratorHelper::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_69c9(__args: usize) -> unique_ptr_TqJSIteratorHelperSimple {
    unique_ptr_TqJSIteratorHelperSimple::new_1575(rt::new_at(
        rt::operator_new(size_of::<TqJSIteratorHelperSimple>()) as *mut TqJSIteratorHelperSimple,
        TqJSIteratorHelperSimple::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_4e50(__args: usize) -> unique_ptr_TqJSIteratorMapHelper {
    unique_ptr_TqJSIteratorMapHelper::new_7100(rt::new_at(
        rt::operator_new(size_of::<TqJSIteratorMapHelper>()) as *mut TqJSIteratorMapHelper,
        TqJSIteratorMapHelper::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_220a(__args: usize) -> unique_ptr_TqJSIteratorTakeHelper {
    unique_ptr_TqJSIteratorTakeHelper::new_9e89(rt::new_at(
        rt::operator_new(size_of::<TqJSIteratorTakeHelper>()) as *mut TqJSIteratorTakeHelper,
        TqJSIteratorTakeHelper::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_2401(__args: usize) -> unique_ptr_TqJSIteratorZipHelper {
    unique_ptr_TqJSIteratorZipHelper::new_6495(rt::new_at(
        rt::operator_new(size_of::<TqJSIteratorZipHelper>()) as *mut TqJSIteratorZipHelper,
        TqJSIteratorZipHelper::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_d7b6(__args: usize) -> unique_ptr_TqJSIteratorZipKeyedHelper {
    unique_ptr_TqJSIteratorZipKeyedHelper::new_a67b(rt::new_at(
        rt::operator_new(size_of::<TqJSIteratorZipKeyedHelper>()) as *mut TqJSIteratorZipKeyedHelper,
        TqJSIteratorZipKeyedHelper::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSListFormat_usize_ref_0(__args: usize) -> unique_ptr_TqJSListFormat {
    unique_ptr_TqJSListFormat::new_default_delete_TqJSListFormat_0(rt::new_at(
        rt::operator_new(size_of::<TqJSListFormat>()) as *mut TqJSListFormat,
        TqJSListFormat::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSLocale_usize_ref_0(__args: usize) -> unique_ptr_TqJSLocale {
    unique_ptr_TqJSLocale::new_default_delete_TqJSLocale_0(rt::new_at(
        rt::operator_new(size_of::<TqJSLocale>()) as *mut TqJSLocale,
        TqJSLocale::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSMap_usize_ref_0(__args: usize) -> unique_ptr_TqJSMap {
    unique_ptr_TqJSMap::new_default_delete_TqJSMap_0(rt::new_at(
        rt::operator_new(size_of::<TqJSMap>()) as *mut TqJSMap,
        TqJSMap::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSMapIterator_usize_ref_0(__args: usize) -> unique_ptr_TqJSMapIterator {
    unique_ptr_TqJSMapIterator::new_default_delete_TqJSMapIterator_0(rt::new_at(
        rt::operator_new(size_of::<TqJSMapIterator>()) as *mut TqJSMapIterator,
        TqJSMapIterator::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSMessageObject_usize_ref_0(__args: usize) -> unique_ptr_TqJSMessageObject {
    unique_ptr_TqJSMessageObject::new_e14b(rt::new_at(
        rt::operator_new(size_of::<TqJSMessageObject>()) as *mut TqJSMessageObject,
        TqJSMessageObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSModuleNamespace_usize_ref_0(__args: usize) -> unique_ptr_TqJSModuleNamespace {
    unique_ptr_TqJSModuleNamespace::new_9fa0(rt::new_at(
        rt::operator_new(size_of::<TqJSModuleNamespace>()) as *mut TqJSModuleNamespace,
        TqJSModuleNamespace::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSNumberFormat_usize_ref_0(__args: usize) -> unique_ptr_TqJSNumberFormat {
    unique_ptr_TqJSNumberFormat::new_697a(rt::new_at(
        rt::operator_new(size_of::<TqJSNumberFormat>()) as *mut TqJSNumberFormat,
        TqJSNumberFormat::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSObject_usize_ref_0(__args: usize) -> unique_ptr_TqJSObject {
    unique_ptr_TqJSObject::new_default_delete_TqJSObject_0(rt::new_at(
        rt::operator_new(size_of::<TqJSObject>()) as *mut TqJSObject,
        TqJSObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_f4d4(__args: usize) -> unique_ptr_TqJSObjectWithEmbedderSlots {
    unique_ptr_TqJSObjectWithEmbedderSlots::new_31a2(rt::new_at(
        rt::operator_new(size_of::<TqJSObjectWithEmbedderSlots>()) as *mut TqJSObjectWithEmbedderSlots,
        TqJSObjectWithEmbedderSlots::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSPluralRules_usize_ref_0(__args: usize) -> unique_ptr_TqJSPluralRules {
    unique_ptr_TqJSPluralRules::new_default_delete_TqJSPluralRules_0(rt::new_at(
        rt::operator_new(size_of::<TqJSPluralRules>()) as *mut TqJSPluralRules,
        TqJSPluralRules::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSPrimitiveWrapper_usize_ref_0(__args: usize) -> unique_ptr_TqJSPrimitiveWrapper {
    unique_ptr_TqJSPrimitiveWrapper::new_5456(rt::new_at(
        rt::operator_new(size_of::<TqJSPrimitiveWrapper>()) as *mut TqJSPrimitiveWrapper,
        TqJSPrimitiveWrapper::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSPromise_usize_ref_0(__args: usize) -> unique_ptr_TqJSPromise {
    unique_ptr_TqJSPromise::new_default_delete_TqJSPromise_0(rt::new_at(
        rt::operator_new(size_of::<TqJSPromise>()) as *mut TqJSPromise,
        TqJSPromise::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSProxy_usize_ref_0(__args: usize) -> unique_ptr_TqJSProxy {
    unique_ptr_TqJSProxy::new_default_delete_TqJSProxy_0(rt::new_at(
        rt::operator_new(size_of::<TqJSProxy>()) as *mut TqJSProxy,
        TqJSProxy::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSRabGsabDataView_usize_ref_0(__args: usize) -> unique_ptr_TqJSRabGsabDataView {
    unique_ptr_TqJSRabGsabDataView::new_e1ae(rt::new_at(
        rt::operator_new(size_of::<TqJSRabGsabDataView>()) as *mut TqJSRabGsabDataView,
        TqJSRabGsabDataView::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSRawJson_usize_ref_0(__args: usize) -> unique_ptr_TqJSRawJson {
    unique_ptr_TqJSRawJson::new_default_delete_TqJSRawJson_0(rt::new_at(
        rt::operator_new(size_of::<TqJSRawJson>()) as *mut TqJSRawJson,
        TqJSRawJson::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSReceiver_usize_ref_0(__args: usize) -> unique_ptr_TqJSReceiver {
    unique_ptr_TqJSReceiver::new_default_delete_TqJSReceiver_0(rt::new_at(
        rt::operator_new(size_of::<TqJSReceiver>()) as *mut TqJSReceiver,
        TqJSReceiver::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSRegExp_usize_ref_0(__args: usize) -> unique_ptr_TqJSRegExp {
    unique_ptr_TqJSRegExp::new_default_delete_TqJSRegExp_0(rt::new_at(
        rt::operator_new(size_of::<TqJSRegExp>()) as *mut TqJSRegExp,
        TqJSRegExp::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_b336(__args: usize) -> unique_ptr_TqJSRegExpStringIterator {
    unique_ptr_TqJSRegExpStringIterator::new_f230(rt::new_at(
        rt::operator_new(size_of::<TqJSRegExpStringIterator>()) as *mut TqJSRegExpStringIterator,
        TqJSRegExpStringIterator::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_e1e0(__args: usize) -> unique_ptr_TqJSRelativeTimeFormat {
    unique_ptr_TqJSRelativeTimeFormat::new_8545(rt::new_at(
        rt::operator_new(size_of::<TqJSRelativeTimeFormat>()) as *mut TqJSRelativeTimeFormat,
        TqJSRelativeTimeFormat::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSSegmentIterator_usize_ref_0(__args: usize) -> unique_ptr_TqJSSegmentIterator {
    unique_ptr_TqJSSegmentIterator::new_5bd9(rt::new_at(
        rt::operator_new(size_of::<TqJSSegmentIterator>()) as *mut TqJSSegmentIterator,
        TqJSSegmentIterator::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSSegmenter_usize_ref_0(__args: usize) -> unique_ptr_TqJSSegmenter {
    unique_ptr_TqJSSegmenter::new_default_delete_TqJSSegmenter_0(rt::new_at(
        rt::operator_new(size_of::<TqJSSegmenter>()) as *mut TqJSSegmenter,
        TqJSSegmenter::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSSegments_usize_ref_0(__args: usize) -> unique_ptr_TqJSSegments {
    unique_ptr_TqJSSegments::new_default_delete_TqJSSegments_0(rt::new_at(
        rt::operator_new(size_of::<TqJSSegments>()) as *mut TqJSSegments,
        TqJSSegments::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSSet_usize_ref_0(__args: usize) -> unique_ptr_TqJSSet {
    unique_ptr_TqJSSet::new_default_delete_TqJSSet_0(rt::new_at(
        rt::operator_new(size_of::<TqJSSet>()) as *mut TqJSSet,
        TqJSSet::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSSetIterator_usize_ref_0(__args: usize) -> unique_ptr_TqJSSetIterator {
    unique_ptr_TqJSSetIterator::new_default_delete_TqJSSetIterator_0(rt::new_at(
        rt::operator_new(size_of::<TqJSSetIterator>()) as *mut TqJSSetIterator,
        TqJSSetIterator::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSShadowRealm_usize_ref_0(__args: usize) -> unique_ptr_TqJSShadowRealm {
    unique_ptr_TqJSShadowRealm::new_default_delete_TqJSShadowRealm_0(rt::new_at(
        rt::operator_new(size_of::<TqJSShadowRealm>()) as *mut TqJSShadowRealm,
        TqJSShadowRealm::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSSpecialObject_usize_ref_0(__args: usize) -> unique_ptr_TqJSSpecialObject {
    unique_ptr_TqJSSpecialObject::new_c7b6(rt::new_at(
        rt::operator_new(size_of::<TqJSSpecialObject>()) as *mut TqJSSpecialObject,
        TqJSSpecialObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSStringIterator_usize_ref_0(__args: usize) -> unique_ptr_TqJSStringIterator {
    unique_ptr_TqJSStringIterator::new_a0c5(rt::new_at(
        rt::operator_new(size_of::<TqJSStringIterator>()) as *mut TqJSStringIterator,
        TqJSStringIterator::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_ce43(__args: usize) -> unique_ptr_TqJSSyncDisposableStack {
    unique_ptr_TqJSSyncDisposableStack::new_abb1(rt::new_at(
        rt::operator_new(size_of::<TqJSSyncDisposableStack>()) as *mut TqJSSyncDisposableStack,
        TqJSSyncDisposableStack::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSTemporalDuration_usize_ref_0(__args: usize) -> unique_ptr_TqJSTemporalDuration {
    unique_ptr_TqJSTemporalDuration::new_4b1c(rt::new_at(
        rt::operator_new(size_of::<TqJSTemporalDuration>()) as *mut TqJSTemporalDuration,
        TqJSTemporalDuration::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSTemporalInstant_usize_ref_0(__args: usize) -> unique_ptr_TqJSTemporalInstant {
    unique_ptr_TqJSTemporalInstant::new_4568(rt::new_at(
        rt::operator_new(size_of::<TqJSTemporalInstant>()) as *mut TqJSTemporalInstant,
        TqJSTemporalInstant::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_093f(__args: usize) -> unique_ptr_TqJSTemporalPlainDate {
    unique_ptr_TqJSTemporalPlainDate::new_abbc(rt::new_at(
        rt::operator_new(size_of::<TqJSTemporalPlainDate>()) as *mut TqJSTemporalPlainDate,
        TqJSTemporalPlainDate::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_2fe6(__args: usize) -> unique_ptr_TqJSTemporalPlainDateTime {
    unique_ptr_TqJSTemporalPlainDateTime::new_2045(rt::new_at(
        rt::operator_new(size_of::<TqJSTemporalPlainDateTime>()) as *mut TqJSTemporalPlainDateTime,
        TqJSTemporalPlainDateTime::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_e67c(__args: usize) -> unique_ptr_TqJSTemporalPlainMonthDay {
    unique_ptr_TqJSTemporalPlainMonthDay::new_075a(rt::new_at(
        rt::operator_new(size_of::<TqJSTemporalPlainMonthDay>()) as *mut TqJSTemporalPlainMonthDay,
        TqJSTemporalPlainMonthDay::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_3dd6(__args: usize) -> unique_ptr_TqJSTemporalPlainTime {
    unique_ptr_TqJSTemporalPlainTime::new_e6d4(rt::new_at(
        rt::operator_new(size_of::<TqJSTemporalPlainTime>()) as *mut TqJSTemporalPlainTime,
        TqJSTemporalPlainTime::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_701c(__args: usize) -> unique_ptr_TqJSTemporalPlainYearMonth {
    unique_ptr_TqJSTemporalPlainYearMonth::new_014b(rt::new_at(
        rt::operator_new(size_of::<TqJSTemporalPlainYearMonth>()) as *mut TqJSTemporalPlainYearMonth,
        TqJSTemporalPlainYearMonth::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_749c(__args: usize) -> unique_ptr_TqJSTemporalZonedDateTime {
    unique_ptr_TqJSTemporalZonedDateTime::new_8000(rt::new_at(
        rt::operator_new(size_of::<TqJSTemporalZonedDateTime>()) as *mut TqJSTemporalZonedDateTime,
        TqJSTemporalZonedDateTime::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSTypedArray_usize_ref_0(__args: usize) -> unique_ptr_TqJSTypedArray {
    unique_ptr_TqJSTypedArray::new_default_delete_TqJSTypedArray_0(rt::new_at(
        rt::operator_new(size_of::<TqJSTypedArray>()) as *mut TqJSTypedArray,
        TqJSTypedArray::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSV8BreakIterator_usize_ref_0(__args: usize) -> unique_ptr_TqJSV8BreakIterator {
    unique_ptr_TqJSV8BreakIterator::new_80b2(rt::new_at(
        rt::operator_new(size_of::<TqJSV8BreakIterator>()) as *mut TqJSV8BreakIterator,
        TqJSV8BreakIterator::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_7694(__args: usize) -> unique_ptr_TqJSValidIteratorWrapper {
    unique_ptr_TqJSValidIteratorWrapper::new_487a(rt::new_at(
        rt::operator_new(size_of::<TqJSValidIteratorWrapper>()) as *mut TqJSValidIteratorWrapper,
        TqJSValidIteratorWrapper::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSWeakCollection_usize_ref_0(__args: usize) -> unique_ptr_TqJSWeakCollection {
    unique_ptr_TqJSWeakCollection::new_ee0b(rt::new_at(
        rt::operator_new(size_of::<TqJSWeakCollection>()) as *mut TqJSWeakCollection,
        TqJSWeakCollection::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSWeakMap_usize_ref_0(__args: usize) -> unique_ptr_TqJSWeakMap {
    unique_ptr_TqJSWeakMap::new_default_delete_TqJSWeakMap_0(rt::new_at(
        rt::operator_new(size_of::<TqJSWeakMap>()) as *mut TqJSWeakMap,
        TqJSWeakMap::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSWeakRef_usize_ref_0(__args: usize) -> unique_ptr_TqJSWeakRef {
    unique_ptr_TqJSWeakRef::new_default_delete_TqJSWeakRef_0(rt::new_at(
        rt::operator_new(size_of::<TqJSWeakRef>()) as *mut TqJSWeakRef,
        TqJSWeakRef::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSWeakSet_usize_ref_0(__args: usize) -> unique_ptr_TqJSWeakSet {
    unique_ptr_TqJSWeakSet::new_default_delete_TqJSWeakSet_0(rt::new_at(
        rt::operator_new(size_of::<TqJSWeakSet>()) as *mut TqJSWeakSet,
        TqJSWeakSet::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqJSWrappedFunction_usize_ref_0(__args: usize) -> unique_ptr_TqJSWrappedFunction {
    unique_ptr_TqJSWrappedFunction::new_89a8(rt::new_at(
        rt::operator_new(size_of::<TqJSWrappedFunction>()) as *mut TqJSWrappedFunction,
        TqJSWrappedFunction::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqMap_usize_ref_0(__args: usize) -> unique_ptr_TqMap {
    unique_ptr_TqMap::new_default_delete_TqMap_0(rt::new_at(
        rt::operator_new(size_of::<TqMap>()) as *mut TqMap,
        TqMap::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqMegaDomHandler_usize_ref_0(__args: usize) -> unique_ptr_TqMegaDomHandler {
    unique_ptr_TqMegaDomHandler::new_fb4b(rt::new_at(
        rt::operator_new(size_of::<TqMegaDomHandler>()) as *mut TqMegaDomHandler,
        TqMegaDomHandler::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqMicrotask_usize_ref_0(__args: usize) -> unique_ptr_TqMicrotask {
    unique_ptr_TqMicrotask::new_default_delete_TqMicrotask_0(rt::new_at(
        rt::operator_new(size_of::<TqMicrotask>()) as *mut TqMicrotask,
        TqMicrotask::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqModule_usize_ref_0(__args: usize) -> unique_ptr_TqModule {
    unique_ptr_TqModule::new_default_delete_TqModule_0(rt::new_at(
        rt::operator_new(size_of::<TqModule>()) as *mut TqModule,
        TqModule::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqModuleRequest_usize_ref_0(__args: usize) -> unique_ptr_TqModuleRequest {
    unique_ptr_TqModuleRequest::new_default_delete_TqModuleRequest_0(rt::new_at(
        rt::operator_new(size_of::<TqModuleRequest>()) as *mut TqModuleRequest,
        TqModuleRequest::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqName_usize_ref_0(__args: usize) -> unique_ptr_TqName {
    unique_ptr_TqName::new_default_delete_TqName_0(rt::new_at(
        rt::operator_new(size_of::<TqName>()) as *mut TqName,
        TqName::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_fccf(__args: usize) -> unique_ptr_TqObjectBoilerplateDescription {
    unique_ptr_TqObjectBoilerplateDescription::new_df12(rt::new_at(
        rt::operator_new(size_of::<TqObjectBoilerplateDescription>()) as *mut TqObjectBoilerplateDescription,
        TqObjectBoilerplateDescription::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqObjectTemplateInfo_usize_ref_0(__args: usize) -> unique_ptr_TqObjectTemplateInfo {
    unique_ptr_TqObjectTemplateInfo::new_d582(rt::new_at(
        rt::operator_new(size_of::<TqObjectTemplateInfo>()) as *mut TqObjectTemplateInfo,
        TqObjectTemplateInfo::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqOddball_usize_ref_0(__args: usize) -> unique_ptr_TqOddball {
    unique_ptr_TqOddball::new_default_delete_TqOddball_0(rt::new_at(
        rt::operator_new(size_of::<TqOddball>()) as *mut TqOddball,
        TqOddball::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_23b3(__args: usize) -> unique_ptr_TqOnHeapBasicBlockProfilerData {
    unique_ptr_TqOnHeapBasicBlockProfilerData::new_f035(rt::new_at(
        rt::operator_new(size_of::<TqOnHeapBasicBlockProfilerData>()) as *mut TqOnHeapBasicBlockProfilerData,
        TqOnHeapBasicBlockProfilerData::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqPreparseData_usize_ref_0(__args: usize) -> unique_ptr_TqPreparseData {
    unique_ptr_TqPreparseData::new_default_delete_TqPreparseData_0(rt::new_at(
        rt::operator_new(size_of::<TqPreparseData>()) as *mut TqPreparseData,
        TqPreparseData::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_a35b(__args: usize) -> unique_ptr_TqPrimitiveHeapObject {
    unique_ptr_TqPrimitiveHeapObject::new_cc16(rt::new_at(
        rt::operator_new(size_of::<TqPrimitiveHeapObject>()) as *mut TqPrimitiveHeapObject,
        TqPrimitiveHeapObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqPromiseCapability_usize_ref_0(__args: usize) -> unique_ptr_TqPromiseCapability {
    unique_ptr_TqPromiseCapability::new_f7a3(rt::new_at(
        rt::operator_new(size_of::<TqPromiseCapability>()) as *mut TqPromiseCapability,
        TqPromiseCapability::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_df8a(__args: usize) -> unique_ptr_TqPromiseFulfillReactionJobTask {
    unique_ptr_TqPromiseFulfillReactionJobTask::new_6dc1(rt::new_at(
        rt::operator_new(size_of::<TqPromiseFulfillReactionJobTask>()) as *mut TqPromiseFulfillReactionJobTask,
        TqPromiseFulfillReactionJobTask::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqPromiseReaction_usize_ref_0(__args: usize) -> unique_ptr_TqPromiseReaction {
    unique_ptr_TqPromiseReaction::new_7bbb(rt::new_at(
        rt::operator_new(size_of::<TqPromiseReaction>()) as *mut TqPromiseReaction,
        TqPromiseReaction::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_996a(__args: usize) -> unique_ptr_TqPromiseReactionJobTask {
    unique_ptr_TqPromiseReactionJobTask::new_1e2d(rt::new_at(
        rt::operator_new(size_of::<TqPromiseReactionJobTask>()) as *mut TqPromiseReactionJobTask,
        TqPromiseReactionJobTask::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_bc8e(__args: usize) -> unique_ptr_TqPromiseRejectReactionJobTask {
    unique_ptr_TqPromiseRejectReactionJobTask::new_e3ba(rt::new_at(
        rt::operator_new(size_of::<TqPromiseRejectReactionJobTask>()) as *mut TqPromiseRejectReactionJobTask,
        TqPromiseRejectReactionJobTask::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_e5b3(__args: usize) -> unique_ptr_TqPromiseResolveThenableJobTask {
    unique_ptr_TqPromiseResolveThenableJobTask::new_0a3a(rt::new_at(
        rt::operator_new(size_of::<TqPromiseResolveThenableJobTask>()) as *mut TqPromiseResolveThenableJobTask,
        TqPromiseResolveThenableJobTask::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqPropertyArray_usize_ref_0(__args: usize) -> unique_ptr_TqPropertyArray {
    unique_ptr_TqPropertyArray::new_default_delete_TqPropertyArray_0(rt::new_at(
        rt::operator_new(size_of::<TqPropertyArray>()) as *mut TqPropertyArray,
        TqPropertyArray::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqPropertyCell_usize_ref_0(__args: usize) -> unique_ptr_TqPropertyCell {
    unique_ptr_TqPropertyCell::new_default_delete_TqPropertyCell_0(rt::new_at(
        rt::operator_new(size_of::<TqPropertyCell>()) as *mut TqPropertyCell,
        TqPropertyCell::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_1aa4(__args: usize) -> unique_ptr_TqPropertyDescriptorObject {
    unique_ptr_TqPropertyDescriptorObject::new_069f(rt::new_at(
        rt::operator_new(size_of::<TqPropertyDescriptorObject>()) as *mut TqPropertyDescriptorObject,
        TqPropertyDescriptorObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_4d2e(__args: usize) -> unique_ptr_TqProtectedFixedArray {
    unique_ptr_TqProtectedFixedArray::new_d335(rt::new_at(
        rt::operator_new(size_of::<TqProtectedFixedArray>()) as *mut TqProtectedFixedArray,
        TqProtectedFixedArray::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_b633(__args: usize) -> unique_ptr_TqProtectedWeakFixedArray {
    unique_ptr_TqProtectedWeakFixedArray::new_411b(rt::new_at(
        rt::operator_new(size_of::<TqProtectedWeakFixedArray>()) as *mut TqProtectedWeakFixedArray,
        TqProtectedWeakFixedArray::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqPrototypeInfo_usize_ref_0(__args: usize) -> unique_ptr_TqPrototypeInfo {
    unique_ptr_TqPrototypeInfo::new_default_delete_TqPrototypeInfo_0(rt::new_at(
        rt::operator_new(size_of::<TqPrototypeInfo>()) as *mut TqPrototypeInfo,
        TqPrototypeInfo::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_13e6(__args: usize) -> unique_ptr_TqPrototypeSharedClosureInfo {
    unique_ptr_TqPrototypeSharedClosureInfo::new_dcb7(rt::new_at(
        rt::operator_new(size_of::<TqPrototypeSharedClosureInfo>()) as *mut TqPrototypeSharedClosureInfo,
        TqPrototypeSharedClosureInfo::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_8684(__args: usize) -> unique_ptr_TqRegExpBoilerplateDescription {
    unique_ptr_TqRegExpBoilerplateDescription::new_be87(rt::new_at(
        rt::operator_new(size_of::<TqRegExpBoilerplateDescription>()) as *mut TqRegExpBoilerplateDescription,
        TqRegExpBoilerplateDescription::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqRegExpData_usize_ref_0(__args: usize) -> unique_ptr_TqRegExpData {
    unique_ptr_TqRegExpData::new_default_delete_TqRegExpData_0(rt::new_at(
        rt::operator_new(size_of::<TqRegExpData>()) as *mut TqRegExpData,
        TqRegExpData::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqRegExpDataWrapper_usize_ref_0(__args: usize) -> unique_ptr_TqRegExpDataWrapper {
    unique_ptr_TqRegExpDataWrapper::new_7dc6(rt::new_at(
        rt::operator_new(size_of::<TqRegExpDataWrapper>()) as *mut TqRegExpDataWrapper,
        TqRegExpDataWrapper::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqRegExpMatchInfo_usize_ref_0(__args: usize) -> unique_ptr_TqRegExpMatchInfo {
    unique_ptr_TqRegExpMatchInfo::new_5b99(rt::new_at(
        rt::operator_new(size_of::<TqRegExpMatchInfo>()) as *mut TqRegExpMatchInfo,
        TqRegExpMatchInfo::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqScopeInfo_usize_ref_0(__args: usize) -> unique_ptr_TqScopeInfo {
    unique_ptr_TqScopeInfo::new_default_delete_TqScopeInfo_0(rt::new_at(
        rt::operator_new(size_of::<TqScopeInfo>()) as *mut TqScopeInfo,
        TqScopeInfo::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqScript_usize_ref_0(__args: usize) -> unique_ptr_TqScript {
    unique_ptr_TqScript::new_default_delete_TqScript_0(rt::new_at(
        rt::operator_new(size_of::<TqScript>()) as *mut TqScript,
        TqScript::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqScriptContextTable_usize_ref_0(__args: usize) -> unique_ptr_TqScriptContextTable {
    unique_ptr_TqScriptContextTable::new_8125(rt::new_at(
        rt::operator_new(size_of::<TqScriptContextTable>()) as *mut TqScriptContextTable,
        TqScriptContextTable::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqScriptOrModule_usize_ref_0(__args: usize) -> unique_ptr_TqScriptOrModule {
    unique_ptr_TqScriptOrModule::new_b688(rt::new_at(
        rt::operator_new(size_of::<TqScriptOrModule>()) as *mut TqScriptOrModule,
        TqScriptOrModule::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqSeqOneByteString_usize_ref_0(__args: usize) -> unique_ptr_TqSeqOneByteString {
    unique_ptr_TqSeqOneByteString::new_55fb(rt::new_at(
        rt::operator_new(size_of::<TqSeqOneByteString>()) as *mut TqSeqOneByteString,
        TqSeqOneByteString::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqSeqTwoByteString_usize_ref_0(__args: usize) -> unique_ptr_TqSeqTwoByteString {
    unique_ptr_TqSeqTwoByteString::new_8abf(rt::new_at(
        rt::operator_new(size_of::<TqSeqTwoByteString>()) as *mut TqSeqTwoByteString,
        TqSeqTwoByteString::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqSharedFunctionInfo_usize_ref_0(__args: usize) -> unique_ptr_TqSharedFunctionInfo {
    unique_ptr_TqSharedFunctionInfo::new_acea(rt::new_at(
        rt::operator_new(size_of::<TqSharedFunctionInfo>()) as *mut TqSharedFunctionInfo,
        TqSharedFunctionInfo::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_18cb(__args: usize) -> unique_ptr_TqSharedFunctionInfoWrapper {
    unique_ptr_TqSharedFunctionInfoWrapper::new_804a(rt::new_at(
        rt::operator_new(size_of::<TqSharedFunctionInfoWrapper>()) as *mut TqSharedFunctionInfoWrapper,
        TqSharedFunctionInfoWrapper::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqSlicedString_usize_ref_0(__args: usize) -> unique_ptr_TqSlicedString {
    unique_ptr_TqSlicedString::new_default_delete_TqSlicedString_0(rt::new_at(
        rt::operator_new(size_of::<TqSlicedString>()) as *mut TqSlicedString,
        TqSlicedString::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_c29c(__args: usize) -> unique_ptr_TqSloppyArgumentsElements {
    unique_ptr_TqSloppyArgumentsElements::new_f9b8(rt::new_at(
        rt::operator_new(size_of::<TqSloppyArgumentsElements>()) as *mut TqSloppyArgumentsElements,
        TqSloppyArgumentsElements::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_95a2(__args: usize) -> unique_ptr_TqSmallOrderedHashMap {
    unique_ptr_TqSmallOrderedHashMap::new_bcd3(rt::new_at(
        rt::operator_new(size_of::<TqSmallOrderedHashMap>()) as *mut TqSmallOrderedHashMap,
        TqSmallOrderedHashMap::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_6d71(__args: usize) -> unique_ptr_TqSmallOrderedHashSet {
    unique_ptr_TqSmallOrderedHashSet::new_c484(rt::new_at(
        rt::operator_new(size_of::<TqSmallOrderedHashSet>()) as *mut TqSmallOrderedHashSet,
        TqSmallOrderedHashSet::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_af95(__args: usize) -> unique_ptr_TqSmallOrderedHashTable {
    unique_ptr_TqSmallOrderedHashTable::new_a327(rt::new_at(
        rt::operator_new(size_of::<TqSmallOrderedHashTable>()) as *mut TqSmallOrderedHashTable,
        TqSmallOrderedHashTable::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_1c89(__args: usize) -> unique_ptr_TqSmallOrderedNameDictionary {
    unique_ptr_TqSmallOrderedNameDictionary::new_6bb9(rt::new_at(
        rt::operator_new(size_of::<TqSmallOrderedNameDictionary>()) as *mut TqSmallOrderedNameDictionary,
        TqSmallOrderedNameDictionary::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqSortState_usize_ref_0(__args: usize) -> unique_ptr_TqSortState {
    unique_ptr_TqSortState::new_default_delete_TqSortState_0(rt::new_at(
        rt::operator_new(size_of::<TqSortState>()) as *mut TqSortState,
        TqSortState::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqSourceTextModule_usize_ref_0(__args: usize) -> unique_ptr_TqSourceTextModule {
    unique_ptr_TqSourceTextModule::new_5ee6(rt::new_at(
        rt::operator_new(size_of::<TqSourceTextModule>()) as *mut TqSourceTextModule,
        TqSourceTextModule::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_40c2(__args: usize) -> unique_ptr_TqSourceTextModuleInfoEntry {
    unique_ptr_TqSourceTextModuleInfoEntry::new_1283(rt::new_at(
        rt::operator_new(size_of::<TqSourceTextModuleInfoEntry>()) as *mut TqSourceTextModuleInfoEntry,
        TqSourceTextModuleInfoEntry::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqStackFrameInfo_usize_ref_0(__args: usize) -> unique_ptr_TqStackFrameInfo {
    unique_ptr_TqStackFrameInfo::new_3840(rt::new_at(
        rt::operator_new(size_of::<TqStackFrameInfo>()) as *mut TqStackFrameInfo,
        TqStackFrameInfo::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqStackTraceInfo_usize_ref_0(__args: usize) -> unique_ptr_TqStackTraceInfo {
    unique_ptr_TqStackTraceInfo::new_2155(rt::new_at(
        rt::operator_new(size_of::<TqStackTraceInfo>()) as *mut TqStackTraceInfo,
        TqStackTraceInfo::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqString_usize_ref_0(__args: usize) -> unique_ptr_TqString {
    unique_ptr_TqString::new_default_delete_TqString_0(rt::new_at(
        rt::operator_new(size_of::<TqString>()) as *mut TqString,
        TqString::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqStruct_usize_ref_0(__args: usize) -> unique_ptr_TqStruct {
    unique_ptr_TqStruct::new_default_delete_TqStruct_0(rt::new_at(
        rt::operator_new(size_of::<TqStruct>()) as *mut TqStruct,
        TqStruct::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_3ce3(__args: usize) -> unique_ptr_TqSwissNameDictionary {
    unique_ptr_TqSwissNameDictionary::new_eccd(rt::new_at(
        rt::operator_new(size_of::<TqSwissNameDictionary>()) as *mut TqSwissNameDictionary,
        TqSwissNameDictionary::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqSymbol_usize_ref_0(__args: usize) -> unique_ptr_TqSymbol {
    unique_ptr_TqSymbol::new_default_delete_TqSymbol_0(rt::new_at(
        rt::operator_new(size_of::<TqSymbol>()) as *mut TqSymbol,
        TqSymbol::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqSyntheticModule_usize_ref_0(__args: usize) -> unique_ptr_TqSyntheticModule {
    unique_ptr_TqSyntheticModule::new_9095(rt::new_at(
        rt::operator_new(size_of::<TqSyntheticModule>()) as *mut TqSyntheticModule,
        TqSyntheticModule::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqTemplateInfo_usize_ref_0(__args: usize) -> unique_ptr_TqTemplateInfo {
    unique_ptr_TqTemplateInfo::new_default_delete_TqTemplateInfo_0(rt::new_at(
        rt::operator_new(size_of::<TqTemplateInfo>()) as *mut TqTemplateInfo,
        TqTemplateInfo::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_779c(__args: usize) -> unique_ptr_TqTemplateInfoWithProperties {
    unique_ptr_TqTemplateInfoWithProperties::new_242d(rt::new_at(
        rt::operator_new(size_of::<TqTemplateInfoWithProperties>()) as *mut TqTemplateInfoWithProperties,
        TqTemplateInfoWithProperties::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_09aa(__args: usize) -> unique_ptr_TqTemplateObjectDescription {
    unique_ptr_TqTemplateObjectDescription::new_9ab7(rt::new_at(
        rt::operator_new(size_of::<TqTemplateObjectDescription>()) as *mut TqTemplateObjectDescription,
        TqTemplateObjectDescription::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqThinString_usize_ref_0(__args: usize) -> unique_ptr_TqThinString {
    unique_ptr_TqThinString::new_default_delete_TqThinString_0(rt::new_at(
        rt::operator_new(size_of::<TqThinString>()) as *mut TqThinString,
        TqThinString::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqTrustedByteArray_usize_ref_0(__args: usize) -> unique_ptr_TqTrustedByteArray {
    unique_ptr_TqTrustedByteArray::new_9283(rt::new_at(
        rt::operator_new(size_of::<TqTrustedByteArray>()) as *mut TqTrustedByteArray,
        TqTrustedByteArray::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqTrustedFixedArray_usize_ref_0(__args: usize) -> unique_ptr_TqTrustedFixedArray {
    unique_ptr_TqTrustedFixedArray::new_cf95(rt::new_at(
        rt::operator_new(size_of::<TqTrustedFixedArray>()) as *mut TqTrustedFixedArray,
        TqTrustedFixedArray::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_c54a(__args: usize) -> unique_ptr_TqTrustedFixedArrayBase {
    unique_ptr_TqTrustedFixedArrayBase::new_62e6(rt::new_at(
        rt::operator_new(size_of::<TqTrustedFixedArrayBase>()) as *mut TqTrustedFixedArrayBase,
        TqTrustedFixedArrayBase::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqTrustedForeign_usize_ref_0(__args: usize) -> unique_ptr_TqTrustedForeign {
    unique_ptr_TqTrustedForeign::new_f9cc(rt::new_at(
        rt::operator_new(size_of::<TqTrustedForeign>()) as *mut TqTrustedForeign,
        TqTrustedForeign::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqTrustedObject_usize_ref_0(__args: usize) -> unique_ptr_TqTrustedObject {
    unique_ptr_TqTrustedObject::new_default_delete_TqTrustedObject_0(rt::new_at(
        rt::operator_new(size_of::<TqTrustedObject>()) as *mut TqTrustedObject,
        TqTrustedObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_ce3e(__args: usize) -> unique_ptr_TqTrustedWeakFixedArray {
    unique_ptr_TqTrustedWeakFixedArray::new_46ed(rt::new_at(
        rt::operator_new(size_of::<TqTrustedWeakFixedArray>()) as *mut TqTrustedWeakFixedArray,
        TqTrustedWeakFixedArray::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqTurbofanBitsetType_usize_ref_0(__args: usize) -> unique_ptr_TqTurbofanBitsetType {
    unique_ptr_TqTurbofanBitsetType::new_7862(rt::new_at(
        rt::operator_new(size_of::<TqTurbofanBitsetType>()) as *mut TqTurbofanBitsetType,
        TqTurbofanBitsetType::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_8ed0(__args: usize) -> unique_ptr_TqTurbofanHeapConstantType {
    unique_ptr_TqTurbofanHeapConstantType::new_61c5(rt::new_at(
        rt::operator_new(size_of::<TqTurbofanHeapConstantType>()) as *mut TqTurbofanHeapConstantType,
        TqTurbofanHeapConstantType::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_9f35(__args: usize) -> unique_ptr_cfa2 {
    unique_ptr_cfa2::new_5f63(rt::new_at(
        rt::operator_new(size_of::<TqTurbofanOtherNumberConstantType>()) as *mut TqTurbofanOtherNumberConstantType,
        TqTurbofanOtherNumberConstantType::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqTurbofanRangeType_usize_ref_0(__args: usize) -> unique_ptr_TqTurbofanRangeType {
    unique_ptr_TqTurbofanRangeType::new_c3e0(rt::new_at(
        rt::operator_new(size_of::<TqTurbofanRangeType>()) as *mut TqTurbofanRangeType,
        TqTurbofanRangeType::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqTurbofanType_usize_ref_0(__args: usize) -> unique_ptr_TqTurbofanType {
    unique_ptr_TqTurbofanType::new_default_delete_TqTurbofanType_0(rt::new_at(
        rt::operator_new(size_of::<TqTurbofanType>()) as *mut TqTurbofanType,
        TqTurbofanType::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqTurbofanUnionType_usize_ref_0(__args: usize) -> unique_ptr_TqTurbofanUnionType {
    unique_ptr_TqTurbofanUnionType::new_3970(rt::new_at(
        rt::operator_new(size_of::<TqTurbofanUnionType>()) as *mut TqTurbofanUnionType,
        TqTurbofanUnionType::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_aa36(__args: usize) -> unique_ptr_TqTurboshaftFloat64RangeType {
    unique_ptr_TqTurboshaftFloat64RangeType::new_8708(rt::new_at(
        rt::operator_new(size_of::<TqTurboshaftFloat64RangeType>()) as *mut TqTurboshaftFloat64RangeType,
        TqTurboshaftFloat64RangeType::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_b8cc(__args: usize) -> unique_ptr_TqTurboshaftFloat64SetType {
    unique_ptr_TqTurboshaftFloat64SetType::new_de8d(rt::new_at(
        rt::operator_new(size_of::<TqTurboshaftFloat64SetType>()) as *mut TqTurboshaftFloat64SetType,
        TqTurboshaftFloat64SetType::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_6a0f(__args: usize) -> unique_ptr_TqTurboshaftFloat64Type {
    unique_ptr_TqTurboshaftFloat64Type::new_c030(rt::new_at(
        rt::operator_new(size_of::<TqTurboshaftFloat64Type>()) as *mut TqTurboshaftFloat64Type,
        TqTurboshaftFloat64Type::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqTurboshaftType_usize_ref_0(__args: usize) -> unique_ptr_TqTurboshaftType {
    unique_ptr_TqTurboshaftType::new_22ca(rt::new_at(
        rt::operator_new(size_of::<TqTurboshaftType>()) as *mut TqTurboshaftType,
        TqTurboshaftType::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_64b7(__args: usize) -> unique_ptr_TqTurboshaftWord32RangeType {
    unique_ptr_TqTurboshaftWord32RangeType::new_f9bc(rt::new_at(
        rt::operator_new(size_of::<TqTurboshaftWord32RangeType>()) as *mut TqTurboshaftWord32RangeType,
        TqTurboshaftWord32RangeType::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_1cef(__args: usize) -> unique_ptr_TqTurboshaftWord32SetType {
    unique_ptr_TqTurboshaftWord32SetType::new_f403(rt::new_at(
        rt::operator_new(size_of::<TqTurboshaftWord32SetType>()) as *mut TqTurboshaftWord32SetType,
        TqTurboshaftWord32SetType::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_be3f(__args: usize) -> unique_ptr_TqTurboshaftWord32Type {
    unique_ptr_TqTurboshaftWord32Type::new_5c19(rt::new_at(
        rt::operator_new(size_of::<TqTurboshaftWord32Type>()) as *mut TqTurboshaftWord32Type,
        TqTurboshaftWord32Type::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_e504(__args: usize) -> unique_ptr_TqTurboshaftWord64RangeType {
    unique_ptr_TqTurboshaftWord64RangeType::new_832c(rt::new_at(
        rt::operator_new(size_of::<TqTurboshaftWord64RangeType>()) as *mut TqTurboshaftWord64RangeType,
        TqTurboshaftWord64RangeType::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_1d10(__args: usize) -> unique_ptr_TqTurboshaftWord64SetType {
    unique_ptr_TqTurboshaftWord64SetType::new_ea87(rt::new_at(
        rt::operator_new(size_of::<TqTurboshaftWord64SetType>()) as *mut TqTurboshaftWord64SetType,
        TqTurboshaftWord64SetType::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_f3b8(__args: usize) -> unique_ptr_TqTurboshaftWord64Type {
    unique_ptr_TqTurboshaftWord64Type::new_6fcb(rt::new_at(
        rt::operator_new(size_of::<TqTurboshaftWord64Type>()) as *mut TqTurboshaftWord64Type,
        TqTurboshaftWord64Type::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqUncompiledData_usize_ref_0(__args: usize) -> unique_ptr_TqUncompiledData {
    unique_ptr_TqUncompiledData::new_3051(rt::new_at(
        rt::operator_new(size_of::<TqUncompiledData>()) as *mut TqUncompiledData,
        TqUncompiledData::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_abd4(__args: usize) -> unique_ptr_TqUncompiledDataWithPreparseData {
    unique_ptr_TqUncompiledDataWithPreparseData::new_8838(rt::new_at(
        rt::operator_new(size_of::<TqUncompiledDataWithPreparseData>()) as *mut TqUncompiledDataWithPreparseData,
        TqUncompiledDataWithPreparseData::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_2f70(__args: usize) -> unique_ptr_b927 {
    unique_ptr_b927::new_27d2(rt::new_at(
        rt::operator_new(size_of::<TqUncompiledDataWithPreparseDataAndJob>())
            as *mut TqUncompiledDataWithPreparseDataAndJob,
        TqUncompiledDataWithPreparseDataAndJob::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_3d66(__args: usize) -> unique_ptr_5d6f {
    unique_ptr_5d6f::new_2893(rt::new_at(
        rt::operator_new(size_of::<TqUncompiledDataWithoutPreparseData>()) as *mut TqUncompiledDataWithoutPreparseData,
        TqUncompiledDataWithoutPreparseData::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_c60a(__args: usize) -> unique_ptr_0e67 {
    unique_ptr_0e67::new_8a66(rt::new_at(
        rt::operator_new(size_of::<TqUncompiledDataWithoutPreparseDataWithJob>())
            as *mut TqUncompiledDataWithoutPreparseDataWithJob,
        TqUncompiledDataWithoutPreparseDataWithJob::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_467f(__args: usize) -> unique_ptr_TqUninitializedHeapNumber {
    unique_ptr_TqUninitializedHeapNumber::new_763b(rt::new_at(
        rt::operator_new(size_of::<TqUninitializedHeapNumber>()) as *mut TqUninitializedHeapNumber,
        TqUninitializedHeapNumber::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqWasmArray_usize_ref_0(__args: usize) -> unique_ptr_TqWasmArray {
    unique_ptr_TqWasmArray::new_default_delete_TqWasmArray_0(rt::new_at(
        rt::operator_new(size_of::<TqWasmArray>()) as *mut TqWasmArray,
        TqWasmArray::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_dba6(__args: usize) -> unique_ptr_TqWasmCapiFunctionData {
    unique_ptr_TqWasmCapiFunctionData::new_77d6(rt::new_at(
        rt::operator_new(size_of::<TqWasmCapiFunctionData>()) as *mut TqWasmCapiFunctionData,
        TqWasmCapiFunctionData::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_d245(__args: usize) -> unique_ptr_TqWasmContinuationObject {
    unique_ptr_TqWasmContinuationObject::new_137b(rt::new_at(
        rt::operator_new(size_of::<TqWasmContinuationObject>()) as *mut TqWasmContinuationObject,
        TqWasmContinuationObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqWasmCustomMap_usize_ref_0(__args: usize) -> unique_ptr_TqWasmCustomMap {
    unique_ptr_TqWasmCustomMap::new_default_delete_TqWasmCustomMap_0(rt::new_at(
        rt::operator_new(size_of::<TqWasmCustomMap>()) as *mut TqWasmCustomMap,
        TqWasmCustomMap::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_095a(__args: usize) -> unique_ptr_TqWasmCustomMapWrapper {
    unique_ptr_TqWasmCustomMapWrapper::new_492f(rt::new_at(
        rt::operator_new(size_of::<TqWasmCustomMapWrapper>()) as *mut TqWasmCustomMapWrapper,
        TqWasmCustomMapWrapper::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqWasmExceptionTag_usize_ref_0(__args: usize) -> unique_ptr_TqWasmExceptionTag {
    unique_ptr_TqWasmExceptionTag::new_9baa(rt::new_at(
        rt::operator_new(size_of::<TqWasmExceptionTag>()) as *mut TqWasmExceptionTag,
        TqWasmExceptionTag::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_ecf2(__args: usize) -> unique_ptr_TqWasmExportedFunctionData {
    unique_ptr_TqWasmExportedFunctionData::new_1206(rt::new_at(
        rt::operator_new(size_of::<TqWasmExportedFunctionData>()) as *mut TqWasmExportedFunctionData,
        TqWasmExportedFunctionData::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_58f8(__args: usize) -> unique_ptr_TqWasmFastApiCallData {
    unique_ptr_TqWasmFastApiCallData::new_3717(rt::new_at(
        rt::operator_new(size_of::<TqWasmFastApiCallData>()) as *mut TqWasmFastApiCallData,
        TqWasmFastApiCallData::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqWasmFuncRef_usize_ref_0(__args: usize) -> unique_ptr_TqWasmFuncRef {
    unique_ptr_TqWasmFuncRef::new_default_delete_TqWasmFuncRef_0(rt::new_at(
        rt::operator_new(size_of::<TqWasmFuncRef>()) as *mut TqWasmFuncRef,
        TqWasmFuncRef::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqWasmFunctionData_usize_ref_0(__args: usize) -> unique_ptr_TqWasmFunctionData {
    unique_ptr_TqWasmFunctionData::new_7a8c(rt::new_at(
        rt::operator_new(size_of::<TqWasmFunctionData>()) as *mut TqWasmFunctionData,
        TqWasmFunctionData::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqWasmGlobalObject_usize_ref_0(__args: usize) -> unique_ptr_TqWasmGlobalObject {
    unique_ptr_TqWasmGlobalObject::new_a9e3(rt::new_at(
        rt::operator_new(size_of::<TqWasmGlobalObject>()) as *mut TqWasmGlobalObject,
        TqWasmGlobalObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqWasmImportData_usize_ref_0(__args: usize) -> unique_ptr_TqWasmImportData {
    unique_ptr_TqWasmImportData::new_a818(rt::new_at(
        rt::operator_new(size_of::<TqWasmImportData>()) as *mut TqWasmImportData,
        TqWasmImportData::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqWasmInstanceObject_usize_ref_0(__args: usize) -> unique_ptr_TqWasmInstanceObject {
    unique_ptr_TqWasmInstanceObject::new_1150(rt::new_at(
        rt::operator_new(size_of::<TqWasmInstanceObject>()) as *mut TqWasmInstanceObject,
        TqWasmInstanceObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_5656(__args: usize) -> unique_ptr_TqWasmInternalFunction {
    unique_ptr_TqWasmInternalFunction::new_570f(rt::new_at(
        rt::operator_new(size_of::<TqWasmInternalFunction>()) as *mut TqWasmInternalFunction,
        TqWasmInternalFunction::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqWasmMemoryObject_usize_ref_0(__args: usize) -> unique_ptr_TqWasmMemoryObject {
    unique_ptr_TqWasmMemoryObject::new_4b60(rt::new_at(
        rt::operator_new(size_of::<TqWasmMemoryObject>()) as *mut TqWasmMemoryObject,
        TqWasmMemoryObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqWasmModuleObject_usize_ref_0(__args: usize) -> unique_ptr_TqWasmModuleObject {
    unique_ptr_TqWasmModuleObject::new_a3c7(rt::new_at(
        rt::operator_new(size_of::<TqWasmModuleObject>()) as *mut TqWasmModuleObject,
        TqWasmModuleObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqWasmObject_usize_ref_0(__args: usize) -> unique_ptr_TqWasmObject {
    unique_ptr_TqWasmObject::new_default_delete_TqWasmObject_0(rt::new_at(
        rt::operator_new(size_of::<TqWasmObject>()) as *mut TqWasmObject,
        TqWasmObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqWasmResumeData_usize_ref_0(__args: usize) -> unique_ptr_TqWasmResumeData {
    unique_ptr_TqWasmResumeData::new_2180(rt::new_at(
        rt::operator_new(size_of::<TqWasmResumeData>()) as *mut TqWasmResumeData,
        TqWasmResumeData::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqWasmStackObject_usize_ref_0(__args: usize) -> unique_ptr_TqWasmStackObject {
    unique_ptr_TqWasmStackObject::new_6ae7(rt::new_at(
        rt::operator_new(size_of::<TqWasmStackObject>()) as *mut TqWasmStackObject,
        TqWasmStackObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqWasmStringViewIter_usize_ref_0(__args: usize) -> unique_ptr_TqWasmStringViewIter {
    unique_ptr_TqWasmStringViewIter::new_728e(rt::new_at(
        rt::operator_new(size_of::<TqWasmStringViewIter>()) as *mut TqWasmStringViewIter,
        TqWasmStringViewIter::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqWasmStruct_usize_ref_0(__args: usize) -> unique_ptr_TqWasmStruct {
    unique_ptr_TqWasmStruct::new_default_delete_TqWasmStruct_0(rt::new_at(
        rt::operator_new(size_of::<TqWasmStruct>()) as *mut TqWasmStruct,
        TqWasmStruct::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_d67c(__args: usize) -> unique_ptr_TqWasmSuspenderObject {
    unique_ptr_TqWasmSuspenderObject::new_8d72(rt::new_at(
        rt::operator_new(size_of::<TqWasmSuspenderObject>()) as *mut TqWasmSuspenderObject,
        TqWasmSuspenderObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_a753(__args: usize) -> unique_ptr_TqWasmSuspendingObject {
    unique_ptr_TqWasmSuspendingObject::new_b1ac(rt::new_at(
        rt::operator_new(size_of::<TqWasmSuspendingObject>()) as *mut TqWasmSuspendingObject,
        TqWasmSuspendingObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqWasmTableObject_usize_ref_0(__args: usize) -> unique_ptr_TqWasmTableObject {
    unique_ptr_TqWasmTableObject::new_c046(rt::new_at(
        rt::operator_new(size_of::<TqWasmTableObject>()) as *mut TqWasmTableObject,
        TqWasmTableObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqWasmTagObject_usize_ref_0(__args: usize) -> unique_ptr_TqWasmTagObject {
    unique_ptr_TqWasmTagObject::new_default_delete_TqWasmTagObject_0(rt::new_at(
        rt::operator_new(size_of::<TqWasmTagObject>()) as *mut TqWasmTagObject,
        TqWasmTagObject::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqWasmTypeInfo_usize_ref_0(__args: usize) -> unique_ptr_TqWasmTypeInfo {
    unique_ptr_TqWasmTypeInfo::new_default_delete_TqWasmTypeInfo_0(rt::new_at(
        rt::operator_new(size_of::<TqWasmTypeInfo>()) as *mut TqWasmTypeInfo,
        TqWasmTypeInfo::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqWeakArrayList_usize_ref_0(__args: usize) -> unique_ptr_TqWeakArrayList {
    unique_ptr_TqWeakArrayList::new_default_delete_TqWeakArrayList_0(rt::new_at(
        rt::operator_new(size_of::<TqWeakArrayList>()) as *mut TqWeakArrayList,
        TqWeakArrayList::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqWeakCell_usize_ref_0(__args: usize) -> unique_ptr_TqWeakCell {
    unique_ptr_TqWeakCell::new_default_delete_TqWeakCell_0(rt::new_at(
        rt::operator_new(size_of::<TqWeakCell>()) as *mut TqWeakCell,
        TqWeakCell::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_TqWeakFixedArray_usize_ref_0(__args: usize) -> unique_ptr_TqWeakFixedArray {
    unique_ptr_TqWeakFixedArray::new_729b(rt::new_at(
        rt::operator_new(size_of::<TqWeakFixedArray>()) as *mut TqWeakFixedArray,
        TqWeakFixedArray::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_751f(__args: usize) -> unique_ptr_TqWeakHomomorphicFixedArray {
    unique_ptr_TqWeakHomomorphicFixedArray::new_2cca(rt::new_at(
        rt::operator_new(size_of::<TqWeakHomomorphicFixedArray>()) as *mut TqWeakHomomorphicFixedArray,
        TqWeakHomomorphicFixedArray::new(__args),
    ))
}
