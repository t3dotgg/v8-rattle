// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/unique_ptr.h

use std::marker::PhantomData;
use crate::gen_::torque_generated::class_debug_readers::{
    TqAccessCheckInfo, TqAccessorInfo, TqAliasedArgumentsEntry, TqArrayBoilerplateDescription, TqArrayList,
    TqAsyncGeneratorRequest, TqAsyncResumeTask, TqAtomRegExpData, TqBreakPoint, TqBreakPointInfo, TqByteArray,
    TqBytecodeArray, TqBytecodeWrapper, TqCallSiteInfo, TqCallableTask, TqCallbackTask, TqCell, TqClassBoilerplate,
    TqClosureFeedbackCellArray, TqConsString, TqContext, TqContextCell, TqCoverageInfo, TqCppGCManagedBase,
    TqCppHeapExternalObject, TqDataHandler, TqDebugInfo, TqDebugScriptScopeInfo, TqDescriptorArray,
    TqDictionaryTemplateInfo, TqEmbedderDataArray, TqEnumCache, TqErrorStackData, TqExposedTrustedObject,
    TqExternalOneByteString, TqExternalTwoByteString, TqFeedbackCell, TqFeedbackMetadata, TqFeedbackVector,
    TqFixedArray, TqFixedArrayBase, TqFixedDoubleArray, TqForInEnumeratorHolder, TqForeign, TqFunctionTemplateInfo,
    TqFunctionTemplateRareData, TqHeapNumber, TqHeapObject, TqInterceptorInfo, TqInterpreterData, TqIrRegExpData,
    TqJSAPIObjectWithEmbedderSlots, TqJSArgumentsObject, TqJSArray, TqJSArrayBuffer, TqJSArrayBufferView,
    TqJSArrayIterator, TqJSAsyncDisposableStack, TqJSAsyncFromSyncIterator, TqJSAsyncFunctionObject,
    TqJSAsyncGeneratorObject, TqJSBoundFunction, TqJSCollator, TqJSCollection, TqJSCollectionIterator,
    TqJSCustomElementsObject, TqJSDataView, TqJSDataViewOrRabGsabDataView, TqJSDate, TqJSDateTimeFormat,
    TqJSDeferredModuleNamespace, TqJSDetachedTypedArray, TqJSDisplayNames, TqJSDisposableStackBase, TqJSDurationFormat,
    TqJSExternalObject, TqJSFinalizationRegistry, TqJSFunction, TqJSFunctionOrBoundFunctionOrWrappedFunction,
    TqJSFunctionWithPrototype, TqJSFunctionWithoutPrototype, TqJSGeneratorObject, TqJSGlobalObject, TqJSGlobalProxy,
    TqJSIteratorConcatHelper, TqJSIteratorDropHelper, TqJSIteratorFilterHelper, TqJSIteratorFlatMapHelper,
    TqJSIteratorHelper, TqJSIteratorHelperSimple, TqJSIteratorMapHelper, TqJSIteratorTakeHelper, TqJSIteratorZipHelper,
    TqJSIteratorZipKeyedHelper, TqJSListFormat, TqJSLocale, TqJSMap, TqJSMapIterator, TqJSMessageObject,
    TqJSModuleNamespace, TqJSNumberFormat, TqJSObject, TqJSObjectWithEmbedderSlots, TqJSPluralRules,
    TqJSPrimitiveWrapper, TqJSPromise, TqJSProxy, TqJSRabGsabDataView, TqJSRawJson, TqJSReceiver, TqJSRegExp,
    TqJSRegExpStringIterator, TqJSRelativeTimeFormat, TqJSSegmentIterator, TqJSSegmenter, TqJSSegments, TqJSSet,
    TqJSSetIterator, TqJSShadowRealm, TqJSSpecialObject, TqJSStringIterator, TqJSSyncDisposableStack,
    TqJSTemporalDuration, TqJSTemporalInstant, TqJSTemporalPlainDate, TqJSTemporalPlainDateTime,
    TqJSTemporalPlainMonthDay, TqJSTemporalPlainTime, TqJSTemporalPlainYearMonth, TqJSTemporalZonedDateTime,
    TqJSTypedArray, TqJSV8BreakIterator, TqJSValidIteratorWrapper, TqJSWeakCollection, TqJSWeakMap, TqJSWeakRef,
    TqJSWeakSet, TqJSWrappedFunction, TqMap, TqMegaDomHandler, TqMicrotask, TqModule, TqModuleRequest, TqName,
    TqObjectBoilerplateDescription, TqObjectTemplateInfo, TqOddball, TqOnHeapBasicBlockProfilerData, TqPreparseData,
    TqPrimitiveHeapObject, TqPromiseCapability, TqPromiseFulfillReactionJobTask, TqPromiseReaction,
    TqPromiseReactionJobTask, TqPromiseRejectReactionJobTask, TqPromiseResolveThenableJobTask, TqPropertyArray,
    TqPropertyCell, TqPropertyDescriptorObject, TqProtectedFixedArray, TqProtectedWeakFixedArray, TqPrototypeInfo,
    TqPrototypeSharedClosureInfo, TqRegExpBoilerplateDescription, TqRegExpData, TqRegExpDataWrapper, TqRegExpMatchInfo,
    TqScopeInfo, TqScript, TqScriptContextTable, TqScriptOrModule, TqSeqOneByteString, TqSeqTwoByteString,
    TqSharedFunctionInfo, TqSharedFunctionInfoWrapper, TqSlicedString, TqSloppyArgumentsElements,
    TqSmallOrderedHashMap, TqSmallOrderedHashSet, TqSmallOrderedHashTable, TqSmallOrderedNameDictionary, TqSortState,
    TqSourceTextModule, TqSourceTextModuleInfoEntry, TqStackFrameInfo, TqStackTraceInfo, TqString, TqStruct,
    TqSwissNameDictionary, TqSymbol, TqSyntheticModule, TqTemplateInfo, TqTemplateInfoWithProperties,
    TqTemplateObjectDescription, TqThinString, TqTrustedByteArray, TqTrustedFixedArray, TqTrustedFixedArrayBase,
    TqTrustedForeign, TqTrustedObject, TqTrustedWeakFixedArray, TqTurbofanBitsetType, TqTurbofanHeapConstantType,
    TqTurbofanOtherNumberConstantType, TqTurbofanRangeType, TqTurbofanType, TqTurbofanUnionType,
    TqTurboshaftFloat64RangeType, TqTurboshaftFloat64SetType, TqTurboshaftFloat64Type, TqTurboshaftType,
    TqTurboshaftWord32RangeType, TqTurboshaftWord32SetType, TqTurboshaftWord32Type, TqTurboshaftWord64RangeType,
    TqTurboshaftWord64SetType, TqTurboshaftWord64Type, TqUncompiledData, TqUncompiledDataWithPreparseData,
    TqUncompiledDataWithPreparseDataAndJob, TqUncompiledDataWithoutPreparseData,
    TqUncompiledDataWithoutPreparseDataWithJob, TqUninitializedHeapNumber, TqWasmArray, TqWasmCapiFunctionData,
    TqWasmContinuationObject, TqWasmCustomMap, TqWasmCustomMapWrapper, TqWasmExceptionTag, TqWasmExportedFunctionData,
    TqWasmFastApiCallData, TqWasmFuncRef, TqWasmFunctionData, TqWasmGlobalObject, TqWasmImportData,
    TqWasmInstanceObject, TqWasmInternalFunction, TqWasmMemoryObject, TqWasmModuleObject, TqWasmObject,
    TqWasmResumeData, TqWasmStackObject, TqWasmStringViewIter, TqWasmStruct, TqWasmSuspenderObject,
    TqWasmSuspendingObject, TqWasmTableObject, TqWasmTagObject, TqWasmTypeInfo, TqWeakArrayList, TqWeakCell,
    TqWeakFixedArray, TqWeakHomomorphicFixedArray,
};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::lib::vector::{VectorObjectProperty, VectorStructProperty, vector};
use crate::tools::debug_helper::debug_helper::{PropertyKind, TypeCheckResult};
use crate::tools::debug_helper::debug_helper_internal::{
    ObjectPropertiesResult, ObjectProperty, StackFrameResult, StructProperty, TqObject,
};
use crate::tools::debug_helper::get_object_properties::TypedObject;
use rt::{Place as _, Ptr, Text as _};

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at(__loc: Ptr<TypedObject>) { __loc.destroy(); }

impl default_delete<ObjectPropertiesResult> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ObjectPropertiesResult>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<ObjectProperty> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<ObjectProperty>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<StackFrameResult> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<StackFrameResult>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<StructProperty> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<StructProperty>) {
        if !__ptr.is_null() {
            __ptr.destroy();
            rt::operator_delete(__ptr.cast::<rt::c_void>());
        }
    }
}

impl default_delete<TqAccessCheckInfo> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqAccessCheckInfo>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqAccessorInfo> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqAccessorInfo>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqAliasedArgumentsEntry> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqAliasedArgumentsEntry>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqArrayBoilerplateDescription> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqArrayBoilerplateDescription>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqArrayList> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqArrayList>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqAsyncGeneratorRequest> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqAsyncGeneratorRequest>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqAsyncResumeTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqAsyncResumeTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqAtomRegExpData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqAtomRegExpData>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqBreakPoint> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqBreakPoint>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqBreakPointInfo> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqBreakPointInfo>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqByteArray> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqByteArray>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqBytecodeArray> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqBytecodeArray>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqBytecodeWrapper> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqBytecodeWrapper>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqCallSiteInfo> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqCallSiteInfo>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqCallableTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqCallableTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqCallbackTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqCallbackTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqCell> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqCell>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqClassBoilerplate> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqClassBoilerplate>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqClosureFeedbackCellArray> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqClosureFeedbackCellArray>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqConsString> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqConsString>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqContext> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqContext>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqContextCell> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqContextCell>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqCoverageInfo> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqCoverageInfo>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqCppGCManagedBase> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqCppGCManagedBase>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqCppHeapExternalObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqCppHeapExternalObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqDataHandler> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqDataHandler>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqDebugInfo> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqDebugInfo>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqDebugScriptScopeInfo> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqDebugScriptScopeInfo>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqDescriptorArray> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqDescriptorArray>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqDictionaryTemplateInfo> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqDictionaryTemplateInfo>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqEmbedderDataArray> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqEmbedderDataArray>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqEnumCache> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqEnumCache>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqErrorStackData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqErrorStackData>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqExposedTrustedObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqExposedTrustedObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqExternalOneByteString> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqExternalOneByteString>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqExternalTwoByteString> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqExternalTwoByteString>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqFeedbackCell> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqFeedbackCell>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqFeedbackMetadata> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqFeedbackMetadata>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqFeedbackVector> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqFeedbackVector>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqFixedArray> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqFixedArray>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqFixedArrayBase> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqFixedArrayBase>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqFixedDoubleArray> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqFixedDoubleArray>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqForInEnumeratorHolder> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqForInEnumeratorHolder>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqForeign> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqForeign>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqFunctionTemplateInfo> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqFunctionTemplateInfo>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqFunctionTemplateRareData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqFunctionTemplateRareData>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqHeapNumber> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqHeapNumber>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqHeapObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqHeapObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqInterceptorInfo> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqInterceptorInfo>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqInterpreterData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqInterpreterData>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqIrRegExpData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqIrRegExpData>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSAPIObjectWithEmbedderSlots> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSAPIObjectWithEmbedderSlots>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSArgumentsObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSArgumentsObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSArray> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSArray>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSArrayBuffer> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSArrayBuffer>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSArrayBufferView> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSArrayBufferView>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSArrayIterator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSArrayIterator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSAsyncDisposableStack> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSAsyncDisposableStack>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSAsyncFromSyncIterator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSAsyncFromSyncIterator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSAsyncFunctionObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSAsyncFunctionObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSAsyncGeneratorObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSAsyncGeneratorObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSBoundFunction> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSBoundFunction>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSCollator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSCollator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSCollection> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSCollection>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSCollectionIterator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSCollectionIterator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSCustomElementsObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSCustomElementsObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSDataView> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSDataView>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSDataViewOrRabGsabDataView> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSDataViewOrRabGsabDataView>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSDate> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSDate>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSDateTimeFormat> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSDateTimeFormat>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSDeferredModuleNamespace> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSDeferredModuleNamespace>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSDetachedTypedArray> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSDetachedTypedArray>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSDisplayNames> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSDisplayNames>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSDisposableStackBase> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSDisposableStackBase>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSDurationFormat> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSDurationFormat>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSExternalObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSExternalObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSFinalizationRegistry> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSFinalizationRegistry>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSFunction> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSFunction>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSFunctionOrBoundFunctionOrWrappedFunction> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSFunctionOrBoundFunctionOrWrappedFunction>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSFunctionWithPrototype> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSFunctionWithPrototype>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSFunctionWithoutPrototype> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSFunctionWithoutPrototype>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSGeneratorObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSGeneratorObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSGlobalObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSGlobalObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSGlobalProxy> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSGlobalProxy>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSIteratorConcatHelper> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSIteratorConcatHelper>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSIteratorDropHelper> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSIteratorDropHelper>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSIteratorFilterHelper> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSIteratorFilterHelper>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSIteratorFlatMapHelper> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSIteratorFlatMapHelper>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSIteratorHelper> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSIteratorHelper>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSIteratorHelperSimple> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSIteratorHelperSimple>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSIteratorMapHelper> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSIteratorMapHelper>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSIteratorTakeHelper> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSIteratorTakeHelper>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSIteratorZipHelper> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSIteratorZipHelper>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSIteratorZipKeyedHelper> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSIteratorZipKeyedHelper>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSListFormat> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSListFormat>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSLocale> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSLocale>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSMap> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSMap>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSMapIterator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSMapIterator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSMessageObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSMessageObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSModuleNamespace> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSModuleNamespace>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSNumberFormat> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSNumberFormat>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSObjectWithEmbedderSlots> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSObjectWithEmbedderSlots>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSPluralRules> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSPluralRules>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSPrimitiveWrapper> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSPrimitiveWrapper>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSPromise> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSPromise>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSProxy> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSProxy>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSRabGsabDataView> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSRabGsabDataView>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSRawJson> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSRawJson>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSReceiver> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSReceiver>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSRegExp> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSRegExp>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSRegExpStringIterator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSRegExpStringIterator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSRelativeTimeFormat> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSRelativeTimeFormat>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSSegmentIterator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSSegmentIterator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSSegmenter> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSSegmenter>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSSegments> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSSegments>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSSet> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSSet>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSSetIterator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSSetIterator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSShadowRealm> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSShadowRealm>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSSpecialObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSSpecialObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSStringIterator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSStringIterator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSSyncDisposableStack> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSSyncDisposableStack>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSTemporalDuration> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSTemporalDuration>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSTemporalInstant> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSTemporalInstant>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSTemporalPlainDate> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSTemporalPlainDate>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSTemporalPlainDateTime> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSTemporalPlainDateTime>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSTemporalPlainMonthDay> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSTemporalPlainMonthDay>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSTemporalPlainTime> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSTemporalPlainTime>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSTemporalPlainYearMonth> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSTemporalPlainYearMonth>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSTemporalZonedDateTime> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSTemporalZonedDateTime>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSTypedArray> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSTypedArray>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSV8BreakIterator> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSV8BreakIterator>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSValidIteratorWrapper> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSValidIteratorWrapper>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSWeakCollection> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSWeakCollection>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSWeakMap> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSWeakMap>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSWeakRef> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSWeakRef>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSWeakSet> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSWeakSet>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqJSWrappedFunction> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqJSWrappedFunction>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqMap> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqMap>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqMegaDomHandler> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqMegaDomHandler>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqMicrotask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqMicrotask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqModule> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqModule>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqModuleRequest> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqModuleRequest>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqName> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqName>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqObjectBoilerplateDescription> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqObjectBoilerplateDescription>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqObjectTemplateInfo> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqObjectTemplateInfo>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqOddball> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqOddball>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqOnHeapBasicBlockProfilerData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqOnHeapBasicBlockProfilerData>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqPreparseData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqPreparseData>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqPrimitiveHeapObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqPrimitiveHeapObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqPromiseCapability> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqPromiseCapability>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqPromiseFulfillReactionJobTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqPromiseFulfillReactionJobTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqPromiseReaction> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqPromiseReaction>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqPromiseReactionJobTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqPromiseReactionJobTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqPromiseRejectReactionJobTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqPromiseRejectReactionJobTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqPromiseResolveThenableJobTask> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqPromiseResolveThenableJobTask>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqPropertyArray> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqPropertyArray>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqPropertyCell> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqPropertyCell>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqPropertyDescriptorObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqPropertyDescriptorObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqProtectedFixedArray> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqProtectedFixedArray>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqProtectedWeakFixedArray> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqProtectedWeakFixedArray>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqPrototypeInfo> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqPrototypeInfo>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqPrototypeSharedClosureInfo> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqPrototypeSharedClosureInfo>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqRegExpBoilerplateDescription> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqRegExpBoilerplateDescription>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqRegExpData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqRegExpData>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqRegExpDataWrapper> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqRegExpDataWrapper>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqRegExpMatchInfo> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqRegExpMatchInfo>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqScopeInfo> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqScopeInfo>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqScript> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqScript>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqScriptContextTable> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqScriptContextTable>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqScriptOrModule> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqScriptOrModule>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqSeqOneByteString> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqSeqOneByteString>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqSeqTwoByteString> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqSeqTwoByteString>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqSharedFunctionInfo> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqSharedFunctionInfo>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqSharedFunctionInfoWrapper> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqSharedFunctionInfoWrapper>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqSlicedString> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqSlicedString>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqSloppyArgumentsElements> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqSloppyArgumentsElements>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqSmallOrderedHashMap> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqSmallOrderedHashMap>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqSmallOrderedHashSet> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqSmallOrderedHashSet>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqSmallOrderedHashTable> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqSmallOrderedHashTable>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqSmallOrderedNameDictionary> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqSmallOrderedNameDictionary>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqSortState> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqSortState>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqSourceTextModule> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqSourceTextModule>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqSourceTextModuleInfoEntry> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqSourceTextModuleInfoEntry>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqStackFrameInfo> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqStackFrameInfo>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqStackTraceInfo> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqStackTraceInfo>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqString> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqString>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqStruct> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqStruct>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqSwissNameDictionary> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqSwissNameDictionary>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqSymbol> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqSymbol>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqSyntheticModule> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqSyntheticModule>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqTemplateInfo> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqTemplateInfo>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqTemplateInfoWithProperties> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqTemplateInfoWithProperties>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqTemplateObjectDescription> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqTemplateObjectDescription>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqThinString> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqThinString>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqTrustedByteArray> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqTrustedByteArray>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqTrustedFixedArray> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqTrustedFixedArray>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqTrustedFixedArrayBase> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqTrustedFixedArrayBase>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqTrustedForeign> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqTrustedForeign>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqTrustedObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqTrustedObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqTrustedWeakFixedArray> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqTrustedWeakFixedArray>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqTurbofanBitsetType> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqTurbofanBitsetType>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqTurbofanHeapConstantType> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqTurbofanHeapConstantType>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqTurbofanOtherNumberConstantType> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqTurbofanOtherNumberConstantType>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqTurbofanRangeType> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqTurbofanRangeType>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqTurbofanType> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqTurbofanType>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqTurbofanUnionType> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqTurbofanUnionType>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqTurboshaftFloat64RangeType> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqTurboshaftFloat64RangeType>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqTurboshaftFloat64SetType> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqTurboshaftFloat64SetType>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqTurboshaftFloat64Type> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqTurboshaftFloat64Type>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqTurboshaftType> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqTurboshaftType>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqTurboshaftWord32RangeType> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqTurboshaftWord32RangeType>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqTurboshaftWord32SetType> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqTurboshaftWord32SetType>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqTurboshaftWord32Type> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqTurboshaftWord32Type>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqTurboshaftWord64RangeType> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqTurboshaftWord64RangeType>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqTurboshaftWord64SetType> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqTurboshaftWord64SetType>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqTurboshaftWord64Type> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqTurboshaftWord64Type>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqUncompiledData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqUncompiledData>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqUncompiledDataWithPreparseData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqUncompiledDataWithPreparseData>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqUncompiledDataWithPreparseDataAndJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqUncompiledDataWithPreparseDataAndJob>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqUncompiledDataWithoutPreparseData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqUncompiledDataWithoutPreparseData>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqUncompiledDataWithoutPreparseDataWithJob> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqUncompiledDataWithoutPreparseDataWithJob>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqUninitializedHeapNumber> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqUninitializedHeapNumber>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmArray> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmArray>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmCapiFunctionData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmCapiFunctionData>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmContinuationObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmContinuationObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmCustomMap> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmCustomMap>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmCustomMapWrapper> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmCustomMapWrapper>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmExceptionTag> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmExceptionTag>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmExportedFunctionData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmExportedFunctionData>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmFastApiCallData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmFastApiCallData>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmFuncRef> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmFuncRef>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmFunctionData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmFunctionData>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmGlobalObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmGlobalObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmImportData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmImportData>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmInstanceObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmInstanceObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmInternalFunction> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmInternalFunction>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmMemoryObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmMemoryObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmModuleObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmModuleObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmResumeData> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmResumeData>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmStackObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmStackObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmStringViewIter> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmStringViewIter>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmStruct> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmStruct>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmSuspenderObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmSuspenderObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmSuspendingObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmSuspendingObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmTableObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmTableObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmTagObject> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmTagObject>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWasmTypeInfo> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWasmTypeInfo>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWeakArrayList> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWeakArrayList>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWeakCell> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWeakCell>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWeakFixedArray> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWeakFixedArray>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl default_delete<TqWeakHomomorphicFixedArray> {
    #[inline]
    pub unsafe fn call(self, __ptr: Ptr<TqWeakHomomorphicFixedArray>) {
        if !__ptr.is_null() {
            __ptr.delete();
        }
    }
}

impl unique_ptr<TqObject, default_delete<TqObject>> {
    #[inline]
    pub unsafe fn from_unique_ptr_tq_access_check_info(
        __u: Ptr<unique_ptr<TqAccessCheckInfo, default_delete<TqAccessCheckInfo>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_accessor_info(
        __u: Ptr<unique_ptr<TqAccessorInfo, default_delete<TqAccessorInfo>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_aliased_arguments_entry(
        __u: Ptr<unique_ptr<TqAliasedArgumentsEntry, default_delete<TqAliasedArgumentsEntry>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_array_boilerplate_description(
        __u: Ptr<unique_ptr<TqArrayBoilerplateDescription, default_delete<TqArrayBoilerplateDescription>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_array_list(
        __u: Ptr<unique_ptr<TqArrayList, default_delete<TqArrayList>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_async_generator_request(
        __u: Ptr<unique_ptr<TqAsyncGeneratorRequest, default_delete<TqAsyncGeneratorRequest>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_async_resume_task(
        __u: Ptr<unique_ptr<TqAsyncResumeTask, default_delete<TqAsyncResumeTask>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_atom_regexp_data(
        __u: Ptr<unique_ptr<TqAtomRegExpData, default_delete<TqAtomRegExpData>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_break_point(
        __u: Ptr<unique_ptr<TqBreakPoint, default_delete<TqBreakPoint>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_break_point_info(
        __u: Ptr<unique_ptr<TqBreakPointInfo, default_delete<TqBreakPointInfo>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_byte_array(
        __u: Ptr<unique_ptr<TqByteArray, default_delete<TqByteArray>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_bytecode_array(
        __u: Ptr<unique_ptr<TqBytecodeArray, default_delete<TqBytecodeArray>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_bytecode_wrapper(
        __u: Ptr<unique_ptr<TqBytecodeWrapper, default_delete<TqBytecodeWrapper>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_call_site_info(
        __u: Ptr<unique_ptr<TqCallSiteInfo, default_delete<TqCallSiteInfo>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_callable_task(
        __u: Ptr<unique_ptr<TqCallableTask, default_delete<TqCallableTask>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_callback_task(
        __u: Ptr<unique_ptr<TqCallbackTask, default_delete<TqCallbackTask>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_cell(__u: Ptr<unique_ptr<TqCell, default_delete<TqCell>>>) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_class_boilerplate(
        __u: Ptr<unique_ptr<TqClassBoilerplate, default_delete<TqClassBoilerplate>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_closure_feedback_cell_array(
        __u: Ptr<unique_ptr<TqClosureFeedbackCellArray, default_delete<TqClosureFeedbackCellArray>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_cons_string(
        __u: Ptr<unique_ptr<TqConsString, default_delete<TqConsString>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_context(__u: Ptr<unique_ptr<TqContext, default_delete<TqContext>>>) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_context_cell(
        __u: Ptr<unique_ptr<TqContextCell, default_delete<TqContextCell>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_coverage_info(
        __u: Ptr<unique_ptr<TqCoverageInfo, default_delete<TqCoverageInfo>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_cpp_gc_managed_base(
        __u: Ptr<unique_ptr<TqCppGCManagedBase, default_delete<TqCppGCManagedBase>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_cpp_heap_external_object(
        __u: Ptr<unique_ptr<TqCppHeapExternalObject, default_delete<TqCppHeapExternalObject>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_data_handler(
        __u: Ptr<unique_ptr<TqDataHandler, default_delete<TqDataHandler>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_debug_info(
        __u: Ptr<unique_ptr<TqDebugInfo, default_delete<TqDebugInfo>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_debug_script_scope_info(
        __u: Ptr<unique_ptr<TqDebugScriptScopeInfo, default_delete<TqDebugScriptScopeInfo>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_descriptor_array(
        __u: Ptr<unique_ptr<TqDescriptorArray, default_delete<TqDescriptorArray>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_dictionary_template_info(
        __u: Ptr<unique_ptr<TqDictionaryTemplateInfo, default_delete<TqDictionaryTemplateInfo>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_embedder_data_array(
        __u: Ptr<unique_ptr<TqEmbedderDataArray, default_delete<TqEmbedderDataArray>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_enum_cache(
        __u: Ptr<unique_ptr<TqEnumCache, default_delete<TqEnumCache>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_error_stack_data(
        __u: Ptr<unique_ptr<TqErrorStackData, default_delete<TqErrorStackData>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_exposed_trusted_object(
        __u: Ptr<unique_ptr<TqExposedTrustedObject, default_delete<TqExposedTrustedObject>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_external_one_byte_string(
        __u: Ptr<unique_ptr<TqExternalOneByteString, default_delete<TqExternalOneByteString>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_external_two_byte_string(
        __u: Ptr<unique_ptr<TqExternalTwoByteString, default_delete<TqExternalTwoByteString>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_feedback_cell(
        __u: Ptr<unique_ptr<TqFeedbackCell, default_delete<TqFeedbackCell>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_feedback_metadata(
        __u: Ptr<unique_ptr<TqFeedbackMetadata, default_delete<TqFeedbackMetadata>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_feedback_vector(
        __u: Ptr<unique_ptr<TqFeedbackVector, default_delete<TqFeedbackVector>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_fixed_array(
        __u: Ptr<unique_ptr<TqFixedArray, default_delete<TqFixedArray>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_fixed_array_base(
        __u: Ptr<unique_ptr<TqFixedArrayBase, default_delete<TqFixedArrayBase>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_fixed_double_array(
        __u: Ptr<unique_ptr<TqFixedDoubleArray, default_delete<TqFixedDoubleArray>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_for_in_enumerator_holder(
        __u: Ptr<unique_ptr<TqForInEnumeratorHolder, default_delete<TqForInEnumeratorHolder>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_foreign(__u: Ptr<unique_ptr<TqForeign, default_delete<TqForeign>>>) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_function_template_info(
        __u: Ptr<unique_ptr<TqFunctionTemplateInfo, default_delete<TqFunctionTemplateInfo>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_function_template_rare_data(
        __u: Ptr<unique_ptr<TqFunctionTemplateRareData, default_delete<TqFunctionTemplateRareData>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_heap_number(
        __u: Ptr<unique_ptr<TqHeapNumber, default_delete<TqHeapNumber>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_interceptor_info(
        __u: Ptr<unique_ptr<TqInterceptorInfo, default_delete<TqInterceptorInfo>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_interpreter_data(
        __u: Ptr<unique_ptr<TqInterpreterData, default_delete<TqInterpreterData>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_ir_regexp_data(
        __u: Ptr<unique_ptr<TqIrRegExpData, default_delete<TqIrRegExpData>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_jsapi_object_with_embedder_slots(
        __u: Ptr<unique_ptr<TqJSAPIObjectWithEmbedderSlots, default_delete<TqJSAPIObjectWithEmbedderSlots>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_arguments_object(
        __u: Ptr<unique_ptr<TqJSArgumentsObject, default_delete<TqJSArgumentsObject>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_array(__u: Ptr<unique_ptr<TqJSArray, default_delete<TqJSArray>>>) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_array_buffer(
        __u: Ptr<unique_ptr<TqJSArrayBuffer, default_delete<TqJSArrayBuffer>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_array_buffer_view(
        __u: Ptr<unique_ptr<TqJSArrayBufferView, default_delete<TqJSArrayBufferView>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_array_iterator(
        __u: Ptr<unique_ptr<TqJSArrayIterator, default_delete<TqJSArrayIterator>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_async_disposable_stack(
        __u: Ptr<unique_ptr<TqJSAsyncDisposableStack, default_delete<TqJSAsyncDisposableStack>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_async_from_sync_iterator(
        __u: Ptr<unique_ptr<TqJSAsyncFromSyncIterator, default_delete<TqJSAsyncFromSyncIterator>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_async_function_object(
        __u: Ptr<unique_ptr<TqJSAsyncFunctionObject, default_delete<TqJSAsyncFunctionObject>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_async_generator_object(
        __u: Ptr<unique_ptr<TqJSAsyncGeneratorObject, default_delete<TqJSAsyncGeneratorObject>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_bound_function(
        __u: Ptr<unique_ptr<TqJSBoundFunction, default_delete<TqJSBoundFunction>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_collator(
        __u: Ptr<unique_ptr<TqJSCollator, default_delete<TqJSCollator>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_collection(
        __u: Ptr<unique_ptr<TqJSCollection, default_delete<TqJSCollection>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_collection_iterator(
        __u: Ptr<unique_ptr<TqJSCollectionIterator, default_delete<TqJSCollectionIterator>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_custom_elements_object(
        __u: Ptr<unique_ptr<TqJSCustomElementsObject, default_delete<TqJSCustomElementsObject>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_data_view(
        __u: Ptr<unique_ptr<TqJSDataView, default_delete<TqJSDataView>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_data_view_or_rab_gsab_data_view(
        __u: Ptr<unique_ptr<TqJSDataViewOrRabGsabDataView, default_delete<TqJSDataViewOrRabGsabDataView>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_date(__u: Ptr<unique_ptr<TqJSDate, default_delete<TqJSDate>>>) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_date_time_format(
        __u: Ptr<unique_ptr<TqJSDateTimeFormat, default_delete<TqJSDateTimeFormat>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_deferred_module_namespace(
        __u: Ptr<unique_ptr<TqJSDeferredModuleNamespace, default_delete<TqJSDeferredModuleNamespace>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_detached_typed_array(
        __u: Ptr<unique_ptr<TqJSDetachedTypedArray, default_delete<TqJSDetachedTypedArray>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_display_names(
        __u: Ptr<unique_ptr<TqJSDisplayNames, default_delete<TqJSDisplayNames>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_disposable_stack_base(
        __u: Ptr<unique_ptr<TqJSDisposableStackBase, default_delete<TqJSDisposableStackBase>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_duration_format(
        __u: Ptr<unique_ptr<TqJSDurationFormat, default_delete<TqJSDurationFormat>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_external_object(
        __u: Ptr<unique_ptr<TqJSExternalObject, default_delete<TqJSExternalObject>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_finalization_registry(
        __u: Ptr<unique_ptr<TqJSFinalizationRegistry, default_delete<TqJSFinalizationRegistry>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_function(
        __u: Ptr<unique_ptr<TqJSFunction, default_delete<TqJSFunction>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_function_or_bound_function_or_wrapped_function(
        __u: Ptr<
            unique_ptr<
                TqJSFunctionOrBoundFunctionOrWrappedFunction,
                default_delete<TqJSFunctionOrBoundFunctionOrWrappedFunction>,
            >,
        >,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_function_with_prototype(
        __u: Ptr<unique_ptr<TqJSFunctionWithPrototype, default_delete<TqJSFunctionWithPrototype>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_function_without_prototype(
        __u: Ptr<unique_ptr<TqJSFunctionWithoutPrototype, default_delete<TqJSFunctionWithoutPrototype>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_generator_object(
        __u: Ptr<unique_ptr<TqJSGeneratorObject, default_delete<TqJSGeneratorObject>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_global_object(
        __u: Ptr<unique_ptr<TqJSGlobalObject, default_delete<TqJSGlobalObject>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_global_proxy(
        __u: Ptr<unique_ptr<TqJSGlobalProxy, default_delete<TqJSGlobalProxy>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_concat_helper(
        __u: Ptr<unique_ptr<TqJSIteratorConcatHelper, default_delete<TqJSIteratorConcatHelper>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_drop_helper(
        __u: Ptr<unique_ptr<TqJSIteratorDropHelper, default_delete<TqJSIteratorDropHelper>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_filter_helper(
        __u: Ptr<unique_ptr<TqJSIteratorFilterHelper, default_delete<TqJSIteratorFilterHelper>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_flat_map_helper(
        __u: Ptr<unique_ptr<TqJSIteratorFlatMapHelper, default_delete<TqJSIteratorFlatMapHelper>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_helper(
        __u: Ptr<unique_ptr<TqJSIteratorHelper, default_delete<TqJSIteratorHelper>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_helper_simple(
        __u: Ptr<unique_ptr<TqJSIteratorHelperSimple, default_delete<TqJSIteratorHelperSimple>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_map_helper(
        __u: Ptr<unique_ptr<TqJSIteratorMapHelper, default_delete<TqJSIteratorMapHelper>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_take_helper(
        __u: Ptr<unique_ptr<TqJSIteratorTakeHelper, default_delete<TqJSIteratorTakeHelper>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_zip_helper(
        __u: Ptr<unique_ptr<TqJSIteratorZipHelper, default_delete<TqJSIteratorZipHelper>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_zip_keyed_helper(
        __u: Ptr<unique_ptr<TqJSIteratorZipKeyedHelper, default_delete<TqJSIteratorZipKeyedHelper>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_list_format(
        __u: Ptr<unique_ptr<TqJSListFormat, default_delete<TqJSListFormat>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_locale(__u: Ptr<unique_ptr<TqJSLocale, default_delete<TqJSLocale>>>) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_map(__u: Ptr<unique_ptr<TqJSMap, default_delete<TqJSMap>>>) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_map_iterator(
        __u: Ptr<unique_ptr<TqJSMapIterator, default_delete<TqJSMapIterator>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_message_object(
        __u: Ptr<unique_ptr<TqJSMessageObject, default_delete<TqJSMessageObject>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_module_namespace(
        __u: Ptr<unique_ptr<TqJSModuleNamespace, default_delete<TqJSModuleNamespace>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_number_format(
        __u: Ptr<unique_ptr<TqJSNumberFormat, default_delete<TqJSNumberFormat>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_object(__u: Ptr<unique_ptr<TqJSObject, default_delete<TqJSObject>>>) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_object_with_embedder_slots(
        __u: Ptr<unique_ptr<TqJSObjectWithEmbedderSlots, default_delete<TqJSObjectWithEmbedderSlots>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_plural_rules(
        __u: Ptr<unique_ptr<TqJSPluralRules, default_delete<TqJSPluralRules>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_primitive_wrapper(
        __u: Ptr<unique_ptr<TqJSPrimitiveWrapper, default_delete<TqJSPrimitiveWrapper>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_promise(
        __u: Ptr<unique_ptr<TqJSPromise, default_delete<TqJSPromise>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_proxy(__u: Ptr<unique_ptr<TqJSProxy, default_delete<TqJSProxy>>>) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_rab_gsab_data_view(
        __u: Ptr<unique_ptr<TqJSRabGsabDataView, default_delete<TqJSRabGsabDataView>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_raw_json(
        __u: Ptr<unique_ptr<TqJSRawJson, default_delete<TqJSRawJson>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_receiver(
        __u: Ptr<unique_ptr<TqJSReceiver, default_delete<TqJSReceiver>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_regexp(__u: Ptr<unique_ptr<TqJSRegExp, default_delete<TqJSRegExp>>>) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_regexp_string_iterator(
        __u: Ptr<unique_ptr<TqJSRegExpStringIterator, default_delete<TqJSRegExpStringIterator>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_relative_time_format(
        __u: Ptr<unique_ptr<TqJSRelativeTimeFormat, default_delete<TqJSRelativeTimeFormat>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_segment_iterator(
        __u: Ptr<unique_ptr<TqJSSegmentIterator, default_delete<TqJSSegmentIterator>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_segmenter(
        __u: Ptr<unique_ptr<TqJSSegmenter, default_delete<TqJSSegmenter>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_segments(
        __u: Ptr<unique_ptr<TqJSSegments, default_delete<TqJSSegments>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_set(__u: Ptr<unique_ptr<TqJSSet, default_delete<TqJSSet>>>) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_set_iterator(
        __u: Ptr<unique_ptr<TqJSSetIterator, default_delete<TqJSSetIterator>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_shadow_realm(
        __u: Ptr<unique_ptr<TqJSShadowRealm, default_delete<TqJSShadowRealm>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_special_object(
        __u: Ptr<unique_ptr<TqJSSpecialObject, default_delete<TqJSSpecialObject>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_string_iterator(
        __u: Ptr<unique_ptr<TqJSStringIterator, default_delete<TqJSStringIterator>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_sync_disposable_stack(
        __u: Ptr<unique_ptr<TqJSSyncDisposableStack, default_delete<TqJSSyncDisposableStack>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_temporal_duration(
        __u: Ptr<unique_ptr<TqJSTemporalDuration, default_delete<TqJSTemporalDuration>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_temporal_instant(
        __u: Ptr<unique_ptr<TqJSTemporalInstant, default_delete<TqJSTemporalInstant>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_temporal_plain_date(
        __u: Ptr<unique_ptr<TqJSTemporalPlainDate, default_delete<TqJSTemporalPlainDate>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_temporal_plain_date_time(
        __u: Ptr<unique_ptr<TqJSTemporalPlainDateTime, default_delete<TqJSTemporalPlainDateTime>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_temporal_plain_month_day(
        __u: Ptr<unique_ptr<TqJSTemporalPlainMonthDay, default_delete<TqJSTemporalPlainMonthDay>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_temporal_plain_time(
        __u: Ptr<unique_ptr<TqJSTemporalPlainTime, default_delete<TqJSTemporalPlainTime>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_temporal_plain_year_month(
        __u: Ptr<unique_ptr<TqJSTemporalPlainYearMonth, default_delete<TqJSTemporalPlainYearMonth>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_temporal_zoned_date_time(
        __u: Ptr<unique_ptr<TqJSTemporalZonedDateTime, default_delete<TqJSTemporalZonedDateTime>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_typed_array(
        __u: Ptr<unique_ptr<TqJSTypedArray, default_delete<TqJSTypedArray>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_jsv8_break_iterator(
        __u: Ptr<unique_ptr<TqJSV8BreakIterator, default_delete<TqJSV8BreakIterator>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_valid_iterator_wrapper(
        __u: Ptr<unique_ptr<TqJSValidIteratorWrapper, default_delete<TqJSValidIteratorWrapper>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_weak_collection(
        __u: Ptr<unique_ptr<TqJSWeakCollection, default_delete<TqJSWeakCollection>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_weak_map(
        __u: Ptr<unique_ptr<TqJSWeakMap, default_delete<TqJSWeakMap>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_weak_ref(
        __u: Ptr<unique_ptr<TqJSWeakRef, default_delete<TqJSWeakRef>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_weak_set(
        __u: Ptr<unique_ptr<TqJSWeakSet, default_delete<TqJSWeakSet>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_wrapped_function(
        __u: Ptr<unique_ptr<TqJSWrappedFunction, default_delete<TqJSWrappedFunction>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_map(__u: Ptr<unique_ptr<TqMap, default_delete<TqMap>>>) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_mega_dom_handler(
        __u: Ptr<unique_ptr<TqMegaDomHandler, default_delete<TqMegaDomHandler>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_microtask(__u: Ptr<unique_ptr<TqMicrotask, default_delete<TqMicrotask>>>) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_module(__u: Ptr<unique_ptr<TqModule, default_delete<TqModule>>>) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_module_request(
        __u: Ptr<unique_ptr<TqModuleRequest, default_delete<TqModuleRequest>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_name(__u: Ptr<unique_ptr<TqName, default_delete<TqName>>>) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_object_boilerplate_description(
        __u: Ptr<unique_ptr<TqObjectBoilerplateDescription, default_delete<TqObjectBoilerplateDescription>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_object_template_info(
        __u: Ptr<unique_ptr<TqObjectTemplateInfo, default_delete<TqObjectTemplateInfo>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_oddball(__u: Ptr<unique_ptr<TqOddball, default_delete<TqOddball>>>) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_on_heap_basic_block_profiler_data(
        __u: Ptr<unique_ptr<TqOnHeapBasicBlockProfilerData, default_delete<TqOnHeapBasicBlockProfilerData>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_preparse_data(
        __u: Ptr<unique_ptr<TqPreparseData, default_delete<TqPreparseData>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_primitive_heap_object(
        __u: Ptr<unique_ptr<TqPrimitiveHeapObject, default_delete<TqPrimitiveHeapObject>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_promise_capability(
        __u: Ptr<unique_ptr<TqPromiseCapability, default_delete<TqPromiseCapability>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_promise_fulfill_reaction_job_task(
        __u: Ptr<unique_ptr<TqPromiseFulfillReactionJobTask, default_delete<TqPromiseFulfillReactionJobTask>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_promise_reaction(
        __u: Ptr<unique_ptr<TqPromiseReaction, default_delete<TqPromiseReaction>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_promise_reaction_job_task(
        __u: Ptr<unique_ptr<TqPromiseReactionJobTask, default_delete<TqPromiseReactionJobTask>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_promise_reject_reaction_job_task(
        __u: Ptr<unique_ptr<TqPromiseRejectReactionJobTask, default_delete<TqPromiseRejectReactionJobTask>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_promise_resolve_thenable_job_task(
        __u: Ptr<unique_ptr<TqPromiseResolveThenableJobTask, default_delete<TqPromiseResolveThenableJobTask>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_property_array(
        __u: Ptr<unique_ptr<TqPropertyArray, default_delete<TqPropertyArray>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_property_cell(
        __u: Ptr<unique_ptr<TqPropertyCell, default_delete<TqPropertyCell>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_property_descriptor_object(
        __u: Ptr<unique_ptr<TqPropertyDescriptorObject, default_delete<TqPropertyDescriptorObject>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_protected_fixed_array(
        __u: Ptr<unique_ptr<TqProtectedFixedArray, default_delete<TqProtectedFixedArray>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_protected_weak_fixed_array(
        __u: Ptr<unique_ptr<TqProtectedWeakFixedArray, default_delete<TqProtectedWeakFixedArray>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_prototype_info(
        __u: Ptr<unique_ptr<TqPrototypeInfo, default_delete<TqPrototypeInfo>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_prototype_shared_closure_info(
        __u: Ptr<unique_ptr<TqPrototypeSharedClosureInfo, default_delete<TqPrototypeSharedClosureInfo>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_regexp_boilerplate_description(
        __u: Ptr<unique_ptr<TqRegExpBoilerplateDescription, default_delete<TqRegExpBoilerplateDescription>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_regexp_data(
        __u: Ptr<unique_ptr<TqRegExpData, default_delete<TqRegExpData>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_regexp_data_wrapper(
        __u: Ptr<unique_ptr<TqRegExpDataWrapper, default_delete<TqRegExpDataWrapper>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_regexp_match_info(
        __u: Ptr<unique_ptr<TqRegExpMatchInfo, default_delete<TqRegExpMatchInfo>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_scope_info(
        __u: Ptr<unique_ptr<TqScopeInfo, default_delete<TqScopeInfo>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_script(__u: Ptr<unique_ptr<TqScript, default_delete<TqScript>>>) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_script_context_table(
        __u: Ptr<unique_ptr<TqScriptContextTable, default_delete<TqScriptContextTable>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_script_or_module(
        __u: Ptr<unique_ptr<TqScriptOrModule, default_delete<TqScriptOrModule>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_seq_one_byte_string(
        __u: Ptr<unique_ptr<TqSeqOneByteString, default_delete<TqSeqOneByteString>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_seq_two_byte_string(
        __u: Ptr<unique_ptr<TqSeqTwoByteString, default_delete<TqSeqTwoByteString>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_shared_function_info(
        __u: Ptr<unique_ptr<TqSharedFunctionInfo, default_delete<TqSharedFunctionInfo>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_shared_function_info_wrapper(
        __u: Ptr<unique_ptr<TqSharedFunctionInfoWrapper, default_delete<TqSharedFunctionInfoWrapper>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_sliced_string(
        __u: Ptr<unique_ptr<TqSlicedString, default_delete<TqSlicedString>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_sloppy_arguments_elements(
        __u: Ptr<unique_ptr<TqSloppyArgumentsElements, default_delete<TqSloppyArgumentsElements>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_small_ordered_hash_map(
        __u: Ptr<unique_ptr<TqSmallOrderedHashMap, default_delete<TqSmallOrderedHashMap>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_small_ordered_hash_set(
        __u: Ptr<unique_ptr<TqSmallOrderedHashSet, default_delete<TqSmallOrderedHashSet>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_small_ordered_hash_table(
        __u: Ptr<unique_ptr<TqSmallOrderedHashTable, default_delete<TqSmallOrderedHashTable>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_small_ordered_name_dictionary(
        __u: Ptr<unique_ptr<TqSmallOrderedNameDictionary, default_delete<TqSmallOrderedNameDictionary>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_sort_state(
        __u: Ptr<unique_ptr<TqSortState, default_delete<TqSortState>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_source_text_module(
        __u: Ptr<unique_ptr<TqSourceTextModule, default_delete<TqSourceTextModule>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_source_text_module_info_entry(
        __u: Ptr<unique_ptr<TqSourceTextModuleInfoEntry, default_delete<TqSourceTextModuleInfoEntry>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_stack_frame_info(
        __u: Ptr<unique_ptr<TqStackFrameInfo, default_delete<TqStackFrameInfo>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_stack_trace_info(
        __u: Ptr<unique_ptr<TqStackTraceInfo, default_delete<TqStackTraceInfo>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_string(__u: Ptr<unique_ptr<TqString, default_delete<TqString>>>) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_struct(__u: Ptr<unique_ptr<TqStruct, default_delete<TqStruct>>>) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_swiss_name_dictionary(
        __u: Ptr<unique_ptr<TqSwissNameDictionary, default_delete<TqSwissNameDictionary>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_symbol(__u: Ptr<unique_ptr<TqSymbol, default_delete<TqSymbol>>>) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_synthetic_module(
        __u: Ptr<unique_ptr<TqSyntheticModule, default_delete<TqSyntheticModule>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_template_info(
        __u: Ptr<unique_ptr<TqTemplateInfo, default_delete<TqTemplateInfo>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_template_info_with_properties(
        __u: Ptr<unique_ptr<TqTemplateInfoWithProperties, default_delete<TqTemplateInfoWithProperties>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_template_object_description(
        __u: Ptr<unique_ptr<TqTemplateObjectDescription, default_delete<TqTemplateObjectDescription>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_thin_string(
        __u: Ptr<unique_ptr<TqThinString, default_delete<TqThinString>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_trusted_byte_array(
        __u: Ptr<unique_ptr<TqTrustedByteArray, default_delete<TqTrustedByteArray>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_trusted_fixed_array(
        __u: Ptr<unique_ptr<TqTrustedFixedArray, default_delete<TqTrustedFixedArray>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_trusted_fixed_array_base(
        __u: Ptr<unique_ptr<TqTrustedFixedArrayBase, default_delete<TqTrustedFixedArrayBase>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_trusted_foreign(
        __u: Ptr<unique_ptr<TqTrustedForeign, default_delete<TqTrustedForeign>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_trusted_object(
        __u: Ptr<unique_ptr<TqTrustedObject, default_delete<TqTrustedObject>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_trusted_weak_fixed_array(
        __u: Ptr<unique_ptr<TqTrustedWeakFixedArray, default_delete<TqTrustedWeakFixedArray>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turbofan_bitset_type(
        __u: Ptr<unique_ptr<TqTurbofanBitsetType, default_delete<TqTurbofanBitsetType>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turbofan_heap_constant_type(
        __u: Ptr<unique_ptr<TqTurbofanHeapConstantType, default_delete<TqTurbofanHeapConstantType>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turbofan_other_number_constant_type(
        __u: Ptr<unique_ptr<TqTurbofanOtherNumberConstantType, default_delete<TqTurbofanOtherNumberConstantType>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turbofan_range_type(
        __u: Ptr<unique_ptr<TqTurbofanRangeType, default_delete<TqTurbofanRangeType>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turbofan_type(
        __u: Ptr<unique_ptr<TqTurbofanType, default_delete<TqTurbofanType>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turbofan_union_type(
        __u: Ptr<unique_ptr<TqTurbofanUnionType, default_delete<TqTurbofanUnionType>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_float64_range_type(
        __u: Ptr<unique_ptr<TqTurboshaftFloat64RangeType, default_delete<TqTurboshaftFloat64RangeType>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_float64_set_type(
        __u: Ptr<unique_ptr<TqTurboshaftFloat64SetType, default_delete<TqTurboshaftFloat64SetType>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_float64_type(
        __u: Ptr<unique_ptr<TqTurboshaftFloat64Type, default_delete<TqTurboshaftFloat64Type>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_type(
        __u: Ptr<unique_ptr<TqTurboshaftType, default_delete<TqTurboshaftType>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_word32_range_type(
        __u: Ptr<unique_ptr<TqTurboshaftWord32RangeType, default_delete<TqTurboshaftWord32RangeType>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_word32_set_type(
        __u: Ptr<unique_ptr<TqTurboshaftWord32SetType, default_delete<TqTurboshaftWord32SetType>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_word32_type(
        __u: Ptr<unique_ptr<TqTurboshaftWord32Type, default_delete<TqTurboshaftWord32Type>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_word64_range_type(
        __u: Ptr<unique_ptr<TqTurboshaftWord64RangeType, default_delete<TqTurboshaftWord64RangeType>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_word64_set_type(
        __u: Ptr<unique_ptr<TqTurboshaftWord64SetType, default_delete<TqTurboshaftWord64SetType>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_word64_type(
        __u: Ptr<unique_ptr<TqTurboshaftWord64Type, default_delete<TqTurboshaftWord64Type>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_uncompiled_data(
        __u: Ptr<unique_ptr<TqUncompiledData, default_delete<TqUncompiledData>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_uncompiled_data_with_preparse_data(
        __u: Ptr<unique_ptr<TqUncompiledDataWithPreparseData, default_delete<TqUncompiledDataWithPreparseData>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_uncompiled_data_with_preparse_data_and_job(
        __u: Ptr<
            unique_ptr<TqUncompiledDataWithPreparseDataAndJob, default_delete<TqUncompiledDataWithPreparseDataAndJob>>,
        >,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_uncompiled_data_without_preparse_data(
        __u: Ptr<unique_ptr<TqUncompiledDataWithoutPreparseData, default_delete<TqUncompiledDataWithoutPreparseData>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_uncompiled_data_without_preparse_data_with_job(
        __u: Ptr<
            unique_ptr<
                TqUncompiledDataWithoutPreparseDataWithJob,
                default_delete<TqUncompiledDataWithoutPreparseDataWithJob>,
            >,
        >,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_uninitialized_heap_number(
        __u: Ptr<unique_ptr<TqUninitializedHeapNumber, default_delete<TqUninitializedHeapNumber>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_array(
        __u: Ptr<unique_ptr<TqWasmArray, default_delete<TqWasmArray>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_capi_function_data(
        __u: Ptr<unique_ptr<TqWasmCapiFunctionData, default_delete<TqWasmCapiFunctionData>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_continuation_object(
        __u: Ptr<unique_ptr<TqWasmContinuationObject, default_delete<TqWasmContinuationObject>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_custom_map(
        __u: Ptr<unique_ptr<TqWasmCustomMap, default_delete<TqWasmCustomMap>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_custom_map_wrapper(
        __u: Ptr<unique_ptr<TqWasmCustomMapWrapper, default_delete<TqWasmCustomMapWrapper>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_exception_tag(
        __u: Ptr<unique_ptr<TqWasmExceptionTag, default_delete<TqWasmExceptionTag>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_exported_function_data(
        __u: Ptr<unique_ptr<TqWasmExportedFunctionData, default_delete<TqWasmExportedFunctionData>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_fast_api_call_data(
        __u: Ptr<unique_ptr<TqWasmFastApiCallData, default_delete<TqWasmFastApiCallData>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_func_ref(
        __u: Ptr<unique_ptr<TqWasmFuncRef, default_delete<TqWasmFuncRef>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_function_data(
        __u: Ptr<unique_ptr<TqWasmFunctionData, default_delete<TqWasmFunctionData>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_global_object(
        __u: Ptr<unique_ptr<TqWasmGlobalObject, default_delete<TqWasmGlobalObject>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_import_data(
        __u: Ptr<unique_ptr<TqWasmImportData, default_delete<TqWasmImportData>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_instance_object(
        __u: Ptr<unique_ptr<TqWasmInstanceObject, default_delete<TqWasmInstanceObject>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_internal_function(
        __u: Ptr<unique_ptr<TqWasmInternalFunction, default_delete<TqWasmInternalFunction>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_memory_object(
        __u: Ptr<unique_ptr<TqWasmMemoryObject, default_delete<TqWasmMemoryObject>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_module_object(
        __u: Ptr<unique_ptr<TqWasmModuleObject, default_delete<TqWasmModuleObject>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_object(
        __u: Ptr<unique_ptr<TqWasmObject, default_delete<TqWasmObject>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_resume_data(
        __u: Ptr<unique_ptr<TqWasmResumeData, default_delete<TqWasmResumeData>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_stack_object(
        __u: Ptr<unique_ptr<TqWasmStackObject, default_delete<TqWasmStackObject>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_string_view_iter(
        __u: Ptr<unique_ptr<TqWasmStringViewIter, default_delete<TqWasmStringViewIter>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_struct(
        __u: Ptr<unique_ptr<TqWasmStruct, default_delete<TqWasmStruct>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_suspender_object(
        __u: Ptr<unique_ptr<TqWasmSuspenderObject, default_delete<TqWasmSuspenderObject>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_suspending_object(
        __u: Ptr<unique_ptr<TqWasmSuspendingObject, default_delete<TqWasmSuspendingObject>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_table_object(
        __u: Ptr<unique_ptr<TqWasmTableObject, default_delete<TqWasmTableObject>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_tag_object(
        __u: Ptr<unique_ptr<TqWasmTagObject, default_delete<TqWasmTagObject>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_type_info(
        __u: Ptr<unique_ptr<TqWasmTypeInfo, default_delete<TqWasmTypeInfo>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_weak_array_list(
        __u: Ptr<unique_ptr<TqWeakArrayList, default_delete<TqWeakArrayList>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_weak_cell(__u: Ptr<unique_ptr<TqWeakCell, default_delete<TqWeakCell>>>) -> Self {
        let this = Self { __ptr: __u.release().base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_weak_fixed_array(
        __u: Ptr<unique_ptr<TqWeakFixedArray, default_delete<TqWeakFixedArray>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_weak_homomorphic_fixed_array(
        __u: Ptr<unique_ptr<TqWeakHomomorphicFixedArray, default_delete<TqWeakHomomorphicFixedArray>>>,
    ) -> Self {
        let this = Self { __ptr: __u.release().base.base.base.p(), _of: PhantomData };
        _ = default_delete::<TqObject>::new(*__u.get_deleter());
        this
    }
}

impl rt::Destroy for unique_ptr<ObjectPropertiesResult, default_delete<ObjectPropertiesResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ObjectPropertiesResult, default_delete<ObjectPropertiesResult>>) {
        unique_ptr::<ObjectPropertiesResult, default_delete<ObjectPropertiesResult>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<ObjectProperty, default_delete<ObjectProperty>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ObjectProperty, default_delete<ObjectProperty>>) {
        unique_ptr::<ObjectProperty, default_delete<ObjectProperty>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<StackFrameResult, default_delete<StackFrameResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StackFrameResult, default_delete<StackFrameResult>>) {
        unique_ptr::<StackFrameResult, default_delete<StackFrameResult>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<StructProperty, default_delete<StructProperty>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StructProperty, default_delete<StructProperty>>) {
        unique_ptr::<StructProperty, default_delete<StructProperty>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqAccessCheckInfo, default_delete<TqAccessCheckInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqAccessCheckInfo, default_delete<TqAccessCheckInfo>>) {
        unique_ptr::<TqAccessCheckInfo, default_delete<TqAccessCheckInfo>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqAccessorInfo, default_delete<TqAccessorInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqAccessorInfo, default_delete<TqAccessorInfo>>) {
        unique_ptr::<TqAccessorInfo, default_delete<TqAccessorInfo>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqAliasedArgumentsEntry, default_delete<TqAliasedArgumentsEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqAliasedArgumentsEntry, default_delete<TqAliasedArgumentsEntry>>) {
        unique_ptr::<TqAliasedArgumentsEntry, default_delete<TqAliasedArgumentsEntry>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqArrayBoilerplateDescription, default_delete<TqArrayBoilerplateDescription>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TqArrayBoilerplateDescription, default_delete<TqArrayBoilerplateDescription>>,
    ) {
        unique_ptr::<TqArrayBoilerplateDescription, default_delete<TqArrayBoilerplateDescription>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqArrayList, default_delete<TqArrayList>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqArrayList, default_delete<TqArrayList>>) {
        unique_ptr::<TqArrayList, default_delete<TqArrayList>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqAsyncGeneratorRequest, default_delete<TqAsyncGeneratorRequest>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqAsyncGeneratorRequest, default_delete<TqAsyncGeneratorRequest>>) {
        unique_ptr::<TqAsyncGeneratorRequest, default_delete<TqAsyncGeneratorRequest>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqAsyncResumeTask, default_delete<TqAsyncResumeTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqAsyncResumeTask, default_delete<TqAsyncResumeTask>>) {
        unique_ptr::<TqAsyncResumeTask, default_delete<TqAsyncResumeTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqAtomRegExpData, default_delete<TqAtomRegExpData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqAtomRegExpData, default_delete<TqAtomRegExpData>>) {
        unique_ptr::<TqAtomRegExpData, default_delete<TqAtomRegExpData>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqBreakPoint, default_delete<TqBreakPoint>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqBreakPoint, default_delete<TqBreakPoint>>) {
        unique_ptr::<TqBreakPoint, default_delete<TqBreakPoint>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqBreakPointInfo, default_delete<TqBreakPointInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqBreakPointInfo, default_delete<TqBreakPointInfo>>) {
        unique_ptr::<TqBreakPointInfo, default_delete<TqBreakPointInfo>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqByteArray, default_delete<TqByteArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqByteArray, default_delete<TqByteArray>>) {
        unique_ptr::<TqByteArray, default_delete<TqByteArray>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqBytecodeArray, default_delete<TqBytecodeArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqBytecodeArray, default_delete<TqBytecodeArray>>) {
        unique_ptr::<TqBytecodeArray, default_delete<TqBytecodeArray>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqBytecodeWrapper, default_delete<TqBytecodeWrapper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqBytecodeWrapper, default_delete<TqBytecodeWrapper>>) {
        unique_ptr::<TqBytecodeWrapper, default_delete<TqBytecodeWrapper>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqCallSiteInfo, default_delete<TqCallSiteInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqCallSiteInfo, default_delete<TqCallSiteInfo>>) {
        unique_ptr::<TqCallSiteInfo, default_delete<TqCallSiteInfo>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqCallableTask, default_delete<TqCallableTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqCallableTask, default_delete<TqCallableTask>>) {
        unique_ptr::<TqCallableTask, default_delete<TqCallableTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqCallbackTask, default_delete<TqCallbackTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqCallbackTask, default_delete<TqCallbackTask>>) {
        unique_ptr::<TqCallbackTask, default_delete<TqCallbackTask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqCell, default_delete<TqCell>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqCell, default_delete<TqCell>>) {
        unique_ptr::<TqCell, default_delete<TqCell>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqClassBoilerplate, default_delete<TqClassBoilerplate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqClassBoilerplate, default_delete<TqClassBoilerplate>>) {
        unique_ptr::<TqClassBoilerplate, default_delete<TqClassBoilerplate>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqClosureFeedbackCellArray, default_delete<TqClosureFeedbackCellArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqClosureFeedbackCellArray, default_delete<TqClosureFeedbackCellArray>>) {
        unique_ptr::<TqClosureFeedbackCellArray, default_delete<TqClosureFeedbackCellArray>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqConsString, default_delete<TqConsString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqConsString, default_delete<TqConsString>>) {
        unique_ptr::<TqConsString, default_delete<TqConsString>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqContext, default_delete<TqContext>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqContext, default_delete<TqContext>>) {
        unique_ptr::<TqContext, default_delete<TqContext>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqContextCell, default_delete<TqContextCell>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqContextCell, default_delete<TqContextCell>>) {
        unique_ptr::<TqContextCell, default_delete<TqContextCell>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqCoverageInfo, default_delete<TqCoverageInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqCoverageInfo, default_delete<TqCoverageInfo>>) {
        unique_ptr::<TqCoverageInfo, default_delete<TqCoverageInfo>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqCppGCManagedBase, default_delete<TqCppGCManagedBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqCppGCManagedBase, default_delete<TqCppGCManagedBase>>) {
        unique_ptr::<TqCppGCManagedBase, default_delete<TqCppGCManagedBase>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqCppHeapExternalObject, default_delete<TqCppHeapExternalObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqCppHeapExternalObject, default_delete<TqCppHeapExternalObject>>) {
        unique_ptr::<TqCppHeapExternalObject, default_delete<TqCppHeapExternalObject>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqDataHandler, default_delete<TqDataHandler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqDataHandler, default_delete<TqDataHandler>>) {
        unique_ptr::<TqDataHandler, default_delete<TqDataHandler>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqDebugInfo, default_delete<TqDebugInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqDebugInfo, default_delete<TqDebugInfo>>) {
        unique_ptr::<TqDebugInfo, default_delete<TqDebugInfo>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqDebugScriptScopeInfo, default_delete<TqDebugScriptScopeInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqDebugScriptScopeInfo, default_delete<TqDebugScriptScopeInfo>>) {
        unique_ptr::<TqDebugScriptScopeInfo, default_delete<TqDebugScriptScopeInfo>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqDescriptorArray, default_delete<TqDescriptorArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqDescriptorArray, default_delete<TqDescriptorArray>>) {
        unique_ptr::<TqDescriptorArray, default_delete<TqDescriptorArray>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqDictionaryTemplateInfo, default_delete<TqDictionaryTemplateInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqDictionaryTemplateInfo, default_delete<TqDictionaryTemplateInfo>>) {
        unique_ptr::<TqDictionaryTemplateInfo, default_delete<TqDictionaryTemplateInfo>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqEmbedderDataArray, default_delete<TqEmbedderDataArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqEmbedderDataArray, default_delete<TqEmbedderDataArray>>) {
        unique_ptr::<TqEmbedderDataArray, default_delete<TqEmbedderDataArray>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqEnumCache, default_delete<TqEnumCache>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqEnumCache, default_delete<TqEnumCache>>) {
        unique_ptr::<TqEnumCache, default_delete<TqEnumCache>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqErrorStackData, default_delete<TqErrorStackData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqErrorStackData, default_delete<TqErrorStackData>>) {
        unique_ptr::<TqErrorStackData, default_delete<TqErrorStackData>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqExposedTrustedObject, default_delete<TqExposedTrustedObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqExposedTrustedObject, default_delete<TqExposedTrustedObject>>) {
        unique_ptr::<TqExposedTrustedObject, default_delete<TqExposedTrustedObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqExternalOneByteString, default_delete<TqExternalOneByteString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqExternalOneByteString, default_delete<TqExternalOneByteString>>) {
        unique_ptr::<TqExternalOneByteString, default_delete<TqExternalOneByteString>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqExternalTwoByteString, default_delete<TqExternalTwoByteString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqExternalTwoByteString, default_delete<TqExternalTwoByteString>>) {
        unique_ptr::<TqExternalTwoByteString, default_delete<TqExternalTwoByteString>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqFeedbackCell, default_delete<TqFeedbackCell>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqFeedbackCell, default_delete<TqFeedbackCell>>) {
        unique_ptr::<TqFeedbackCell, default_delete<TqFeedbackCell>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqFeedbackMetadata, default_delete<TqFeedbackMetadata>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqFeedbackMetadata, default_delete<TqFeedbackMetadata>>) {
        unique_ptr::<TqFeedbackMetadata, default_delete<TqFeedbackMetadata>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqFeedbackVector, default_delete<TqFeedbackVector>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqFeedbackVector, default_delete<TqFeedbackVector>>) {
        unique_ptr::<TqFeedbackVector, default_delete<TqFeedbackVector>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqFixedArray, default_delete<TqFixedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqFixedArray, default_delete<TqFixedArray>>) {
        unique_ptr::<TqFixedArray, default_delete<TqFixedArray>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqFixedArrayBase, default_delete<TqFixedArrayBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqFixedArrayBase, default_delete<TqFixedArrayBase>>) {
        unique_ptr::<TqFixedArrayBase, default_delete<TqFixedArrayBase>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqFixedDoubleArray, default_delete<TqFixedDoubleArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqFixedDoubleArray, default_delete<TqFixedDoubleArray>>) {
        unique_ptr::<TqFixedDoubleArray, default_delete<TqFixedDoubleArray>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqForInEnumeratorHolder, default_delete<TqForInEnumeratorHolder>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqForInEnumeratorHolder, default_delete<TqForInEnumeratorHolder>>) {
        unique_ptr::<TqForInEnumeratorHolder, default_delete<TqForInEnumeratorHolder>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqForeign, default_delete<TqForeign>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqForeign, default_delete<TqForeign>>) {
        unique_ptr::<TqForeign, default_delete<TqForeign>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqFunctionTemplateInfo, default_delete<TqFunctionTemplateInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqFunctionTemplateInfo, default_delete<TqFunctionTemplateInfo>>) {
        unique_ptr::<TqFunctionTemplateInfo, default_delete<TqFunctionTemplateInfo>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqFunctionTemplateRareData, default_delete<TqFunctionTemplateRareData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqFunctionTemplateRareData, default_delete<TqFunctionTemplateRareData>>) {
        unique_ptr::<TqFunctionTemplateRareData, default_delete<TqFunctionTemplateRareData>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqHeapNumber, default_delete<TqHeapNumber>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqHeapNumber, default_delete<TqHeapNumber>>) {
        unique_ptr::<TqHeapNumber, default_delete<TqHeapNumber>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqHeapObject, default_delete<TqHeapObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqHeapObject, default_delete<TqHeapObject>>) {
        unique_ptr::<TqHeapObject, default_delete<TqHeapObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqInterceptorInfo, default_delete<TqInterceptorInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqInterceptorInfo, default_delete<TqInterceptorInfo>>) {
        unique_ptr::<TqInterceptorInfo, default_delete<TqInterceptorInfo>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqInterpreterData, default_delete<TqInterpreterData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqInterpreterData, default_delete<TqInterpreterData>>) {
        unique_ptr::<TqInterpreterData, default_delete<TqInterpreterData>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqIrRegExpData, default_delete<TqIrRegExpData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqIrRegExpData, default_delete<TqIrRegExpData>>) {
        unique_ptr::<TqIrRegExpData, default_delete<TqIrRegExpData>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSAPIObjectWithEmbedderSlots, default_delete<TqJSAPIObjectWithEmbedderSlots>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TqJSAPIObjectWithEmbedderSlots, default_delete<TqJSAPIObjectWithEmbedderSlots>>,
    ) {
        unique_ptr::<TqJSAPIObjectWithEmbedderSlots, default_delete<TqJSAPIObjectWithEmbedderSlots>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSArgumentsObject, default_delete<TqJSArgumentsObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSArgumentsObject, default_delete<TqJSArgumentsObject>>) {
        unique_ptr::<TqJSArgumentsObject, default_delete<TqJSArgumentsObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSArray, default_delete<TqJSArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSArray, default_delete<TqJSArray>>) {
        unique_ptr::<TqJSArray, default_delete<TqJSArray>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSArrayBuffer, default_delete<TqJSArrayBuffer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSArrayBuffer, default_delete<TqJSArrayBuffer>>) {
        unique_ptr::<TqJSArrayBuffer, default_delete<TqJSArrayBuffer>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSArrayBufferView, default_delete<TqJSArrayBufferView>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSArrayBufferView, default_delete<TqJSArrayBufferView>>) {
        unique_ptr::<TqJSArrayBufferView, default_delete<TqJSArrayBufferView>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSArrayIterator, default_delete<TqJSArrayIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSArrayIterator, default_delete<TqJSArrayIterator>>) {
        unique_ptr::<TqJSArrayIterator, default_delete<TqJSArrayIterator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSAsyncDisposableStack, default_delete<TqJSAsyncDisposableStack>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSAsyncDisposableStack, default_delete<TqJSAsyncDisposableStack>>) {
        unique_ptr::<TqJSAsyncDisposableStack, default_delete<TqJSAsyncDisposableStack>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSAsyncFromSyncIterator, default_delete<TqJSAsyncFromSyncIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSAsyncFromSyncIterator, default_delete<TqJSAsyncFromSyncIterator>>) {
        unique_ptr::<TqJSAsyncFromSyncIterator, default_delete<TqJSAsyncFromSyncIterator>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSAsyncFunctionObject, default_delete<TqJSAsyncFunctionObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSAsyncFunctionObject, default_delete<TqJSAsyncFunctionObject>>) {
        unique_ptr::<TqJSAsyncFunctionObject, default_delete<TqJSAsyncFunctionObject>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSAsyncGeneratorObject, default_delete<TqJSAsyncGeneratorObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSAsyncGeneratorObject, default_delete<TqJSAsyncGeneratorObject>>) {
        unique_ptr::<TqJSAsyncGeneratorObject, default_delete<TqJSAsyncGeneratorObject>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSBoundFunction, default_delete<TqJSBoundFunction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSBoundFunction, default_delete<TqJSBoundFunction>>) {
        unique_ptr::<TqJSBoundFunction, default_delete<TqJSBoundFunction>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSCollator, default_delete<TqJSCollator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSCollator, default_delete<TqJSCollator>>) {
        unique_ptr::<TqJSCollator, default_delete<TqJSCollator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSCollection, default_delete<TqJSCollection>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSCollection, default_delete<TqJSCollection>>) {
        unique_ptr::<TqJSCollection, default_delete<TqJSCollection>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSCollectionIterator, default_delete<TqJSCollectionIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSCollectionIterator, default_delete<TqJSCollectionIterator>>) {
        unique_ptr::<TqJSCollectionIterator, default_delete<TqJSCollectionIterator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSCustomElementsObject, default_delete<TqJSCustomElementsObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSCustomElementsObject, default_delete<TqJSCustomElementsObject>>) {
        unique_ptr::<TqJSCustomElementsObject, default_delete<TqJSCustomElementsObject>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSDataView, default_delete<TqJSDataView>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSDataView, default_delete<TqJSDataView>>) {
        unique_ptr::<TqJSDataView, default_delete<TqJSDataView>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSDataViewOrRabGsabDataView, default_delete<TqJSDataViewOrRabGsabDataView>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TqJSDataViewOrRabGsabDataView, default_delete<TqJSDataViewOrRabGsabDataView>>,
    ) {
        unique_ptr::<TqJSDataViewOrRabGsabDataView, default_delete<TqJSDataViewOrRabGsabDataView>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSDate, default_delete<TqJSDate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSDate, default_delete<TqJSDate>>) {
        unique_ptr::<TqJSDate, default_delete<TqJSDate>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSDateTimeFormat, default_delete<TqJSDateTimeFormat>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSDateTimeFormat, default_delete<TqJSDateTimeFormat>>) {
        unique_ptr::<TqJSDateTimeFormat, default_delete<TqJSDateTimeFormat>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSDeferredModuleNamespace, default_delete<TqJSDeferredModuleNamespace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSDeferredModuleNamespace, default_delete<TqJSDeferredModuleNamespace>>) {
        unique_ptr::<TqJSDeferredModuleNamespace, default_delete<TqJSDeferredModuleNamespace>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSDetachedTypedArray, default_delete<TqJSDetachedTypedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSDetachedTypedArray, default_delete<TqJSDetachedTypedArray>>) {
        unique_ptr::<TqJSDetachedTypedArray, default_delete<TqJSDetachedTypedArray>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSDisplayNames, default_delete<TqJSDisplayNames>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSDisplayNames, default_delete<TqJSDisplayNames>>) {
        unique_ptr::<TqJSDisplayNames, default_delete<TqJSDisplayNames>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSDisposableStackBase, default_delete<TqJSDisposableStackBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSDisposableStackBase, default_delete<TqJSDisposableStackBase>>) {
        unique_ptr::<TqJSDisposableStackBase, default_delete<TqJSDisposableStackBase>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSDurationFormat, default_delete<TqJSDurationFormat>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSDurationFormat, default_delete<TqJSDurationFormat>>) {
        unique_ptr::<TqJSDurationFormat, default_delete<TqJSDurationFormat>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSExternalObject, default_delete<TqJSExternalObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSExternalObject, default_delete<TqJSExternalObject>>) {
        unique_ptr::<TqJSExternalObject, default_delete<TqJSExternalObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSFinalizationRegistry, default_delete<TqJSFinalizationRegistry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSFinalizationRegistry, default_delete<TqJSFinalizationRegistry>>) {
        unique_ptr::<TqJSFinalizationRegistry, default_delete<TqJSFinalizationRegistry>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSFunction, default_delete<TqJSFunction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSFunction, default_delete<TqJSFunction>>) {
        unique_ptr::<TqJSFunction, default_delete<TqJSFunction>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<
        TqJSFunctionOrBoundFunctionOrWrappedFunction,
        default_delete<TqJSFunctionOrBoundFunctionOrWrappedFunction>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            TqJSFunctionOrBoundFunctionOrWrappedFunction,
            default_delete<TqJSFunctionOrBoundFunctionOrWrappedFunction>,
        >,
    ) {
        unique_ptr::<
            TqJSFunctionOrBoundFunctionOrWrappedFunction,
            default_delete<TqJSFunctionOrBoundFunctionOrWrappedFunction>,
        >::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSFunctionWithPrototype, default_delete<TqJSFunctionWithPrototype>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSFunctionWithPrototype, default_delete<TqJSFunctionWithPrototype>>) {
        unique_ptr::<TqJSFunctionWithPrototype, default_delete<TqJSFunctionWithPrototype>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSFunctionWithoutPrototype, default_delete<TqJSFunctionWithoutPrototype>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TqJSFunctionWithoutPrototype, default_delete<TqJSFunctionWithoutPrototype>>,
    ) {
        unique_ptr::<TqJSFunctionWithoutPrototype, default_delete<TqJSFunctionWithoutPrototype>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSGeneratorObject, default_delete<TqJSGeneratorObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSGeneratorObject, default_delete<TqJSGeneratorObject>>) {
        unique_ptr::<TqJSGeneratorObject, default_delete<TqJSGeneratorObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSGlobalObject, default_delete<TqJSGlobalObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSGlobalObject, default_delete<TqJSGlobalObject>>) {
        unique_ptr::<TqJSGlobalObject, default_delete<TqJSGlobalObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSGlobalProxy, default_delete<TqJSGlobalProxy>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSGlobalProxy, default_delete<TqJSGlobalProxy>>) {
        unique_ptr::<TqJSGlobalProxy, default_delete<TqJSGlobalProxy>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSIteratorConcatHelper, default_delete<TqJSIteratorConcatHelper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSIteratorConcatHelper, default_delete<TqJSIteratorConcatHelper>>) {
        unique_ptr::<TqJSIteratorConcatHelper, default_delete<TqJSIteratorConcatHelper>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSIteratorDropHelper, default_delete<TqJSIteratorDropHelper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSIteratorDropHelper, default_delete<TqJSIteratorDropHelper>>) {
        unique_ptr::<TqJSIteratorDropHelper, default_delete<TqJSIteratorDropHelper>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSIteratorFilterHelper, default_delete<TqJSIteratorFilterHelper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSIteratorFilterHelper, default_delete<TqJSIteratorFilterHelper>>) {
        unique_ptr::<TqJSIteratorFilterHelper, default_delete<TqJSIteratorFilterHelper>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSIteratorFlatMapHelper, default_delete<TqJSIteratorFlatMapHelper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSIteratorFlatMapHelper, default_delete<TqJSIteratorFlatMapHelper>>) {
        unique_ptr::<TqJSIteratorFlatMapHelper, default_delete<TqJSIteratorFlatMapHelper>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSIteratorHelper, default_delete<TqJSIteratorHelper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSIteratorHelper, default_delete<TqJSIteratorHelper>>) {
        unique_ptr::<TqJSIteratorHelper, default_delete<TqJSIteratorHelper>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSIteratorHelperSimple, default_delete<TqJSIteratorHelperSimple>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSIteratorHelperSimple, default_delete<TqJSIteratorHelperSimple>>) {
        unique_ptr::<TqJSIteratorHelperSimple, default_delete<TqJSIteratorHelperSimple>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSIteratorMapHelper, default_delete<TqJSIteratorMapHelper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSIteratorMapHelper, default_delete<TqJSIteratorMapHelper>>) {
        unique_ptr::<TqJSIteratorMapHelper, default_delete<TqJSIteratorMapHelper>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSIteratorTakeHelper, default_delete<TqJSIteratorTakeHelper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSIteratorTakeHelper, default_delete<TqJSIteratorTakeHelper>>) {
        unique_ptr::<TqJSIteratorTakeHelper, default_delete<TqJSIteratorTakeHelper>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSIteratorZipHelper, default_delete<TqJSIteratorZipHelper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSIteratorZipHelper, default_delete<TqJSIteratorZipHelper>>) {
        unique_ptr::<TqJSIteratorZipHelper, default_delete<TqJSIteratorZipHelper>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSIteratorZipKeyedHelper, default_delete<TqJSIteratorZipKeyedHelper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSIteratorZipKeyedHelper, default_delete<TqJSIteratorZipKeyedHelper>>) {
        unique_ptr::<TqJSIteratorZipKeyedHelper, default_delete<TqJSIteratorZipKeyedHelper>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSListFormat, default_delete<TqJSListFormat>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSListFormat, default_delete<TqJSListFormat>>) {
        unique_ptr::<TqJSListFormat, default_delete<TqJSListFormat>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSLocale, default_delete<TqJSLocale>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSLocale, default_delete<TqJSLocale>>) {
        unique_ptr::<TqJSLocale, default_delete<TqJSLocale>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSMap, default_delete<TqJSMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSMap, default_delete<TqJSMap>>) {
        unique_ptr::<TqJSMap, default_delete<TqJSMap>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSMapIterator, default_delete<TqJSMapIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSMapIterator, default_delete<TqJSMapIterator>>) {
        unique_ptr::<TqJSMapIterator, default_delete<TqJSMapIterator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSMessageObject, default_delete<TqJSMessageObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSMessageObject, default_delete<TqJSMessageObject>>) {
        unique_ptr::<TqJSMessageObject, default_delete<TqJSMessageObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSModuleNamespace, default_delete<TqJSModuleNamespace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSModuleNamespace, default_delete<TqJSModuleNamespace>>) {
        unique_ptr::<TqJSModuleNamespace, default_delete<TqJSModuleNamespace>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSNumberFormat, default_delete<TqJSNumberFormat>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSNumberFormat, default_delete<TqJSNumberFormat>>) {
        unique_ptr::<TqJSNumberFormat, default_delete<TqJSNumberFormat>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSObject, default_delete<TqJSObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSObject, default_delete<TqJSObject>>) {
        unique_ptr::<TqJSObject, default_delete<TqJSObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSObjectWithEmbedderSlots, default_delete<TqJSObjectWithEmbedderSlots>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSObjectWithEmbedderSlots, default_delete<TqJSObjectWithEmbedderSlots>>) {
        unique_ptr::<TqJSObjectWithEmbedderSlots, default_delete<TqJSObjectWithEmbedderSlots>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSPluralRules, default_delete<TqJSPluralRules>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSPluralRules, default_delete<TqJSPluralRules>>) {
        unique_ptr::<TqJSPluralRules, default_delete<TqJSPluralRules>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSPrimitiveWrapper, default_delete<TqJSPrimitiveWrapper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSPrimitiveWrapper, default_delete<TqJSPrimitiveWrapper>>) {
        unique_ptr::<TqJSPrimitiveWrapper, default_delete<TqJSPrimitiveWrapper>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSPromise, default_delete<TqJSPromise>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSPromise, default_delete<TqJSPromise>>) {
        unique_ptr::<TqJSPromise, default_delete<TqJSPromise>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSProxy, default_delete<TqJSProxy>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSProxy, default_delete<TqJSProxy>>) {
        unique_ptr::<TqJSProxy, default_delete<TqJSProxy>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSRabGsabDataView, default_delete<TqJSRabGsabDataView>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSRabGsabDataView, default_delete<TqJSRabGsabDataView>>) {
        unique_ptr::<TqJSRabGsabDataView, default_delete<TqJSRabGsabDataView>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSRawJson, default_delete<TqJSRawJson>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSRawJson, default_delete<TqJSRawJson>>) {
        unique_ptr::<TqJSRawJson, default_delete<TqJSRawJson>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSReceiver, default_delete<TqJSReceiver>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSReceiver, default_delete<TqJSReceiver>>) {
        unique_ptr::<TqJSReceiver, default_delete<TqJSReceiver>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSRegExp, default_delete<TqJSRegExp>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSRegExp, default_delete<TqJSRegExp>>) {
        unique_ptr::<TqJSRegExp, default_delete<TqJSRegExp>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSRegExpStringIterator, default_delete<TqJSRegExpStringIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSRegExpStringIterator, default_delete<TqJSRegExpStringIterator>>) {
        unique_ptr::<TqJSRegExpStringIterator, default_delete<TqJSRegExpStringIterator>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSRelativeTimeFormat, default_delete<TqJSRelativeTimeFormat>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSRelativeTimeFormat, default_delete<TqJSRelativeTimeFormat>>) {
        unique_ptr::<TqJSRelativeTimeFormat, default_delete<TqJSRelativeTimeFormat>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSSegmentIterator, default_delete<TqJSSegmentIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSSegmentIterator, default_delete<TqJSSegmentIterator>>) {
        unique_ptr::<TqJSSegmentIterator, default_delete<TqJSSegmentIterator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSSegmenter, default_delete<TqJSSegmenter>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSSegmenter, default_delete<TqJSSegmenter>>) {
        unique_ptr::<TqJSSegmenter, default_delete<TqJSSegmenter>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSSegments, default_delete<TqJSSegments>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSSegments, default_delete<TqJSSegments>>) {
        unique_ptr::<TqJSSegments, default_delete<TqJSSegments>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSSet, default_delete<TqJSSet>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSSet, default_delete<TqJSSet>>) {
        unique_ptr::<TqJSSet, default_delete<TqJSSet>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSSetIterator, default_delete<TqJSSetIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSSetIterator, default_delete<TqJSSetIterator>>) {
        unique_ptr::<TqJSSetIterator, default_delete<TqJSSetIterator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSShadowRealm, default_delete<TqJSShadowRealm>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSShadowRealm, default_delete<TqJSShadowRealm>>) {
        unique_ptr::<TqJSShadowRealm, default_delete<TqJSShadowRealm>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSSpecialObject, default_delete<TqJSSpecialObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSSpecialObject, default_delete<TqJSSpecialObject>>) {
        unique_ptr::<TqJSSpecialObject, default_delete<TqJSSpecialObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSStringIterator, default_delete<TqJSStringIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSStringIterator, default_delete<TqJSStringIterator>>) {
        unique_ptr::<TqJSStringIterator, default_delete<TqJSStringIterator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSSyncDisposableStack, default_delete<TqJSSyncDisposableStack>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSSyncDisposableStack, default_delete<TqJSSyncDisposableStack>>) {
        unique_ptr::<TqJSSyncDisposableStack, default_delete<TqJSSyncDisposableStack>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSTemporalDuration, default_delete<TqJSTemporalDuration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSTemporalDuration, default_delete<TqJSTemporalDuration>>) {
        unique_ptr::<TqJSTemporalDuration, default_delete<TqJSTemporalDuration>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSTemporalInstant, default_delete<TqJSTemporalInstant>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSTemporalInstant, default_delete<TqJSTemporalInstant>>) {
        unique_ptr::<TqJSTemporalInstant, default_delete<TqJSTemporalInstant>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSTemporalPlainDate, default_delete<TqJSTemporalPlainDate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSTemporalPlainDate, default_delete<TqJSTemporalPlainDate>>) {
        unique_ptr::<TqJSTemporalPlainDate, default_delete<TqJSTemporalPlainDate>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSTemporalPlainDateTime, default_delete<TqJSTemporalPlainDateTime>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSTemporalPlainDateTime, default_delete<TqJSTemporalPlainDateTime>>) {
        unique_ptr::<TqJSTemporalPlainDateTime, default_delete<TqJSTemporalPlainDateTime>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSTemporalPlainMonthDay, default_delete<TqJSTemporalPlainMonthDay>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSTemporalPlainMonthDay, default_delete<TqJSTemporalPlainMonthDay>>) {
        unique_ptr::<TqJSTemporalPlainMonthDay, default_delete<TqJSTemporalPlainMonthDay>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSTemporalPlainTime, default_delete<TqJSTemporalPlainTime>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSTemporalPlainTime, default_delete<TqJSTemporalPlainTime>>) {
        unique_ptr::<TqJSTemporalPlainTime, default_delete<TqJSTemporalPlainTime>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSTemporalPlainYearMonth, default_delete<TqJSTemporalPlainYearMonth>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSTemporalPlainYearMonth, default_delete<TqJSTemporalPlainYearMonth>>) {
        unique_ptr::<TqJSTemporalPlainYearMonth, default_delete<TqJSTemporalPlainYearMonth>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSTemporalZonedDateTime, default_delete<TqJSTemporalZonedDateTime>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSTemporalZonedDateTime, default_delete<TqJSTemporalZonedDateTime>>) {
        unique_ptr::<TqJSTemporalZonedDateTime, default_delete<TqJSTemporalZonedDateTime>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSTypedArray, default_delete<TqJSTypedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSTypedArray, default_delete<TqJSTypedArray>>) {
        unique_ptr::<TqJSTypedArray, default_delete<TqJSTypedArray>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSV8BreakIterator, default_delete<TqJSV8BreakIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSV8BreakIterator, default_delete<TqJSV8BreakIterator>>) {
        unique_ptr::<TqJSV8BreakIterator, default_delete<TqJSV8BreakIterator>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSValidIteratorWrapper, default_delete<TqJSValidIteratorWrapper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSValidIteratorWrapper, default_delete<TqJSValidIteratorWrapper>>) {
        unique_ptr::<TqJSValidIteratorWrapper, default_delete<TqJSValidIteratorWrapper>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSWeakCollection, default_delete<TqJSWeakCollection>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSWeakCollection, default_delete<TqJSWeakCollection>>) {
        unique_ptr::<TqJSWeakCollection, default_delete<TqJSWeakCollection>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSWeakMap, default_delete<TqJSWeakMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSWeakMap, default_delete<TqJSWeakMap>>) {
        unique_ptr::<TqJSWeakMap, default_delete<TqJSWeakMap>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSWeakRef, default_delete<TqJSWeakRef>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSWeakRef, default_delete<TqJSWeakRef>>) {
        unique_ptr::<TqJSWeakRef, default_delete<TqJSWeakRef>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSWeakSet, default_delete<TqJSWeakSet>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSWeakSet, default_delete<TqJSWeakSet>>) {
        unique_ptr::<TqJSWeakSet, default_delete<TqJSWeakSet>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqJSWrappedFunction, default_delete<TqJSWrappedFunction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSWrappedFunction, default_delete<TqJSWrappedFunction>>) {
        unique_ptr::<TqJSWrappedFunction, default_delete<TqJSWrappedFunction>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqMap, default_delete<TqMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqMap, default_delete<TqMap>>) {
        unique_ptr::<TqMap, default_delete<TqMap>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqMegaDomHandler, default_delete<TqMegaDomHandler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqMegaDomHandler, default_delete<TqMegaDomHandler>>) {
        unique_ptr::<TqMegaDomHandler, default_delete<TqMegaDomHandler>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqMicrotask, default_delete<TqMicrotask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqMicrotask, default_delete<TqMicrotask>>) {
        unique_ptr::<TqMicrotask, default_delete<TqMicrotask>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqModule, default_delete<TqModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqModule, default_delete<TqModule>>) {
        unique_ptr::<TqModule, default_delete<TqModule>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqModuleRequest, default_delete<TqModuleRequest>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqModuleRequest, default_delete<TqModuleRequest>>) {
        unique_ptr::<TqModuleRequest, default_delete<TqModuleRequest>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqName, default_delete<TqName>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqName, default_delete<TqName>>) {
        unique_ptr::<TqName, default_delete<TqName>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqObject, default_delete<TqObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqObject, default_delete<TqObject>>) {
        unique_ptr::<TqObject, default_delete<TqObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqObjectBoilerplateDescription, default_delete<TqObjectBoilerplateDescription>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TqObjectBoilerplateDescription, default_delete<TqObjectBoilerplateDescription>>,
    ) {
        unique_ptr::<TqObjectBoilerplateDescription, default_delete<TqObjectBoilerplateDescription>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqObjectTemplateInfo, default_delete<TqObjectTemplateInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqObjectTemplateInfo, default_delete<TqObjectTemplateInfo>>) {
        unique_ptr::<TqObjectTemplateInfo, default_delete<TqObjectTemplateInfo>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqOddball, default_delete<TqOddball>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqOddball, default_delete<TqOddball>>) {
        unique_ptr::<TqOddball, default_delete<TqOddball>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqOnHeapBasicBlockProfilerData, default_delete<TqOnHeapBasicBlockProfilerData>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TqOnHeapBasicBlockProfilerData, default_delete<TqOnHeapBasicBlockProfilerData>>,
    ) {
        unique_ptr::<TqOnHeapBasicBlockProfilerData, default_delete<TqOnHeapBasicBlockProfilerData>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqPreparseData, default_delete<TqPreparseData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqPreparseData, default_delete<TqPreparseData>>) {
        unique_ptr::<TqPreparseData, default_delete<TqPreparseData>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqPrimitiveHeapObject, default_delete<TqPrimitiveHeapObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqPrimitiveHeapObject, default_delete<TqPrimitiveHeapObject>>) {
        unique_ptr::<TqPrimitiveHeapObject, default_delete<TqPrimitiveHeapObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqPromiseCapability, default_delete<TqPromiseCapability>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqPromiseCapability, default_delete<TqPromiseCapability>>) {
        unique_ptr::<TqPromiseCapability, default_delete<TqPromiseCapability>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqPromiseFulfillReactionJobTask, default_delete<TqPromiseFulfillReactionJobTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TqPromiseFulfillReactionJobTask, default_delete<TqPromiseFulfillReactionJobTask>>,
    ) {
        unique_ptr::<TqPromiseFulfillReactionJobTask, default_delete<TqPromiseFulfillReactionJobTask>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqPromiseReaction, default_delete<TqPromiseReaction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqPromiseReaction, default_delete<TqPromiseReaction>>) {
        unique_ptr::<TqPromiseReaction, default_delete<TqPromiseReaction>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqPromiseReactionJobTask, default_delete<TqPromiseReactionJobTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqPromiseReactionJobTask, default_delete<TqPromiseReactionJobTask>>) {
        unique_ptr::<TqPromiseReactionJobTask, default_delete<TqPromiseReactionJobTask>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqPromiseRejectReactionJobTask, default_delete<TqPromiseRejectReactionJobTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TqPromiseRejectReactionJobTask, default_delete<TqPromiseRejectReactionJobTask>>,
    ) {
        unique_ptr::<TqPromiseRejectReactionJobTask, default_delete<TqPromiseRejectReactionJobTask>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqPromiseResolveThenableJobTask, default_delete<TqPromiseResolveThenableJobTask>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TqPromiseResolveThenableJobTask, default_delete<TqPromiseResolveThenableJobTask>>,
    ) {
        unique_ptr::<TqPromiseResolveThenableJobTask, default_delete<TqPromiseResolveThenableJobTask>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqPropertyArray, default_delete<TqPropertyArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqPropertyArray, default_delete<TqPropertyArray>>) {
        unique_ptr::<TqPropertyArray, default_delete<TqPropertyArray>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqPropertyCell, default_delete<TqPropertyCell>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqPropertyCell, default_delete<TqPropertyCell>>) {
        unique_ptr::<TqPropertyCell, default_delete<TqPropertyCell>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqPropertyDescriptorObject, default_delete<TqPropertyDescriptorObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqPropertyDescriptorObject, default_delete<TqPropertyDescriptorObject>>) {
        unique_ptr::<TqPropertyDescriptorObject, default_delete<TqPropertyDescriptorObject>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqProtectedFixedArray, default_delete<TqProtectedFixedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqProtectedFixedArray, default_delete<TqProtectedFixedArray>>) {
        unique_ptr::<TqProtectedFixedArray, default_delete<TqProtectedFixedArray>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqProtectedWeakFixedArray, default_delete<TqProtectedWeakFixedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqProtectedWeakFixedArray, default_delete<TqProtectedWeakFixedArray>>) {
        unique_ptr::<TqProtectedWeakFixedArray, default_delete<TqProtectedWeakFixedArray>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqPrototypeInfo, default_delete<TqPrototypeInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqPrototypeInfo, default_delete<TqPrototypeInfo>>) {
        unique_ptr::<TqPrototypeInfo, default_delete<TqPrototypeInfo>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqPrototypeSharedClosureInfo, default_delete<TqPrototypeSharedClosureInfo>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TqPrototypeSharedClosureInfo, default_delete<TqPrototypeSharedClosureInfo>>,
    ) {
        unique_ptr::<TqPrototypeSharedClosureInfo, default_delete<TqPrototypeSharedClosureInfo>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqRegExpBoilerplateDescription, default_delete<TqRegExpBoilerplateDescription>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TqRegExpBoilerplateDescription, default_delete<TqRegExpBoilerplateDescription>>,
    ) {
        unique_ptr::<TqRegExpBoilerplateDescription, default_delete<TqRegExpBoilerplateDescription>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqRegExpData, default_delete<TqRegExpData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqRegExpData, default_delete<TqRegExpData>>) {
        unique_ptr::<TqRegExpData, default_delete<TqRegExpData>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqRegExpDataWrapper, default_delete<TqRegExpDataWrapper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqRegExpDataWrapper, default_delete<TqRegExpDataWrapper>>) {
        unique_ptr::<TqRegExpDataWrapper, default_delete<TqRegExpDataWrapper>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqRegExpMatchInfo, default_delete<TqRegExpMatchInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqRegExpMatchInfo, default_delete<TqRegExpMatchInfo>>) {
        unique_ptr::<TqRegExpMatchInfo, default_delete<TqRegExpMatchInfo>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqScopeInfo, default_delete<TqScopeInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqScopeInfo, default_delete<TqScopeInfo>>) {
        unique_ptr::<TqScopeInfo, default_delete<TqScopeInfo>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqScript, default_delete<TqScript>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqScript, default_delete<TqScript>>) {
        unique_ptr::<TqScript, default_delete<TqScript>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqScriptContextTable, default_delete<TqScriptContextTable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqScriptContextTable, default_delete<TqScriptContextTable>>) {
        unique_ptr::<TqScriptContextTable, default_delete<TqScriptContextTable>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqScriptOrModule, default_delete<TqScriptOrModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqScriptOrModule, default_delete<TqScriptOrModule>>) {
        unique_ptr::<TqScriptOrModule, default_delete<TqScriptOrModule>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqSeqOneByteString, default_delete<TqSeqOneByteString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSeqOneByteString, default_delete<TqSeqOneByteString>>) {
        unique_ptr::<TqSeqOneByteString, default_delete<TqSeqOneByteString>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqSeqTwoByteString, default_delete<TqSeqTwoByteString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSeqTwoByteString, default_delete<TqSeqTwoByteString>>) {
        unique_ptr::<TqSeqTwoByteString, default_delete<TqSeqTwoByteString>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqSharedFunctionInfo, default_delete<TqSharedFunctionInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSharedFunctionInfo, default_delete<TqSharedFunctionInfo>>) {
        unique_ptr::<TqSharedFunctionInfo, default_delete<TqSharedFunctionInfo>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqSharedFunctionInfoWrapper, default_delete<TqSharedFunctionInfoWrapper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSharedFunctionInfoWrapper, default_delete<TqSharedFunctionInfoWrapper>>) {
        unique_ptr::<TqSharedFunctionInfoWrapper, default_delete<TqSharedFunctionInfoWrapper>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqSlicedString, default_delete<TqSlicedString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSlicedString, default_delete<TqSlicedString>>) {
        unique_ptr::<TqSlicedString, default_delete<TqSlicedString>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqSloppyArgumentsElements, default_delete<TqSloppyArgumentsElements>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSloppyArgumentsElements, default_delete<TqSloppyArgumentsElements>>) {
        unique_ptr::<TqSloppyArgumentsElements, default_delete<TqSloppyArgumentsElements>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqSmallOrderedHashMap, default_delete<TqSmallOrderedHashMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSmallOrderedHashMap, default_delete<TqSmallOrderedHashMap>>) {
        unique_ptr::<TqSmallOrderedHashMap, default_delete<TqSmallOrderedHashMap>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqSmallOrderedHashSet, default_delete<TqSmallOrderedHashSet>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSmallOrderedHashSet, default_delete<TqSmallOrderedHashSet>>) {
        unique_ptr::<TqSmallOrderedHashSet, default_delete<TqSmallOrderedHashSet>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqSmallOrderedHashTable, default_delete<TqSmallOrderedHashTable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSmallOrderedHashTable, default_delete<TqSmallOrderedHashTable>>) {
        unique_ptr::<TqSmallOrderedHashTable, default_delete<TqSmallOrderedHashTable>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqSmallOrderedNameDictionary, default_delete<TqSmallOrderedNameDictionary>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TqSmallOrderedNameDictionary, default_delete<TqSmallOrderedNameDictionary>>,
    ) {
        unique_ptr::<TqSmallOrderedNameDictionary, default_delete<TqSmallOrderedNameDictionary>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqSortState, default_delete<TqSortState>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSortState, default_delete<TqSortState>>) {
        unique_ptr::<TqSortState, default_delete<TqSortState>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqSourceTextModule, default_delete<TqSourceTextModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSourceTextModule, default_delete<TqSourceTextModule>>) {
        unique_ptr::<TqSourceTextModule, default_delete<TqSourceTextModule>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqSourceTextModuleInfoEntry, default_delete<TqSourceTextModuleInfoEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSourceTextModuleInfoEntry, default_delete<TqSourceTextModuleInfoEntry>>) {
        unique_ptr::<TqSourceTextModuleInfoEntry, default_delete<TqSourceTextModuleInfoEntry>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqStackFrameInfo, default_delete<TqStackFrameInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqStackFrameInfo, default_delete<TqStackFrameInfo>>) {
        unique_ptr::<TqStackFrameInfo, default_delete<TqStackFrameInfo>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqStackTraceInfo, default_delete<TqStackTraceInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqStackTraceInfo, default_delete<TqStackTraceInfo>>) {
        unique_ptr::<TqStackTraceInfo, default_delete<TqStackTraceInfo>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqString, default_delete<TqString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqString, default_delete<TqString>>) {
        unique_ptr::<TqString, default_delete<TqString>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqStruct, default_delete<TqStruct>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqStruct, default_delete<TqStruct>>) {
        unique_ptr::<TqStruct, default_delete<TqStruct>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqSwissNameDictionary, default_delete<TqSwissNameDictionary>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSwissNameDictionary, default_delete<TqSwissNameDictionary>>) {
        unique_ptr::<TqSwissNameDictionary, default_delete<TqSwissNameDictionary>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqSymbol, default_delete<TqSymbol>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSymbol, default_delete<TqSymbol>>) {
        unique_ptr::<TqSymbol, default_delete<TqSymbol>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqSyntheticModule, default_delete<TqSyntheticModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSyntheticModule, default_delete<TqSyntheticModule>>) {
        unique_ptr::<TqSyntheticModule, default_delete<TqSyntheticModule>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqTemplateInfo, default_delete<TqTemplateInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTemplateInfo, default_delete<TqTemplateInfo>>) {
        unique_ptr::<TqTemplateInfo, default_delete<TqTemplateInfo>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqTemplateInfoWithProperties, default_delete<TqTemplateInfoWithProperties>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TqTemplateInfoWithProperties, default_delete<TqTemplateInfoWithProperties>>,
    ) {
        unique_ptr::<TqTemplateInfoWithProperties, default_delete<TqTemplateInfoWithProperties>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqTemplateObjectDescription, default_delete<TqTemplateObjectDescription>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTemplateObjectDescription, default_delete<TqTemplateObjectDescription>>) {
        unique_ptr::<TqTemplateObjectDescription, default_delete<TqTemplateObjectDescription>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqThinString, default_delete<TqThinString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqThinString, default_delete<TqThinString>>) {
        unique_ptr::<TqThinString, default_delete<TqThinString>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqTrustedByteArray, default_delete<TqTrustedByteArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTrustedByteArray, default_delete<TqTrustedByteArray>>) {
        unique_ptr::<TqTrustedByteArray, default_delete<TqTrustedByteArray>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqTrustedFixedArray, default_delete<TqTrustedFixedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTrustedFixedArray, default_delete<TqTrustedFixedArray>>) {
        unique_ptr::<TqTrustedFixedArray, default_delete<TqTrustedFixedArray>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqTrustedFixedArrayBase, default_delete<TqTrustedFixedArrayBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTrustedFixedArrayBase, default_delete<TqTrustedFixedArrayBase>>) {
        unique_ptr::<TqTrustedFixedArrayBase, default_delete<TqTrustedFixedArrayBase>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqTrustedForeign, default_delete<TqTrustedForeign>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTrustedForeign, default_delete<TqTrustedForeign>>) {
        unique_ptr::<TqTrustedForeign, default_delete<TqTrustedForeign>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqTrustedObject, default_delete<TqTrustedObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTrustedObject, default_delete<TqTrustedObject>>) {
        unique_ptr::<TqTrustedObject, default_delete<TqTrustedObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqTrustedWeakFixedArray, default_delete<TqTrustedWeakFixedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTrustedWeakFixedArray, default_delete<TqTrustedWeakFixedArray>>) {
        unique_ptr::<TqTrustedWeakFixedArray, default_delete<TqTrustedWeakFixedArray>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqTurbofanBitsetType, default_delete<TqTurbofanBitsetType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurbofanBitsetType, default_delete<TqTurbofanBitsetType>>) {
        unique_ptr::<TqTurbofanBitsetType, default_delete<TqTurbofanBitsetType>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqTurbofanHeapConstantType, default_delete<TqTurbofanHeapConstantType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurbofanHeapConstantType, default_delete<TqTurbofanHeapConstantType>>) {
        unique_ptr::<TqTurbofanHeapConstantType, default_delete<TqTurbofanHeapConstantType>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqTurbofanOtherNumberConstantType, default_delete<TqTurbofanOtherNumberConstantType>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TqTurbofanOtherNumberConstantType, default_delete<TqTurbofanOtherNumberConstantType>>,
    ) {
        unique_ptr::<TqTurbofanOtherNumberConstantType, default_delete<TqTurbofanOtherNumberConstantType>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqTurbofanRangeType, default_delete<TqTurbofanRangeType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurbofanRangeType, default_delete<TqTurbofanRangeType>>) {
        unique_ptr::<TqTurbofanRangeType, default_delete<TqTurbofanRangeType>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqTurbofanType, default_delete<TqTurbofanType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurbofanType, default_delete<TqTurbofanType>>) {
        unique_ptr::<TqTurbofanType, default_delete<TqTurbofanType>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqTurbofanUnionType, default_delete<TqTurbofanUnionType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurbofanUnionType, default_delete<TqTurbofanUnionType>>) {
        unique_ptr::<TqTurbofanUnionType, default_delete<TqTurbofanUnionType>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqTurboshaftFloat64RangeType, default_delete<TqTurboshaftFloat64RangeType>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TqTurboshaftFloat64RangeType, default_delete<TqTurboshaftFloat64RangeType>>,
    ) {
        unique_ptr::<TqTurboshaftFloat64RangeType, default_delete<TqTurboshaftFloat64RangeType>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqTurboshaftFloat64SetType, default_delete<TqTurboshaftFloat64SetType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurboshaftFloat64SetType, default_delete<TqTurboshaftFloat64SetType>>) {
        unique_ptr::<TqTurboshaftFloat64SetType, default_delete<TqTurboshaftFloat64SetType>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqTurboshaftFloat64Type, default_delete<TqTurboshaftFloat64Type>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurboshaftFloat64Type, default_delete<TqTurboshaftFloat64Type>>) {
        unique_ptr::<TqTurboshaftFloat64Type, default_delete<TqTurboshaftFloat64Type>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqTurboshaftType, default_delete<TqTurboshaftType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurboshaftType, default_delete<TqTurboshaftType>>) {
        unique_ptr::<TqTurboshaftType, default_delete<TqTurboshaftType>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqTurboshaftWord32RangeType, default_delete<TqTurboshaftWord32RangeType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurboshaftWord32RangeType, default_delete<TqTurboshaftWord32RangeType>>) {
        unique_ptr::<TqTurboshaftWord32RangeType, default_delete<TqTurboshaftWord32RangeType>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqTurboshaftWord32SetType, default_delete<TqTurboshaftWord32SetType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurboshaftWord32SetType, default_delete<TqTurboshaftWord32SetType>>) {
        unique_ptr::<TqTurboshaftWord32SetType, default_delete<TqTurboshaftWord32SetType>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqTurboshaftWord32Type, default_delete<TqTurboshaftWord32Type>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurboshaftWord32Type, default_delete<TqTurboshaftWord32Type>>) {
        unique_ptr::<TqTurboshaftWord32Type, default_delete<TqTurboshaftWord32Type>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqTurboshaftWord64RangeType, default_delete<TqTurboshaftWord64RangeType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurboshaftWord64RangeType, default_delete<TqTurboshaftWord64RangeType>>) {
        unique_ptr::<TqTurboshaftWord64RangeType, default_delete<TqTurboshaftWord64RangeType>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqTurboshaftWord64SetType, default_delete<TqTurboshaftWord64SetType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurboshaftWord64SetType, default_delete<TqTurboshaftWord64SetType>>) {
        unique_ptr::<TqTurboshaftWord64SetType, default_delete<TqTurboshaftWord64SetType>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqTurboshaftWord64Type, default_delete<TqTurboshaftWord64Type>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurboshaftWord64Type, default_delete<TqTurboshaftWord64Type>>) {
        unique_ptr::<TqTurboshaftWord64Type, default_delete<TqTurboshaftWord64Type>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqUncompiledData, default_delete<TqUncompiledData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqUncompiledData, default_delete<TqUncompiledData>>) {
        unique_ptr::<TqUncompiledData, default_delete<TqUncompiledData>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqUncompiledDataWithPreparseData, default_delete<TqUncompiledDataWithPreparseData>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TqUncompiledDataWithPreparseData, default_delete<TqUncompiledDataWithPreparseData>>,
    ) {
        unique_ptr::<TqUncompiledDataWithPreparseData, default_delete<TqUncompiledDataWithPreparseData>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<TqUncompiledDataWithPreparseDataAndJob, default_delete<TqUncompiledDataWithPreparseDataAndJob>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            TqUncompiledDataWithPreparseDataAndJob,
            default_delete<TqUncompiledDataWithPreparseDataAndJob>,
        >,
    ) {
        unique_ptr::<TqUncompiledDataWithPreparseDataAndJob, default_delete<TqUncompiledDataWithPreparseDataAndJob>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<TqUncompiledDataWithoutPreparseData, default_delete<TqUncompiledDataWithoutPreparseData>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TqUncompiledDataWithoutPreparseData, default_delete<TqUncompiledDataWithoutPreparseData>>,
    ) {
        unique_ptr::<TqUncompiledDataWithoutPreparseData, default_delete<TqUncompiledDataWithoutPreparseData>>::destroy::<
            (),
            (),
            (),
            (),
        >(&*this)
    }
}

impl rt::Destroy
    for unique_ptr<
        TqUncompiledDataWithoutPreparseDataWithJob,
        default_delete<TqUncompiledDataWithoutPreparseDataWithJob>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<
            TqUncompiledDataWithoutPreparseDataWithJob,
            default_delete<TqUncompiledDataWithoutPreparseDataWithJob>,
        >,
    ) {
        unique_ptr::<
            TqUncompiledDataWithoutPreparseDataWithJob,
            default_delete<TqUncompiledDataWithoutPreparseDataWithJob>,
        >::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqUninitializedHeapNumber, default_delete<TqUninitializedHeapNumber>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqUninitializedHeapNumber, default_delete<TqUninitializedHeapNumber>>) {
        unique_ptr::<TqUninitializedHeapNumber, default_delete<TqUninitializedHeapNumber>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqWasmArray, default_delete<TqWasmArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmArray, default_delete<TqWasmArray>>) {
        unique_ptr::<TqWasmArray, default_delete<TqWasmArray>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmCapiFunctionData, default_delete<TqWasmCapiFunctionData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmCapiFunctionData, default_delete<TqWasmCapiFunctionData>>) {
        unique_ptr::<TqWasmCapiFunctionData, default_delete<TqWasmCapiFunctionData>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmContinuationObject, default_delete<TqWasmContinuationObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmContinuationObject, default_delete<TqWasmContinuationObject>>) {
        unique_ptr::<TqWasmContinuationObject, default_delete<TqWasmContinuationObject>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqWasmCustomMap, default_delete<TqWasmCustomMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmCustomMap, default_delete<TqWasmCustomMap>>) {
        unique_ptr::<TqWasmCustomMap, default_delete<TqWasmCustomMap>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmCustomMapWrapper, default_delete<TqWasmCustomMapWrapper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmCustomMapWrapper, default_delete<TqWasmCustomMapWrapper>>) {
        unique_ptr::<TqWasmCustomMapWrapper, default_delete<TqWasmCustomMapWrapper>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmExceptionTag, default_delete<TqWasmExceptionTag>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmExceptionTag, default_delete<TqWasmExceptionTag>>) {
        unique_ptr::<TqWasmExceptionTag, default_delete<TqWasmExceptionTag>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmExportedFunctionData, default_delete<TqWasmExportedFunctionData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmExportedFunctionData, default_delete<TqWasmExportedFunctionData>>) {
        unique_ptr::<TqWasmExportedFunctionData, default_delete<TqWasmExportedFunctionData>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqWasmFastApiCallData, default_delete<TqWasmFastApiCallData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmFastApiCallData, default_delete<TqWasmFastApiCallData>>) {
        unique_ptr::<TqWasmFastApiCallData, default_delete<TqWasmFastApiCallData>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmFuncRef, default_delete<TqWasmFuncRef>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmFuncRef, default_delete<TqWasmFuncRef>>) {
        unique_ptr::<TqWasmFuncRef, default_delete<TqWasmFuncRef>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmFunctionData, default_delete<TqWasmFunctionData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmFunctionData, default_delete<TqWasmFunctionData>>) {
        unique_ptr::<TqWasmFunctionData, default_delete<TqWasmFunctionData>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmGlobalObject, default_delete<TqWasmGlobalObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmGlobalObject, default_delete<TqWasmGlobalObject>>) {
        unique_ptr::<TqWasmGlobalObject, default_delete<TqWasmGlobalObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmImportData, default_delete<TqWasmImportData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmImportData, default_delete<TqWasmImportData>>) {
        unique_ptr::<TqWasmImportData, default_delete<TqWasmImportData>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmInstanceObject, default_delete<TqWasmInstanceObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmInstanceObject, default_delete<TqWasmInstanceObject>>) {
        unique_ptr::<TqWasmInstanceObject, default_delete<TqWasmInstanceObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmInternalFunction, default_delete<TqWasmInternalFunction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmInternalFunction, default_delete<TqWasmInternalFunction>>) {
        unique_ptr::<TqWasmInternalFunction, default_delete<TqWasmInternalFunction>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmMemoryObject, default_delete<TqWasmMemoryObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmMemoryObject, default_delete<TqWasmMemoryObject>>) {
        unique_ptr::<TqWasmMemoryObject, default_delete<TqWasmMemoryObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmModuleObject, default_delete<TqWasmModuleObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmModuleObject, default_delete<TqWasmModuleObject>>) {
        unique_ptr::<TqWasmModuleObject, default_delete<TqWasmModuleObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmObject, default_delete<TqWasmObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmObject, default_delete<TqWasmObject>>) {
        unique_ptr::<TqWasmObject, default_delete<TqWasmObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmResumeData, default_delete<TqWasmResumeData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmResumeData, default_delete<TqWasmResumeData>>) {
        unique_ptr::<TqWasmResumeData, default_delete<TqWasmResumeData>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmStackObject, default_delete<TqWasmStackObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmStackObject, default_delete<TqWasmStackObject>>) {
        unique_ptr::<TqWasmStackObject, default_delete<TqWasmStackObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmStringViewIter, default_delete<TqWasmStringViewIter>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmStringViewIter, default_delete<TqWasmStringViewIter>>) {
        unique_ptr::<TqWasmStringViewIter, default_delete<TqWasmStringViewIter>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmStruct, default_delete<TqWasmStruct>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmStruct, default_delete<TqWasmStruct>>) {
        unique_ptr::<TqWasmStruct, default_delete<TqWasmStruct>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmSuspenderObject, default_delete<TqWasmSuspenderObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmSuspenderObject, default_delete<TqWasmSuspenderObject>>) {
        unique_ptr::<TqWasmSuspenderObject, default_delete<TqWasmSuspenderObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmSuspendingObject, default_delete<TqWasmSuspendingObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmSuspendingObject, default_delete<TqWasmSuspendingObject>>) {
        unique_ptr::<TqWasmSuspendingObject, default_delete<TqWasmSuspendingObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmTableObject, default_delete<TqWasmTableObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmTableObject, default_delete<TqWasmTableObject>>) {
        unique_ptr::<TqWasmTableObject, default_delete<TqWasmTableObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmTagObject, default_delete<TqWasmTagObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmTagObject, default_delete<TqWasmTagObject>>) {
        unique_ptr::<TqWasmTagObject, default_delete<TqWasmTagObject>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmTypeInfo, default_delete<TqWasmTypeInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmTypeInfo, default_delete<TqWasmTypeInfo>>) {
        unique_ptr::<TqWasmTypeInfo, default_delete<TqWasmTypeInfo>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWeakArrayList, default_delete<TqWeakArrayList>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWeakArrayList, default_delete<TqWeakArrayList>>) {
        unique_ptr::<TqWeakArrayList, default_delete<TqWeakArrayList>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWeakCell, default_delete<TqWeakCell>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWeakCell, default_delete<TqWeakCell>>) {
        unique_ptr::<TqWeakCell, default_delete<TqWeakCell>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWeakFixedArray, default_delete<TqWeakFixedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWeakFixedArray, default_delete<TqWeakFixedArray>>) {
        unique_ptr::<TqWeakFixedArray, default_delete<TqWeakFixedArray>>::destroy::<(), (), (), ()>(&*this)
    }
}

impl rt::Destroy for unique_ptr<TqWeakHomomorphicFixedArray, default_delete<TqWeakHomomorphicFixedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWeakHomomorphicFixedArray, default_delete<TqWeakHomomorphicFixedArray>>) {
        unique_ptr::<TqWeakHomomorphicFixedArray, default_delete<TqWeakHomomorphicFixedArray>>::destroy::<(), (), (), ()>(
            &*this,
        )
    }
}

#[inline]
pub unsafe fn make_unique_string_ref_ref(
    __args: TypeCheckResult,
    __args_2: Ptr<string>,
    __args_3: Ptr<Ptr<i8>>,
    __args_4: Ptr<VectorObjectProperty>,
    __args_5: Ptr<vector<string, allocator<string>>>,
) -> unique_ptr<ObjectPropertiesResult, default_delete<ObjectPropertiesResult>> {
    let p = rt::operator_new(size_of::<ObjectPropertiesResult>()).cast::<ObjectPropertiesResult>();
    rt::scoped!(string, t = string::new_copy(__args_2));
    rt::scoped!(string, t_2 = string::with_value(*__args_3, rt::zeroed!(allocator<i8>)));
    rt::scoped!(VectorObjectProperty, t_3 = VectorObjectProperty::new_move(__args_4));
    rt::scoped!(vector<string, allocator<string>>, t_4 = vector::new_move(__args_5));
    p.construct_with_properties(__args, t.p(), t_2.p(), t_3.p(), t_4.p());
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_i8(
    __args: TypeCheckResult,
    __args_2: Ptr<[i8; 17]>,
    __args_3: Ptr<[i8; 25]>,
) -> unique_ptr<ObjectPropertiesResult, default_delete<ObjectPropertiesResult>> {
    let p = rt::operator_new(size_of::<ObjectPropertiesResult>()).cast::<ObjectPropertiesResult>();
    rt::scoped!(string, t = string::with_value(__args_2.cast(), rt::zeroed!(allocator<i8>)));
    rt::scoped!(string, t_2 = string::with_value(__args_3.cast(), rt::zeroed!(allocator<i8>)));
    p.construct(__args, t.p(), t_2.p());
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_string_ref(
    __args: TypeCheckResult,
    __args_2: Ptr<string>,
    __args_3: Ptr<[i8; 26]>,
) -> unique_ptr<ObjectPropertiesResult, default_delete<ObjectPropertiesResult>> {
    let p = rt::operator_new(size_of::<ObjectPropertiesResult>()).cast::<ObjectPropertiesResult>();
    rt::scoped!(string, t = string::new_copy(__args_2));
    rt::scoped!(string, t_2 = string::with_value(__args_3.cast(), rt::zeroed!(allocator<i8>)));
    p.construct(__args, t.p(), t_2.p());
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_string_basic_string(
    __args: TypeCheckResult,
    __args_2: Ptr<string>,
    __args_3: Ptr<[i8; 18]>,
) -> unique_ptr<ObjectPropertiesResult, default_delete<ObjectPropertiesResult>> {
    let p = rt::operator_new(size_of::<ObjectPropertiesResult>()).cast::<ObjectPropertiesResult>();
    rt::scoped!(string, t = string::new_move(__args_2));
    rt::scoped!(string, t_2 = string::with_value(__args_3.cast(), rt::zeroed!(allocator<i8>)));
    p.construct(__args, t.p(), t_2.p());
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_str_usize(
    __args: Ptr<[i8; 10]>,
    __args_2: Ptr<Ptr<i8>>,
    __args_3: Ptr<usize>,
    __args_4: Ptr<usize>,
    __args_5: Ptr<i32>,
    __args_6: Ptr<VectorStructProperty>,
    __args_7: Ptr<PropertyKind>,
) -> unique_ptr<ObjectProperty, default_delete<ObjectProperty>> {
    let p = rt::operator_new(size_of::<ObjectProperty>()).cast::<ObjectProperty>();
    rt::scoped!(string, t = string::with_value(__args.cast(), rt::zeroed!(allocator<i8>)));
    rt::scoped!(string, t_2 = string::with_value(*__args_2, rt::zeroed!(allocator<i8>)));
    rt::temp!(t_3, VectorStructProperty);
    p.construct(
        t.p(),
        t_2.p(),
        *__args_3,
        *__args_4,
        *__args_5 as usize,
        {
            *t_3.p().m() = VectorStructProperty::new_move(__args_6);
            t_3.live()
        },
        *__args_7,
    );
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_str_i32(
    __args: Ptr<[i8; 31]>,
    __args_2: Ptr<Ptr<i8>>,
    __args_3: Ptr<usize>,
    __args_4: Ptr<i32>,
    __args_5: Ptr<usize>,
    __args_6: Ptr<VectorStructProperty>,
    __args_7: Ptr<PropertyKind>,
) -> unique_ptr<ObjectProperty, default_delete<ObjectProperty>> {
    let p = rt::operator_new(size_of::<ObjectProperty>()).cast::<ObjectProperty>();
    rt::scoped!(string, t = string::with_value(__args.cast(), rt::zeroed!(allocator<i8>)));
    rt::scoped!(string, t_2 = string::with_value(*__args_2, rt::zeroed!(allocator<i8>)));
    rt::temp!(t_3, VectorStructProperty);
    p.construct(
        t.p(),
        t_2.p(),
        *__args_3,
        *__args_4 as usize,
        *__args_5,
        {
            *t_3.p().m() = VectorStructProperty::new_move(__args_6);
            t_3.live()
        },
        *__args_7,
    );
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_0(
    __args: Ptr<VectorObjectProperty>,
) -> unique_ptr<StackFrameResult, default_delete<StackFrameResult>> {
    let p = rt::operator_new(size_of::<StackFrameResult>()).cast::<StackFrameResult>();
    rt::scoped!(VectorObjectProperty, t = VectorObjectProperty::new_move(__args));
    p.construct(t.p());
    unique_ptr::with_ptr(p)
}

#[inline]
pub unsafe fn make_unique_str_ref(
    __args: Ptr<i8>,
    __args_2: Ptr<Ptr<i8>>,
    __args_3: Ptr<i32>,
    __args_4: Ptr<i32>,
    __args_5: Ptr<i32>,
) -> unique_ptr<StructProperty, default_delete<StructProperty>> {
    unique_ptr::with_ptr(rt::new_at(
        rt::operator_new(size_of::<StructProperty>()).cast::<StructProperty>(),
        StructProperty::new(
            Ptr::to(&mut rt::scoped(string::with_value(__args, rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(*__args_2, rt::zeroed!(allocator<i8>))).0),
            *__args_3 as usize,
            *__args_4 as u8,
            *__args_5 as u8,
        ),
    ))
}
