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

impl unique_ptr<TqObject, default_delete<TqObject>> {
    #[inline]
    pub unsafe fn from_unique_ptr_tq_access_check_info(
        __u: *mut unique_ptr<TqAccessCheckInfo, default_delete<TqAccessCheckInfo>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqAccessCheckInfo, default_delete<TqAccessCheckInfo>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqAccessCheckInfo>(*unique_ptr::<
            TqAccessCheckInfo,
            default_delete<TqAccessCheckInfo>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_accessor_info(
        __u: *mut unique_ptr<TqAccessorInfo, default_delete<TqAccessorInfo>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqAccessorInfo, default_delete<TqAccessorInfo>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqAccessorInfo>(*unique_ptr::<
            TqAccessorInfo,
            default_delete<TqAccessorInfo>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_aliased_arguments_entry(
        __u: *mut unique_ptr<TqAliasedArgumentsEntry, default_delete<TqAliasedArgumentsEntry>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqAliasedArgumentsEntry, default_delete<TqAliasedArgumentsEntry>>::release(
                __u,
            ))
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqAliasedArgumentsEntry>(*unique_ptr::<
            TqAliasedArgumentsEntry,
            default_delete<TqAliasedArgumentsEntry>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_array_boilerplate_description(
        __u: *mut unique_ptr<TqArrayBoilerplateDescription, default_delete<TqArrayBoilerplateDescription>>,
    ) -> Self {
        let this =
            Self {
                __ptr: &raw mut (*unique_ptr::<
                    TqArrayBoilerplateDescription,
                    default_delete<TqArrayBoilerplateDescription>,
                >::release(__u))
                .base
                .base
                .base,
                _of: std::marker::PhantomData,
            };
        _ = default_delete::<TqObject>::new::<TqArrayBoilerplateDescription>(*unique_ptr::<
            TqArrayBoilerplateDescription,
            default_delete<TqArrayBoilerplateDescription>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_array_list(
        __u: *mut unique_ptr<TqArrayList, default_delete<TqArrayList>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqArrayList, default_delete<TqArrayList>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqArrayList>(
            *unique_ptr::<TqArrayList, default_delete<TqArrayList>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_async_generator_request(
        __u: *mut unique_ptr<TqAsyncGeneratorRequest, default_delete<TqAsyncGeneratorRequest>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqAsyncGeneratorRequest, default_delete<TqAsyncGeneratorRequest>>::release(
                __u,
            ))
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqAsyncGeneratorRequest>(*unique_ptr::<
            TqAsyncGeneratorRequest,
            default_delete<TqAsyncGeneratorRequest>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_async_resume_task(
        __u: *mut unique_ptr<TqAsyncResumeTask, default_delete<TqAsyncResumeTask>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqAsyncResumeTask, default_delete<TqAsyncResumeTask>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqAsyncResumeTask>(*unique_ptr::<
            TqAsyncResumeTask,
            default_delete<TqAsyncResumeTask>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_atom_regexp_data(
        __u: *mut unique_ptr<TqAtomRegExpData, default_delete<TqAtomRegExpData>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqAtomRegExpData, default_delete<TqAtomRegExpData>>::release(__u))
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqAtomRegExpData>(*unique_ptr::<
            TqAtomRegExpData,
            default_delete<TqAtomRegExpData>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_break_point(
        __u: *mut unique_ptr<TqBreakPoint, default_delete<TqBreakPoint>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqBreakPoint, default_delete<TqBreakPoint>>::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqBreakPoint>(
            *unique_ptr::<TqBreakPoint, default_delete<TqBreakPoint>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_break_point_info(
        __u: *mut unique_ptr<TqBreakPointInfo, default_delete<TqBreakPointInfo>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqBreakPointInfo, default_delete<TqBreakPointInfo>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqBreakPointInfo>(*unique_ptr::<
            TqBreakPointInfo,
            default_delete<TqBreakPointInfo>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_byte_array(
        __u: *mut unique_ptr<TqByteArray, default_delete<TqByteArray>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqByteArray, default_delete<TqByteArray>>::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqByteArray>(
            *unique_ptr::<TqByteArray, default_delete<TqByteArray>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_bytecode_array(
        __u: *mut unique_ptr<TqBytecodeArray, default_delete<TqBytecodeArray>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqBytecodeArray, default_delete<TqBytecodeArray>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqBytecodeArray>(*unique_ptr::<
            TqBytecodeArray,
            default_delete<TqBytecodeArray>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_bytecode_wrapper(
        __u: *mut unique_ptr<TqBytecodeWrapper, default_delete<TqBytecodeWrapper>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqBytecodeWrapper, default_delete<TqBytecodeWrapper>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqBytecodeWrapper>(*unique_ptr::<
            TqBytecodeWrapper,
            default_delete<TqBytecodeWrapper>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_call_site_info(
        __u: *mut unique_ptr<TqCallSiteInfo, default_delete<TqCallSiteInfo>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqCallSiteInfo, default_delete<TqCallSiteInfo>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqCallSiteInfo>(*unique_ptr::<
            TqCallSiteInfo,
            default_delete<TqCallSiteInfo>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_callable_task(
        __u: *mut unique_ptr<TqCallableTask, default_delete<TqCallableTask>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqCallableTask, default_delete<TqCallableTask>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqCallableTask>(*unique_ptr::<
            TqCallableTask,
            default_delete<TqCallableTask>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_callback_task(
        __u: *mut unique_ptr<TqCallbackTask, default_delete<TqCallbackTask>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqCallbackTask, default_delete<TqCallbackTask>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqCallbackTask>(*unique_ptr::<
            TqCallbackTask,
            default_delete<TqCallbackTask>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_cell(__u: *mut unique_ptr<TqCell, default_delete<TqCell>>) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqCell, default_delete<TqCell>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqCell>(*unique_ptr::<TqCell, default_delete<TqCell>>::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_class_boilerplate(
        __u: *mut unique_ptr<TqClassBoilerplate, default_delete<TqClassBoilerplate>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqClassBoilerplate, default_delete<TqClassBoilerplate>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqClassBoilerplate>(*unique_ptr::<
            TqClassBoilerplate,
            default_delete<TqClassBoilerplate>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_closure_feedback_cell_array(
        __u: *mut unique_ptr<TqClosureFeedbackCellArray, default_delete<TqClosureFeedbackCellArray>>,
    ) -> Self {
        let this = Self { __ptr: &raw mut (*unique_ptr::<TqClosureFeedbackCellArray, default_delete<TqClosureFeedbackCellArray>>::release(__u)).base.base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqClosureFeedbackCellArray>(*unique_ptr::<
            TqClosureFeedbackCellArray,
            default_delete<TqClosureFeedbackCellArray>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_cons_string(
        __u: *mut unique_ptr<TqConsString, default_delete<TqConsString>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqConsString, default_delete<TqConsString>>::release(__u))
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqConsString>(
            *unique_ptr::<TqConsString, default_delete<TqConsString>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_context(__u: *mut unique_ptr<TqContext, default_delete<TqContext>>) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqContext, default_delete<TqContext>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqContext>(
            *unique_ptr::<TqContext, default_delete<TqContext>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_context_cell(
        __u: *mut unique_ptr<TqContextCell, default_delete<TqContextCell>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqContextCell, default_delete<TqContextCell>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqContextCell>(
            *unique_ptr::<TqContextCell, default_delete<TqContextCell>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_coverage_info(
        __u: *mut unique_ptr<TqCoverageInfo, default_delete<TqCoverageInfo>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqCoverageInfo, default_delete<TqCoverageInfo>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqCoverageInfo>(*unique_ptr::<
            TqCoverageInfo,
            default_delete<TqCoverageInfo>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_cpp_gc_managed_base(
        __u: *mut unique_ptr<TqCppGCManagedBase, default_delete<TqCppGCManagedBase>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqCppGCManagedBase, default_delete<TqCppGCManagedBase>>::release(__u))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqCppGCManagedBase>(*unique_ptr::<
            TqCppGCManagedBase,
            default_delete<TqCppGCManagedBase>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_cpp_heap_external_object(
        __u: *mut unique_ptr<TqCppHeapExternalObject, default_delete<TqCppHeapExternalObject>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqCppHeapExternalObject, default_delete<TqCppHeapExternalObject>>::release(
                __u,
            ))
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqCppHeapExternalObject>(*unique_ptr::<
            TqCppHeapExternalObject,
            default_delete<TqCppHeapExternalObject>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_data_handler(
        __u: *mut unique_ptr<TqDataHandler, default_delete<TqDataHandler>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqDataHandler, default_delete<TqDataHandler>>::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqDataHandler>(
            *unique_ptr::<TqDataHandler, default_delete<TqDataHandler>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_debug_info(
        __u: *mut unique_ptr<TqDebugInfo, default_delete<TqDebugInfo>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqDebugInfo, default_delete<TqDebugInfo>>::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqDebugInfo>(
            *unique_ptr::<TqDebugInfo, default_delete<TqDebugInfo>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_debug_script_scope_info(
        __u: *mut unique_ptr<TqDebugScriptScopeInfo, default_delete<TqDebugScriptScopeInfo>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqDebugScriptScopeInfo, default_delete<TqDebugScriptScopeInfo>>::release(
                __u,
            ))
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqDebugScriptScopeInfo>(*unique_ptr::<
            TqDebugScriptScopeInfo,
            default_delete<TqDebugScriptScopeInfo>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_descriptor_array(
        __u: *mut unique_ptr<TqDescriptorArray, default_delete<TqDescriptorArray>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqDescriptorArray, default_delete<TqDescriptorArray>>::release(__u))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqDescriptorArray>(*unique_ptr::<
            TqDescriptorArray,
            default_delete<TqDescriptorArray>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_dictionary_template_info(
        __u: *mut unique_ptr<TqDictionaryTemplateInfo, default_delete<TqDictionaryTemplateInfo>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<TqDictionaryTemplateInfo, default_delete<TqDictionaryTemplateInfo>>::release(
                    __u,
                ))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqDictionaryTemplateInfo>(*unique_ptr::<
            TqDictionaryTemplateInfo,
            default_delete<TqDictionaryTemplateInfo>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_embedder_data_array(
        __u: *mut unique_ptr<TqEmbedderDataArray, default_delete<TqEmbedderDataArray>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqEmbedderDataArray, default_delete<TqEmbedderDataArray>>::release(__u))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqEmbedderDataArray>(*unique_ptr::<
            TqEmbedderDataArray,
            default_delete<TqEmbedderDataArray>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_enum_cache(
        __u: *mut unique_ptr<TqEnumCache, default_delete<TqEnumCache>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqEnumCache, default_delete<TqEnumCache>>::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqEnumCache>(
            *unique_ptr::<TqEnumCache, default_delete<TqEnumCache>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_error_stack_data(
        __u: *mut unique_ptr<TqErrorStackData, default_delete<TqErrorStackData>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqErrorStackData, default_delete<TqErrorStackData>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqErrorStackData>(*unique_ptr::<
            TqErrorStackData,
            default_delete<TqErrorStackData>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_exposed_trusted_object(
        __u: *mut unique_ptr<TqExposedTrustedObject, default_delete<TqExposedTrustedObject>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqExposedTrustedObject, default_delete<TqExposedTrustedObject>>::release(
                __u,
            ))
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqExposedTrustedObject>(*unique_ptr::<
            TqExposedTrustedObject,
            default_delete<TqExposedTrustedObject>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_external_one_byte_string(
        __u: *mut unique_ptr<TqExternalOneByteString, default_delete<TqExternalOneByteString>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqExternalOneByteString, default_delete<TqExternalOneByteString>>::release(
                __u,
            ))
            .base
            .base
            .base
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqExternalOneByteString>(*unique_ptr::<
            TqExternalOneByteString,
            default_delete<TqExternalOneByteString>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_external_two_byte_string(
        __u: *mut unique_ptr<TqExternalTwoByteString, default_delete<TqExternalTwoByteString>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqExternalTwoByteString, default_delete<TqExternalTwoByteString>>::release(
                __u,
            ))
            .base
            .base
            .base
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqExternalTwoByteString>(*unique_ptr::<
            TqExternalTwoByteString,
            default_delete<TqExternalTwoByteString>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_feedback_cell(
        __u: *mut unique_ptr<TqFeedbackCell, default_delete<TqFeedbackCell>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqFeedbackCell, default_delete<TqFeedbackCell>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqFeedbackCell>(*unique_ptr::<
            TqFeedbackCell,
            default_delete<TqFeedbackCell>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_feedback_metadata(
        __u: *mut unique_ptr<TqFeedbackMetadata, default_delete<TqFeedbackMetadata>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqFeedbackMetadata, default_delete<TqFeedbackMetadata>>::release(__u))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqFeedbackMetadata>(*unique_ptr::<
            TqFeedbackMetadata,
            default_delete<TqFeedbackMetadata>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_feedback_vector(
        __u: *mut unique_ptr<TqFeedbackVector, default_delete<TqFeedbackVector>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqFeedbackVector, default_delete<TqFeedbackVector>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqFeedbackVector>(*unique_ptr::<
            TqFeedbackVector,
            default_delete<TqFeedbackVector>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_fixed_array(
        __u: *mut unique_ptr<TqFixedArray, default_delete<TqFixedArray>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqFixedArray, default_delete<TqFixedArray>>::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqFixedArray>(
            *unique_ptr::<TqFixedArray, default_delete<TqFixedArray>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_fixed_array_base(
        __u: *mut unique_ptr<TqFixedArrayBase, default_delete<TqFixedArrayBase>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqFixedArrayBase, default_delete<TqFixedArrayBase>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqFixedArrayBase>(*unique_ptr::<
            TqFixedArrayBase,
            default_delete<TqFixedArrayBase>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_fixed_double_array(
        __u: *mut unique_ptr<TqFixedDoubleArray, default_delete<TqFixedDoubleArray>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqFixedDoubleArray, default_delete<TqFixedDoubleArray>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqFixedDoubleArray>(*unique_ptr::<
            TqFixedDoubleArray,
            default_delete<TqFixedDoubleArray>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_for_in_enumerator_holder(
        __u: *mut unique_ptr<TqForInEnumeratorHolder, default_delete<TqForInEnumeratorHolder>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqForInEnumeratorHolder, default_delete<TqForInEnumeratorHolder>>::release(
                __u,
            ))
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqForInEnumeratorHolder>(*unique_ptr::<
            TqForInEnumeratorHolder,
            default_delete<TqForInEnumeratorHolder>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_foreign(__u: *mut unique_ptr<TqForeign, default_delete<TqForeign>>) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqForeign, default_delete<TqForeign>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqForeign>(
            *unique_ptr::<TqForeign, default_delete<TqForeign>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_function_template_info(
        __u: *mut unique_ptr<TqFunctionTemplateInfo, default_delete<TqFunctionTemplateInfo>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqFunctionTemplateInfo, default_delete<TqFunctionTemplateInfo>>::release(
                __u,
            ))
            .base
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqFunctionTemplateInfo>(*unique_ptr::<
            TqFunctionTemplateInfo,
            default_delete<TqFunctionTemplateInfo>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_function_template_rare_data(
        __u: *mut unique_ptr<TqFunctionTemplateRareData, default_delete<TqFunctionTemplateRareData>>,
    ) -> Self {
        let this = Self { __ptr: &raw mut (*unique_ptr::<TqFunctionTemplateRareData, default_delete<TqFunctionTemplateRareData>>::release(__u)).base.base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqFunctionTemplateRareData>(*unique_ptr::<
            TqFunctionTemplateRareData,
            default_delete<TqFunctionTemplateRareData>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_heap_number(
        __u: *mut unique_ptr<TqHeapNumber, default_delete<TqHeapNumber>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqHeapNumber, default_delete<TqHeapNumber>>::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqHeapNumber>(
            *unique_ptr::<TqHeapNumber, default_delete<TqHeapNumber>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_interceptor_info(
        __u: *mut unique_ptr<TqInterceptorInfo, default_delete<TqInterceptorInfo>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqInterceptorInfo, default_delete<TqInterceptorInfo>>::release(__u))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqInterceptorInfo>(*unique_ptr::<
            TqInterceptorInfo,
            default_delete<TqInterceptorInfo>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_interpreter_data(
        __u: *mut unique_ptr<TqInterpreterData, default_delete<TqInterpreterData>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqInterpreterData, default_delete<TqInterpreterData>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqInterpreterData>(*unique_ptr::<
            TqInterpreterData,
            default_delete<TqInterpreterData>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_ir_regexp_data(
        __u: *mut unique_ptr<TqIrRegExpData, default_delete<TqIrRegExpData>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqIrRegExpData, default_delete<TqIrRegExpData>>::release(__u))
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqIrRegExpData>(*unique_ptr::<
            TqIrRegExpData,
            default_delete<TqIrRegExpData>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_jsapi_object_with_embedder_slots(
        __u: *mut unique_ptr<TqJSAPIObjectWithEmbedderSlots, default_delete<TqJSAPIObjectWithEmbedderSlots>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<
                TqJSAPIObjectWithEmbedderSlots,
                default_delete<TqJSAPIObjectWithEmbedderSlots>,
            >::release(__u))
            .base
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSAPIObjectWithEmbedderSlots>(*unique_ptr::<
            TqJSAPIObjectWithEmbedderSlots,
            default_delete<TqJSAPIObjectWithEmbedderSlots>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_arguments_object(
        __u: *mut unique_ptr<TqJSArgumentsObject, default_delete<TqJSArgumentsObject>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSArgumentsObject, default_delete<TqJSArgumentsObject>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSArgumentsObject>(*unique_ptr::<
            TqJSArgumentsObject,
            default_delete<TqJSArgumentsObject>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_array(__u: *mut unique_ptr<TqJSArray, default_delete<TqJSArray>>) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSArray, default_delete<TqJSArray>>::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSArray>(
            *unique_ptr::<TqJSArray, default_delete<TqJSArray>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_array_buffer(
        __u: *mut unique_ptr<TqJSArrayBuffer, default_delete<TqJSArrayBuffer>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSArrayBuffer, default_delete<TqJSArrayBuffer>>::release(__u))
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSArrayBuffer>(*unique_ptr::<
            TqJSArrayBuffer,
            default_delete<TqJSArrayBuffer>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_array_buffer_view(
        __u: *mut unique_ptr<TqJSArrayBufferView, default_delete<TqJSArrayBufferView>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSArrayBufferView, default_delete<TqJSArrayBufferView>>::release(__u))
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSArrayBufferView>(*unique_ptr::<
            TqJSArrayBufferView,
            default_delete<TqJSArrayBufferView>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_array_iterator(
        __u: *mut unique_ptr<TqJSArrayIterator, default_delete<TqJSArrayIterator>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSArrayIterator, default_delete<TqJSArrayIterator>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSArrayIterator>(*unique_ptr::<
            TqJSArrayIterator,
            default_delete<TqJSArrayIterator>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_async_disposable_stack(
        __u: *mut unique_ptr<TqJSAsyncDisposableStack, default_delete<TqJSAsyncDisposableStack>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<TqJSAsyncDisposableStack, default_delete<TqJSAsyncDisposableStack>>::release(
                    __u,
                ))
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSAsyncDisposableStack>(*unique_ptr::<
            TqJSAsyncDisposableStack,
            default_delete<TqJSAsyncDisposableStack>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_async_from_sync_iterator(
        __u: *mut unique_ptr<TqJSAsyncFromSyncIterator, default_delete<TqJSAsyncFromSyncIterator>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<TqJSAsyncFromSyncIterator, default_delete<TqJSAsyncFromSyncIterator>>::release(
                    __u,
                ))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSAsyncFromSyncIterator>(*unique_ptr::<
            TqJSAsyncFromSyncIterator,
            default_delete<TqJSAsyncFromSyncIterator>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_async_function_object(
        __u: *mut unique_ptr<TqJSAsyncFunctionObject, default_delete<TqJSAsyncFunctionObject>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSAsyncFunctionObject, default_delete<TqJSAsyncFunctionObject>>::release(
                __u,
            ))
            .base
            .base
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSAsyncFunctionObject>(*unique_ptr::<
            TqJSAsyncFunctionObject,
            default_delete<TqJSAsyncFunctionObject>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_async_generator_object(
        __u: *mut unique_ptr<TqJSAsyncGeneratorObject, default_delete<TqJSAsyncGeneratorObject>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<TqJSAsyncGeneratorObject, default_delete<TqJSAsyncGeneratorObject>>::release(
                    __u,
                ))
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSAsyncGeneratorObject>(*unique_ptr::<
            TqJSAsyncGeneratorObject,
            default_delete<TqJSAsyncGeneratorObject>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_bound_function(
        __u: *mut unique_ptr<TqJSBoundFunction, default_delete<TqJSBoundFunction>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSBoundFunction, default_delete<TqJSBoundFunction>>::release(__u))
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSBoundFunction>(*unique_ptr::<
            TqJSBoundFunction,
            default_delete<TqJSBoundFunction>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_collator(
        __u: *mut unique_ptr<TqJSCollator, default_delete<TqJSCollator>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSCollator, default_delete<TqJSCollator>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSCollator>(
            *unique_ptr::<TqJSCollator, default_delete<TqJSCollator>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_collection(
        __u: *mut unique_ptr<TqJSCollection, default_delete<TqJSCollection>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSCollection, default_delete<TqJSCollection>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSCollection>(*unique_ptr::<
            TqJSCollection,
            default_delete<TqJSCollection>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_collection_iterator(
        __u: *mut unique_ptr<TqJSCollectionIterator, default_delete<TqJSCollectionIterator>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSCollectionIterator, default_delete<TqJSCollectionIterator>>::release(
                __u,
            ))
            .base
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSCollectionIterator>(*unique_ptr::<
            TqJSCollectionIterator,
            default_delete<TqJSCollectionIterator>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_custom_elements_object(
        __u: *mut unique_ptr<TqJSCustomElementsObject, default_delete<TqJSCustomElementsObject>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<TqJSCustomElementsObject, default_delete<TqJSCustomElementsObject>>::release(
                    __u,
                ))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSCustomElementsObject>(*unique_ptr::<
            TqJSCustomElementsObject,
            default_delete<TqJSCustomElementsObject>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_data_view(
        __u: *mut unique_ptr<TqJSDataView, default_delete<TqJSDataView>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSDataView, default_delete<TqJSDataView>>::release(__u))
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSDataView>(
            *unique_ptr::<TqJSDataView, default_delete<TqJSDataView>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_data_view_or_rab_gsab_data_view(
        __u: *mut unique_ptr<TqJSDataViewOrRabGsabDataView, default_delete<TqJSDataViewOrRabGsabDataView>>,
    ) -> Self {
        let this =
            Self {
                __ptr: &raw mut (*unique_ptr::<
                    TqJSDataViewOrRabGsabDataView,
                    default_delete<TqJSDataViewOrRabGsabDataView>,
                >::release(__u))
                .base
                .base
                .base
                .base
                .base
                .base,
                _of: std::marker::PhantomData,
            };
        _ = default_delete::<TqObject>::new::<TqJSDataViewOrRabGsabDataView>(*unique_ptr::<
            TqJSDataViewOrRabGsabDataView,
            default_delete<TqJSDataViewOrRabGsabDataView>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_date(__u: *mut unique_ptr<TqJSDate, default_delete<TqJSDate>>) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSDate, default_delete<TqJSDate>>::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSDate>(
            *unique_ptr::<TqJSDate, default_delete<TqJSDate>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_date_time_format(
        __u: *mut unique_ptr<TqJSDateTimeFormat, default_delete<TqJSDateTimeFormat>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSDateTimeFormat, default_delete<TqJSDateTimeFormat>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSDateTimeFormat>(*unique_ptr::<
            TqJSDateTimeFormat,
            default_delete<TqJSDateTimeFormat>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_deferred_module_namespace(
        __u: *mut unique_ptr<TqJSDeferredModuleNamespace, default_delete<TqJSDeferredModuleNamespace>>,
    ) -> Self {
        let this = Self { __ptr: &raw mut (*unique_ptr::<TqJSDeferredModuleNamespace, default_delete<TqJSDeferredModuleNamespace>>::release(__u)).base.base.base.base.base.base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqJSDeferredModuleNamespace>(*unique_ptr::<
            TqJSDeferredModuleNamespace,
            default_delete<TqJSDeferredModuleNamespace>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_detached_typed_array(
        __u: *mut unique_ptr<TqJSDetachedTypedArray, default_delete<TqJSDetachedTypedArray>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSDetachedTypedArray, default_delete<TqJSDetachedTypedArray>>::release(
                __u,
            ))
            .base
            .base
            .base
            .base
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSDetachedTypedArray>(*unique_ptr::<
            TqJSDetachedTypedArray,
            default_delete<TqJSDetachedTypedArray>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_display_names(
        __u: *mut unique_ptr<TqJSDisplayNames, default_delete<TqJSDisplayNames>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSDisplayNames, default_delete<TqJSDisplayNames>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSDisplayNames>(*unique_ptr::<
            TqJSDisplayNames,
            default_delete<TqJSDisplayNames>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_disposable_stack_base(
        __u: *mut unique_ptr<TqJSDisposableStackBase, default_delete<TqJSDisposableStackBase>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSDisposableStackBase, default_delete<TqJSDisposableStackBase>>::release(
                __u,
            ))
            .base
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSDisposableStackBase>(*unique_ptr::<
            TqJSDisposableStackBase,
            default_delete<TqJSDisposableStackBase>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_duration_format(
        __u: *mut unique_ptr<TqJSDurationFormat, default_delete<TqJSDurationFormat>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSDurationFormat, default_delete<TqJSDurationFormat>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSDurationFormat>(*unique_ptr::<
            TqJSDurationFormat,
            default_delete<TqJSDurationFormat>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_external_object(
        __u: *mut unique_ptr<TqJSExternalObject, default_delete<TqJSExternalObject>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSExternalObject, default_delete<TqJSExternalObject>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSExternalObject>(*unique_ptr::<
            TqJSExternalObject,
            default_delete<TqJSExternalObject>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_finalization_registry(
        __u: *mut unique_ptr<TqJSFinalizationRegistry, default_delete<TqJSFinalizationRegistry>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<TqJSFinalizationRegistry, default_delete<TqJSFinalizationRegistry>>::release(
                    __u,
                ))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSFinalizationRegistry>(*unique_ptr::<
            TqJSFinalizationRegistry,
            default_delete<TqJSFinalizationRegistry>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_function(
        __u: *mut unique_ptr<TqJSFunction, default_delete<TqJSFunction>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSFunction, default_delete<TqJSFunction>>::release(__u))
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSFunction>(
            *unique_ptr::<TqJSFunction, default_delete<TqJSFunction>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_function_or_bound_function_or_wrapped_function(
        __u: *mut unique_ptr<
            TqJSFunctionOrBoundFunctionOrWrappedFunction,
            default_delete<TqJSFunctionOrBoundFunctionOrWrappedFunction>,
        >,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<
                TqJSFunctionOrBoundFunctionOrWrappedFunction,
                default_delete<TqJSFunctionOrBoundFunctionOrWrappedFunction>,
            >::release(__u))
            .base
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSFunctionOrBoundFunctionOrWrappedFunction>(*unique_ptr::<
            TqJSFunctionOrBoundFunctionOrWrappedFunction,
            default_delete<TqJSFunctionOrBoundFunctionOrWrappedFunction>,
        >::get_deleter(
            __u
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_function_with_prototype(
        __u: *mut unique_ptr<TqJSFunctionWithPrototype, default_delete<TqJSFunctionWithPrototype>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<TqJSFunctionWithPrototype, default_delete<TqJSFunctionWithPrototype>>::release(
                    __u,
                ))
                .base
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSFunctionWithPrototype>(*unique_ptr::<
            TqJSFunctionWithPrototype,
            default_delete<TqJSFunctionWithPrototype>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_function_without_prototype(
        __u: *mut unique_ptr<TqJSFunctionWithoutPrototype, default_delete<TqJSFunctionWithoutPrototype>>,
    ) -> Self {
        let this =
            Self {
                __ptr: &raw mut (*unique_ptr::<
                    TqJSFunctionWithoutPrototype,
                    default_delete<TqJSFunctionWithoutPrototype>,
                >::release(__u))
                .base
                .base
                .base
                .base
                .base
                .base,
                _of: std::marker::PhantomData,
            };
        _ = default_delete::<TqObject>::new::<TqJSFunctionWithoutPrototype>(*unique_ptr::<
            TqJSFunctionWithoutPrototype,
            default_delete<TqJSFunctionWithoutPrototype>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_generator_object(
        __u: *mut unique_ptr<TqJSGeneratorObject, default_delete<TqJSGeneratorObject>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSGeneratorObject, default_delete<TqJSGeneratorObject>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSGeneratorObject>(*unique_ptr::<
            TqJSGeneratorObject,
            default_delete<TqJSGeneratorObject>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_global_object(
        __u: *mut unique_ptr<TqJSGlobalObject, default_delete<TqJSGlobalObject>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSGlobalObject, default_delete<TqJSGlobalObject>>::release(__u))
                .base
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSGlobalObject>(*unique_ptr::<
            TqJSGlobalObject,
            default_delete<TqJSGlobalObject>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_global_proxy(
        __u: *mut unique_ptr<TqJSGlobalProxy, default_delete<TqJSGlobalProxy>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSGlobalProxy, default_delete<TqJSGlobalProxy>>::release(__u))
                .base
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSGlobalProxy>(*unique_ptr::<
            TqJSGlobalProxy,
            default_delete<TqJSGlobalProxy>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_concat_helper(
        __u: *mut unique_ptr<TqJSIteratorConcatHelper, default_delete<TqJSIteratorConcatHelper>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<TqJSIteratorConcatHelper, default_delete<TqJSIteratorConcatHelper>>::release(
                    __u,
                ))
                .base
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSIteratorConcatHelper>(*unique_ptr::<
            TqJSIteratorConcatHelper,
            default_delete<TqJSIteratorConcatHelper>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_drop_helper(
        __u: *mut unique_ptr<TqJSIteratorDropHelper, default_delete<TqJSIteratorDropHelper>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSIteratorDropHelper, default_delete<TqJSIteratorDropHelper>>::release(
                __u,
            ))
            .base
            .base
            .base
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSIteratorDropHelper>(*unique_ptr::<
            TqJSIteratorDropHelper,
            default_delete<TqJSIteratorDropHelper>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_filter_helper(
        __u: *mut unique_ptr<TqJSIteratorFilterHelper, default_delete<TqJSIteratorFilterHelper>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<TqJSIteratorFilterHelper, default_delete<TqJSIteratorFilterHelper>>::release(
                    __u,
                ))
                .base
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSIteratorFilterHelper>(*unique_ptr::<
            TqJSIteratorFilterHelper,
            default_delete<TqJSIteratorFilterHelper>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_flat_map_helper(
        __u: *mut unique_ptr<TqJSIteratorFlatMapHelper, default_delete<TqJSIteratorFlatMapHelper>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<TqJSIteratorFlatMapHelper, default_delete<TqJSIteratorFlatMapHelper>>::release(
                    __u,
                ))
                .base
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSIteratorFlatMapHelper>(*unique_ptr::<
            TqJSIteratorFlatMapHelper,
            default_delete<TqJSIteratorFlatMapHelper>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_helper(
        __u: *mut unique_ptr<TqJSIteratorHelper, default_delete<TqJSIteratorHelper>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSIteratorHelper, default_delete<TqJSIteratorHelper>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSIteratorHelper>(*unique_ptr::<
            TqJSIteratorHelper,
            default_delete<TqJSIteratorHelper>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_helper_simple(
        __u: *mut unique_ptr<TqJSIteratorHelperSimple, default_delete<TqJSIteratorHelperSimple>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<TqJSIteratorHelperSimple, default_delete<TqJSIteratorHelperSimple>>::release(
                    __u,
                ))
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSIteratorHelperSimple>(*unique_ptr::<
            TqJSIteratorHelperSimple,
            default_delete<TqJSIteratorHelperSimple>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_map_helper(
        __u: *mut unique_ptr<TqJSIteratorMapHelper, default_delete<TqJSIteratorMapHelper>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSIteratorMapHelper, default_delete<TqJSIteratorMapHelper>>::release(__u))
                .base
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSIteratorMapHelper>(*unique_ptr::<
            TqJSIteratorMapHelper,
            default_delete<TqJSIteratorMapHelper>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_take_helper(
        __u: *mut unique_ptr<TqJSIteratorTakeHelper, default_delete<TqJSIteratorTakeHelper>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSIteratorTakeHelper, default_delete<TqJSIteratorTakeHelper>>::release(
                __u,
            ))
            .base
            .base
            .base
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSIteratorTakeHelper>(*unique_ptr::<
            TqJSIteratorTakeHelper,
            default_delete<TqJSIteratorTakeHelper>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_zip_helper(
        __u: *mut unique_ptr<TqJSIteratorZipHelper, default_delete<TqJSIteratorZipHelper>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSIteratorZipHelper, default_delete<TqJSIteratorZipHelper>>::release(__u))
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSIteratorZipHelper>(*unique_ptr::<
            TqJSIteratorZipHelper,
            default_delete<TqJSIteratorZipHelper>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_iterator_zip_keyed_helper(
        __u: *mut unique_ptr<TqJSIteratorZipKeyedHelper, default_delete<TqJSIteratorZipKeyedHelper>>,
    ) -> Self {
        let this = Self { __ptr: &raw mut (*unique_ptr::<TqJSIteratorZipKeyedHelper, default_delete<TqJSIteratorZipKeyedHelper>>::release(__u)).base.base.base.base.base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqJSIteratorZipKeyedHelper>(*unique_ptr::<
            TqJSIteratorZipKeyedHelper,
            default_delete<TqJSIteratorZipKeyedHelper>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_list_format(
        __u: *mut unique_ptr<TqJSListFormat, default_delete<TqJSListFormat>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSListFormat, default_delete<TqJSListFormat>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSListFormat>(*unique_ptr::<
            TqJSListFormat,
            default_delete<TqJSListFormat>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_locale(__u: *mut unique_ptr<TqJSLocale, default_delete<TqJSLocale>>) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSLocale, default_delete<TqJSLocale>>::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSLocale>(
            *unique_ptr::<TqJSLocale, default_delete<TqJSLocale>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_map(__u: *mut unique_ptr<TqJSMap, default_delete<TqJSMap>>) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSMap, default_delete<TqJSMap>>::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSMap>(*unique_ptr::<TqJSMap, default_delete<TqJSMap>>::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_map_iterator(
        __u: *mut unique_ptr<TqJSMapIterator, default_delete<TqJSMapIterator>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSMapIterator, default_delete<TqJSMapIterator>>::release(__u))
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSMapIterator>(*unique_ptr::<
            TqJSMapIterator,
            default_delete<TqJSMapIterator>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_message_object(
        __u: *mut unique_ptr<TqJSMessageObject, default_delete<TqJSMessageObject>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSMessageObject, default_delete<TqJSMessageObject>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSMessageObject>(*unique_ptr::<
            TqJSMessageObject,
            default_delete<TqJSMessageObject>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_module_namespace(
        __u: *mut unique_ptr<TqJSModuleNamespace, default_delete<TqJSModuleNamespace>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSModuleNamespace, default_delete<TqJSModuleNamespace>>::release(__u))
                .base
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSModuleNamespace>(*unique_ptr::<
            TqJSModuleNamespace,
            default_delete<TqJSModuleNamespace>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_number_format(
        __u: *mut unique_ptr<TqJSNumberFormat, default_delete<TqJSNumberFormat>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSNumberFormat, default_delete<TqJSNumberFormat>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSNumberFormat>(*unique_ptr::<
            TqJSNumberFormat,
            default_delete<TqJSNumberFormat>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_object(__u: *mut unique_ptr<TqJSObject, default_delete<TqJSObject>>) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSObject, default_delete<TqJSObject>>::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSObject>(
            *unique_ptr::<TqJSObject, default_delete<TqJSObject>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_object_with_embedder_slots(
        __u: *mut unique_ptr<TqJSObjectWithEmbedderSlots, default_delete<TqJSObjectWithEmbedderSlots>>,
    ) -> Self {
        let this = Self { __ptr: &raw mut (*unique_ptr::<TqJSObjectWithEmbedderSlots, default_delete<TqJSObjectWithEmbedderSlots>>::release(__u)).base.base.base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqJSObjectWithEmbedderSlots>(*unique_ptr::<
            TqJSObjectWithEmbedderSlots,
            default_delete<TqJSObjectWithEmbedderSlots>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_plural_rules(
        __u: *mut unique_ptr<TqJSPluralRules, default_delete<TqJSPluralRules>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSPluralRules, default_delete<TqJSPluralRules>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSPluralRules>(*unique_ptr::<
            TqJSPluralRules,
            default_delete<TqJSPluralRules>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_primitive_wrapper(
        __u: *mut unique_ptr<TqJSPrimitiveWrapper, default_delete<TqJSPrimitiveWrapper>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSPrimitiveWrapper, default_delete<TqJSPrimitiveWrapper>>::release(__u))
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSPrimitiveWrapper>(*unique_ptr::<
            TqJSPrimitiveWrapper,
            default_delete<TqJSPrimitiveWrapper>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_promise(
        __u: *mut unique_ptr<TqJSPromise, default_delete<TqJSPromise>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSPromise, default_delete<TqJSPromise>>::release(__u))
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSPromise>(
            *unique_ptr::<TqJSPromise, default_delete<TqJSPromise>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_proxy(__u: *mut unique_ptr<TqJSProxy, default_delete<TqJSProxy>>) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSProxy, default_delete<TqJSProxy>>::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSProxy>(
            *unique_ptr::<TqJSProxy, default_delete<TqJSProxy>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_rab_gsab_data_view(
        __u: *mut unique_ptr<TqJSRabGsabDataView, default_delete<TqJSRabGsabDataView>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSRabGsabDataView, default_delete<TqJSRabGsabDataView>>::release(__u))
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSRabGsabDataView>(*unique_ptr::<
            TqJSRabGsabDataView,
            default_delete<TqJSRabGsabDataView>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_raw_json(
        __u: *mut unique_ptr<TqJSRawJson, default_delete<TqJSRawJson>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSRawJson, default_delete<TqJSRawJson>>::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSRawJson>(
            *unique_ptr::<TqJSRawJson, default_delete<TqJSRawJson>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_receiver(
        __u: *mut unique_ptr<TqJSReceiver, default_delete<TqJSReceiver>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSReceiver, default_delete<TqJSReceiver>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSReceiver>(
            *unique_ptr::<TqJSReceiver, default_delete<TqJSReceiver>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_regexp(__u: *mut unique_ptr<TqJSRegExp, default_delete<TqJSRegExp>>) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSRegExp, default_delete<TqJSRegExp>>::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSRegExp>(
            *unique_ptr::<TqJSRegExp, default_delete<TqJSRegExp>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_regexp_string_iterator(
        __u: *mut unique_ptr<TqJSRegExpStringIterator, default_delete<TqJSRegExpStringIterator>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<TqJSRegExpStringIterator, default_delete<TqJSRegExpStringIterator>>::release(
                    __u,
                ))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSRegExpStringIterator>(*unique_ptr::<
            TqJSRegExpStringIterator,
            default_delete<TqJSRegExpStringIterator>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_relative_time_format(
        __u: *mut unique_ptr<TqJSRelativeTimeFormat, default_delete<TqJSRelativeTimeFormat>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSRelativeTimeFormat, default_delete<TqJSRelativeTimeFormat>>::release(
                __u,
            ))
            .base
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSRelativeTimeFormat>(*unique_ptr::<
            TqJSRelativeTimeFormat,
            default_delete<TqJSRelativeTimeFormat>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_segment_iterator(
        __u: *mut unique_ptr<TqJSSegmentIterator, default_delete<TqJSSegmentIterator>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSSegmentIterator, default_delete<TqJSSegmentIterator>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSSegmentIterator>(*unique_ptr::<
            TqJSSegmentIterator,
            default_delete<TqJSSegmentIterator>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_segmenter(
        __u: *mut unique_ptr<TqJSSegmenter, default_delete<TqJSSegmenter>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSSegmenter, default_delete<TqJSSegmenter>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSSegmenter>(
            *unique_ptr::<TqJSSegmenter, default_delete<TqJSSegmenter>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_segments(
        __u: *mut unique_ptr<TqJSSegments, default_delete<TqJSSegments>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSSegments, default_delete<TqJSSegments>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSSegments>(
            *unique_ptr::<TqJSSegments, default_delete<TqJSSegments>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_set(__u: *mut unique_ptr<TqJSSet, default_delete<TqJSSet>>) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSSet, default_delete<TqJSSet>>::release(__u)).base.base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSSet>(*unique_ptr::<TqJSSet, default_delete<TqJSSet>>::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_set_iterator(
        __u: *mut unique_ptr<TqJSSetIterator, default_delete<TqJSSetIterator>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSSetIterator, default_delete<TqJSSetIterator>>::release(__u))
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSSetIterator>(*unique_ptr::<
            TqJSSetIterator,
            default_delete<TqJSSetIterator>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_shadow_realm(
        __u: *mut unique_ptr<TqJSShadowRealm, default_delete<TqJSShadowRealm>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSShadowRealm, default_delete<TqJSShadowRealm>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSShadowRealm>(*unique_ptr::<
            TqJSShadowRealm,
            default_delete<TqJSShadowRealm>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_special_object(
        __u: *mut unique_ptr<TqJSSpecialObject, default_delete<TqJSSpecialObject>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSSpecialObject, default_delete<TqJSSpecialObject>>::release(__u))
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSSpecialObject>(*unique_ptr::<
            TqJSSpecialObject,
            default_delete<TqJSSpecialObject>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_string_iterator(
        __u: *mut unique_ptr<TqJSStringIterator, default_delete<TqJSStringIterator>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSStringIterator, default_delete<TqJSStringIterator>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSStringIterator>(*unique_ptr::<
            TqJSStringIterator,
            default_delete<TqJSStringIterator>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_sync_disposable_stack(
        __u: *mut unique_ptr<TqJSSyncDisposableStack, default_delete<TqJSSyncDisposableStack>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSSyncDisposableStack, default_delete<TqJSSyncDisposableStack>>::release(
                __u,
            ))
            .base
            .base
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSSyncDisposableStack>(*unique_ptr::<
            TqJSSyncDisposableStack,
            default_delete<TqJSSyncDisposableStack>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_temporal_duration(
        __u: *mut unique_ptr<TqJSTemporalDuration, default_delete<TqJSTemporalDuration>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSTemporalDuration, default_delete<TqJSTemporalDuration>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSTemporalDuration>(*unique_ptr::<
            TqJSTemporalDuration,
            default_delete<TqJSTemporalDuration>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_temporal_instant(
        __u: *mut unique_ptr<TqJSTemporalInstant, default_delete<TqJSTemporalInstant>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSTemporalInstant, default_delete<TqJSTemporalInstant>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSTemporalInstant>(*unique_ptr::<
            TqJSTemporalInstant,
            default_delete<TqJSTemporalInstant>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_temporal_plain_date(
        __u: *mut unique_ptr<TqJSTemporalPlainDate, default_delete<TqJSTemporalPlainDate>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSTemporalPlainDate, default_delete<TqJSTemporalPlainDate>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSTemporalPlainDate>(*unique_ptr::<
            TqJSTemporalPlainDate,
            default_delete<TqJSTemporalPlainDate>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_temporal_plain_date_time(
        __u: *mut unique_ptr<TqJSTemporalPlainDateTime, default_delete<TqJSTemporalPlainDateTime>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<TqJSTemporalPlainDateTime, default_delete<TqJSTemporalPlainDateTime>>::release(
                    __u,
                ))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSTemporalPlainDateTime>(*unique_ptr::<
            TqJSTemporalPlainDateTime,
            default_delete<TqJSTemporalPlainDateTime>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_temporal_plain_month_day(
        __u: *mut unique_ptr<TqJSTemporalPlainMonthDay, default_delete<TqJSTemporalPlainMonthDay>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<TqJSTemporalPlainMonthDay, default_delete<TqJSTemporalPlainMonthDay>>::release(
                    __u,
                ))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSTemporalPlainMonthDay>(*unique_ptr::<
            TqJSTemporalPlainMonthDay,
            default_delete<TqJSTemporalPlainMonthDay>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_temporal_plain_time(
        __u: *mut unique_ptr<TqJSTemporalPlainTime, default_delete<TqJSTemporalPlainTime>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSTemporalPlainTime, default_delete<TqJSTemporalPlainTime>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSTemporalPlainTime>(*unique_ptr::<
            TqJSTemporalPlainTime,
            default_delete<TqJSTemporalPlainTime>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_temporal_plain_year_month(
        __u: *mut unique_ptr<TqJSTemporalPlainYearMonth, default_delete<TqJSTemporalPlainYearMonth>>,
    ) -> Self {
        let this = Self { __ptr: &raw mut (*unique_ptr::<TqJSTemporalPlainYearMonth, default_delete<TqJSTemporalPlainYearMonth>>::release(__u)).base.base.base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqJSTemporalPlainYearMonth>(*unique_ptr::<
            TqJSTemporalPlainYearMonth,
            default_delete<TqJSTemporalPlainYearMonth>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_temporal_zoned_date_time(
        __u: *mut unique_ptr<TqJSTemporalZonedDateTime, default_delete<TqJSTemporalZonedDateTime>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<TqJSTemporalZonedDateTime, default_delete<TqJSTemporalZonedDateTime>>::release(
                    __u,
                ))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSTemporalZonedDateTime>(*unique_ptr::<
            TqJSTemporalZonedDateTime,
            default_delete<TqJSTemporalZonedDateTime>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_typed_array(
        __u: *mut unique_ptr<TqJSTypedArray, default_delete<TqJSTypedArray>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSTypedArray, default_delete<TqJSTypedArray>>::release(__u))
                .base
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSTypedArray>(*unique_ptr::<
            TqJSTypedArray,
            default_delete<TqJSTypedArray>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_jsv8_break_iterator(
        __u: *mut unique_ptr<TqJSV8BreakIterator, default_delete<TqJSV8BreakIterator>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSV8BreakIterator, default_delete<TqJSV8BreakIterator>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSV8BreakIterator>(*unique_ptr::<
            TqJSV8BreakIterator,
            default_delete<TqJSV8BreakIterator>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_valid_iterator_wrapper(
        __u: *mut unique_ptr<TqJSValidIteratorWrapper, default_delete<TqJSValidIteratorWrapper>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<TqJSValidIteratorWrapper, default_delete<TqJSValidIteratorWrapper>>::release(
                    __u,
                ))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSValidIteratorWrapper>(*unique_ptr::<
            TqJSValidIteratorWrapper,
            default_delete<TqJSValidIteratorWrapper>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_weak_collection(
        __u: *mut unique_ptr<TqJSWeakCollection, default_delete<TqJSWeakCollection>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSWeakCollection, default_delete<TqJSWeakCollection>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSWeakCollection>(*unique_ptr::<
            TqJSWeakCollection,
            default_delete<TqJSWeakCollection>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_weak_map(
        __u: *mut unique_ptr<TqJSWeakMap, default_delete<TqJSWeakMap>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSWeakMap, default_delete<TqJSWeakMap>>::release(__u))
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSWeakMap>(
            *unique_ptr::<TqJSWeakMap, default_delete<TqJSWeakMap>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_weak_ref(
        __u: *mut unique_ptr<TqJSWeakRef, default_delete<TqJSWeakRef>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSWeakRef, default_delete<TqJSWeakRef>>::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSWeakRef>(
            *unique_ptr::<TqJSWeakRef, default_delete<TqJSWeakRef>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_weak_set(
        __u: *mut unique_ptr<TqJSWeakSet, default_delete<TqJSWeakSet>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSWeakSet, default_delete<TqJSWeakSet>>::release(__u))
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSWeakSet>(
            *unique_ptr::<TqJSWeakSet, default_delete<TqJSWeakSet>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_js_wrapped_function(
        __u: *mut unique_ptr<TqJSWrappedFunction, default_delete<TqJSWrappedFunction>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqJSWrappedFunction, default_delete<TqJSWrappedFunction>>::release(__u))
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqJSWrappedFunction>(*unique_ptr::<
            TqJSWrappedFunction,
            default_delete<TqJSWrappedFunction>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_map(__u: *mut unique_ptr<TqMap, default_delete<TqMap>>) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqMap, default_delete<TqMap>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqMap>(*unique_ptr::<TqMap, default_delete<TqMap>>::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_mega_dom_handler(
        __u: *mut unique_ptr<TqMegaDomHandler, default_delete<TqMegaDomHandler>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqMegaDomHandler, default_delete<TqMegaDomHandler>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqMegaDomHandler>(*unique_ptr::<
            TqMegaDomHandler,
            default_delete<TqMegaDomHandler>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_microtask(__u: *mut unique_ptr<TqMicrotask, default_delete<TqMicrotask>>) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqMicrotask, default_delete<TqMicrotask>>::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqMicrotask>(
            *unique_ptr::<TqMicrotask, default_delete<TqMicrotask>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_module(__u: *mut unique_ptr<TqModule, default_delete<TqModule>>) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqModule, default_delete<TqModule>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqModule>(
            *unique_ptr::<TqModule, default_delete<TqModule>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_module_request(
        __u: *mut unique_ptr<TqModuleRequest, default_delete<TqModuleRequest>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqModuleRequest, default_delete<TqModuleRequest>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqModuleRequest>(*unique_ptr::<
            TqModuleRequest,
            default_delete<TqModuleRequest>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_name(__u: *mut unique_ptr<TqName, default_delete<TqName>>) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqName, default_delete<TqName>>::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqName>(*unique_ptr::<TqName, default_delete<TqName>>::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_object_boilerplate_description(
        __u: *mut unique_ptr<TqObjectBoilerplateDescription, default_delete<TqObjectBoilerplateDescription>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<
                TqObjectBoilerplateDescription,
                default_delete<TqObjectBoilerplateDescription>,
            >::release(__u))
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqObjectBoilerplateDescription>(*unique_ptr::<
            TqObjectBoilerplateDescription,
            default_delete<TqObjectBoilerplateDescription>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_object_template_info(
        __u: *mut unique_ptr<TqObjectTemplateInfo, default_delete<TqObjectTemplateInfo>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqObjectTemplateInfo, default_delete<TqObjectTemplateInfo>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqObjectTemplateInfo>(*unique_ptr::<
            TqObjectTemplateInfo,
            default_delete<TqObjectTemplateInfo>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_oddball(__u: *mut unique_ptr<TqOddball, default_delete<TqOddball>>) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqOddball, default_delete<TqOddball>>::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqOddball>(
            *unique_ptr::<TqOddball, default_delete<TqOddball>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_on_heap_basic_block_profiler_data(
        __u: *mut unique_ptr<TqOnHeapBasicBlockProfilerData, default_delete<TqOnHeapBasicBlockProfilerData>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<
                TqOnHeapBasicBlockProfilerData,
                default_delete<TqOnHeapBasicBlockProfilerData>,
            >::release(__u))
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqOnHeapBasicBlockProfilerData>(*unique_ptr::<
            TqOnHeapBasicBlockProfilerData,
            default_delete<TqOnHeapBasicBlockProfilerData>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_preparse_data(
        __u: *mut unique_ptr<TqPreparseData, default_delete<TqPreparseData>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqPreparseData, default_delete<TqPreparseData>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqPreparseData>(*unique_ptr::<
            TqPreparseData,
            default_delete<TqPreparseData>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_primitive_heap_object(
        __u: *mut unique_ptr<TqPrimitiveHeapObject, default_delete<TqPrimitiveHeapObject>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqPrimitiveHeapObject, default_delete<TqPrimitiveHeapObject>>::release(__u))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqPrimitiveHeapObject>(*unique_ptr::<
            TqPrimitiveHeapObject,
            default_delete<TqPrimitiveHeapObject>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_promise_capability(
        __u: *mut unique_ptr<TqPromiseCapability, default_delete<TqPromiseCapability>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqPromiseCapability, default_delete<TqPromiseCapability>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqPromiseCapability>(*unique_ptr::<
            TqPromiseCapability,
            default_delete<TqPromiseCapability>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_promise_fulfill_reaction_job_task(
        __u: *mut unique_ptr<TqPromiseFulfillReactionJobTask, default_delete<TqPromiseFulfillReactionJobTask>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<
                TqPromiseFulfillReactionJobTask,
                default_delete<TqPromiseFulfillReactionJobTask>,
            >::release(__u))
            .base
            .base
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqPromiseFulfillReactionJobTask>(*unique_ptr::<
            TqPromiseFulfillReactionJobTask,
            default_delete<TqPromiseFulfillReactionJobTask>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_promise_reaction(
        __u: *mut unique_ptr<TqPromiseReaction, default_delete<TqPromiseReaction>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqPromiseReaction, default_delete<TqPromiseReaction>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqPromiseReaction>(*unique_ptr::<
            TqPromiseReaction,
            default_delete<TqPromiseReaction>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_promise_reaction_job_task(
        __u: *mut unique_ptr<TqPromiseReactionJobTask, default_delete<TqPromiseReactionJobTask>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<TqPromiseReactionJobTask, default_delete<TqPromiseReactionJobTask>>::release(
                    __u,
                ))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqPromiseReactionJobTask>(*unique_ptr::<
            TqPromiseReactionJobTask,
            default_delete<TqPromiseReactionJobTask>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_promise_reject_reaction_job_task(
        __u: *mut unique_ptr<TqPromiseRejectReactionJobTask, default_delete<TqPromiseRejectReactionJobTask>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<
                TqPromiseRejectReactionJobTask,
                default_delete<TqPromiseRejectReactionJobTask>,
            >::release(__u))
            .base
            .base
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqPromiseRejectReactionJobTask>(*unique_ptr::<
            TqPromiseRejectReactionJobTask,
            default_delete<TqPromiseRejectReactionJobTask>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_promise_resolve_thenable_job_task(
        __u: *mut unique_ptr<TqPromiseResolveThenableJobTask, default_delete<TqPromiseResolveThenableJobTask>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<
                TqPromiseResolveThenableJobTask,
                default_delete<TqPromiseResolveThenableJobTask>,
            >::release(__u))
            .base
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqPromiseResolveThenableJobTask>(*unique_ptr::<
            TqPromiseResolveThenableJobTask,
            default_delete<TqPromiseResolveThenableJobTask>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_property_array(
        __u: *mut unique_ptr<TqPropertyArray, default_delete<TqPropertyArray>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqPropertyArray, default_delete<TqPropertyArray>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqPropertyArray>(*unique_ptr::<
            TqPropertyArray,
            default_delete<TqPropertyArray>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_property_cell(
        __u: *mut unique_ptr<TqPropertyCell, default_delete<TqPropertyCell>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqPropertyCell, default_delete<TqPropertyCell>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqPropertyCell>(*unique_ptr::<
            TqPropertyCell,
            default_delete<TqPropertyCell>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_property_descriptor_object(
        __u: *mut unique_ptr<TqPropertyDescriptorObject, default_delete<TqPropertyDescriptorObject>>,
    ) -> Self {
        let this = Self { __ptr: &raw mut (*unique_ptr::<TqPropertyDescriptorObject, default_delete<TqPropertyDescriptorObject>>::release(__u)).base.base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqPropertyDescriptorObject>(*unique_ptr::<
            TqPropertyDescriptorObject,
            default_delete<TqPropertyDescriptorObject>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_protected_fixed_array(
        __u: *mut unique_ptr<TqProtectedFixedArray, default_delete<TqProtectedFixedArray>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqProtectedFixedArray, default_delete<TqProtectedFixedArray>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqProtectedFixedArray>(*unique_ptr::<
            TqProtectedFixedArray,
            default_delete<TqProtectedFixedArray>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_protected_weak_fixed_array(
        __u: *mut unique_ptr<TqProtectedWeakFixedArray, default_delete<TqProtectedWeakFixedArray>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<TqProtectedWeakFixedArray, default_delete<TqProtectedWeakFixedArray>>::release(
                    __u,
                ))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqProtectedWeakFixedArray>(*unique_ptr::<
            TqProtectedWeakFixedArray,
            default_delete<TqProtectedWeakFixedArray>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_prototype_info(
        __u: *mut unique_ptr<TqPrototypeInfo, default_delete<TqPrototypeInfo>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqPrototypeInfo, default_delete<TqPrototypeInfo>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqPrototypeInfo>(*unique_ptr::<
            TqPrototypeInfo,
            default_delete<TqPrototypeInfo>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_prototype_shared_closure_info(
        __u: *mut unique_ptr<TqPrototypeSharedClosureInfo, default_delete<TqPrototypeSharedClosureInfo>>,
    ) -> Self {
        let this =
            Self {
                __ptr: &raw mut (*unique_ptr::<
                    TqPrototypeSharedClosureInfo,
                    default_delete<TqPrototypeSharedClosureInfo>,
                >::release(__u))
                .base
                .base
                .base,
                _of: std::marker::PhantomData,
            };
        _ = default_delete::<TqObject>::new::<TqPrototypeSharedClosureInfo>(*unique_ptr::<
            TqPrototypeSharedClosureInfo,
            default_delete<TqPrototypeSharedClosureInfo>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_regexp_boilerplate_description(
        __u: *mut unique_ptr<TqRegExpBoilerplateDescription, default_delete<TqRegExpBoilerplateDescription>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<
                TqRegExpBoilerplateDescription,
                default_delete<TqRegExpBoilerplateDescription>,
            >::release(__u))
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqRegExpBoilerplateDescription>(*unique_ptr::<
            TqRegExpBoilerplateDescription,
            default_delete<TqRegExpBoilerplateDescription>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_regexp_data(
        __u: *mut unique_ptr<TqRegExpData, default_delete<TqRegExpData>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqRegExpData, default_delete<TqRegExpData>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqRegExpData>(
            *unique_ptr::<TqRegExpData, default_delete<TqRegExpData>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_regexp_data_wrapper(
        __u: *mut unique_ptr<TqRegExpDataWrapper, default_delete<TqRegExpDataWrapper>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqRegExpDataWrapper, default_delete<TqRegExpDataWrapper>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqRegExpDataWrapper>(*unique_ptr::<
            TqRegExpDataWrapper,
            default_delete<TqRegExpDataWrapper>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_regexp_match_info(
        __u: *mut unique_ptr<TqRegExpMatchInfo, default_delete<TqRegExpMatchInfo>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqRegExpMatchInfo, default_delete<TqRegExpMatchInfo>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqRegExpMatchInfo>(*unique_ptr::<
            TqRegExpMatchInfo,
            default_delete<TqRegExpMatchInfo>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_scope_info(
        __u: *mut unique_ptr<TqScopeInfo, default_delete<TqScopeInfo>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqScopeInfo, default_delete<TqScopeInfo>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqScopeInfo>(
            *unique_ptr::<TqScopeInfo, default_delete<TqScopeInfo>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_script(__u: *mut unique_ptr<TqScript, default_delete<TqScript>>) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqScript, default_delete<TqScript>>::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqScript>(
            *unique_ptr::<TqScript, default_delete<TqScript>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_script_context_table(
        __u: *mut unique_ptr<TqScriptContextTable, default_delete<TqScriptContextTable>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqScriptContextTable, default_delete<TqScriptContextTable>>::release(__u))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqScriptContextTable>(*unique_ptr::<
            TqScriptContextTable,
            default_delete<TqScriptContextTable>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_script_or_module(
        __u: *mut unique_ptr<TqScriptOrModule, default_delete<TqScriptOrModule>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqScriptOrModule, default_delete<TqScriptOrModule>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqScriptOrModule>(*unique_ptr::<
            TqScriptOrModule,
            default_delete<TqScriptOrModule>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_seq_one_byte_string(
        __u: *mut unique_ptr<TqSeqOneByteString, default_delete<TqSeqOneByteString>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqSeqOneByteString, default_delete<TqSeqOneByteString>>::release(__u))
                .base
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSeqOneByteString>(*unique_ptr::<
            TqSeqOneByteString,
            default_delete<TqSeqOneByteString>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_seq_two_byte_string(
        __u: *mut unique_ptr<TqSeqTwoByteString, default_delete<TqSeqTwoByteString>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqSeqTwoByteString, default_delete<TqSeqTwoByteString>>::release(__u))
                .base
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSeqTwoByteString>(*unique_ptr::<
            TqSeqTwoByteString,
            default_delete<TqSeqTwoByteString>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_shared_function_info(
        __u: *mut unique_ptr<TqSharedFunctionInfo, default_delete<TqSharedFunctionInfo>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqSharedFunctionInfo, default_delete<TqSharedFunctionInfo>>::release(__u))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSharedFunctionInfo>(*unique_ptr::<
            TqSharedFunctionInfo,
            default_delete<TqSharedFunctionInfo>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_shared_function_info_wrapper(
        __u: *mut unique_ptr<TqSharedFunctionInfoWrapper, default_delete<TqSharedFunctionInfoWrapper>>,
    ) -> Self {
        let this = Self { __ptr: &raw mut (*unique_ptr::<TqSharedFunctionInfoWrapper, default_delete<TqSharedFunctionInfoWrapper>>::release(__u)).base.base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqSharedFunctionInfoWrapper>(*unique_ptr::<
            TqSharedFunctionInfoWrapper,
            default_delete<TqSharedFunctionInfoWrapper>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_sliced_string(
        __u: *mut unique_ptr<TqSlicedString, default_delete<TqSlicedString>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqSlicedString, default_delete<TqSlicedString>>::release(__u))
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSlicedString>(*unique_ptr::<
            TqSlicedString,
            default_delete<TqSlicedString>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_sloppy_arguments_elements(
        __u: *mut unique_ptr<TqSloppyArgumentsElements, default_delete<TqSloppyArgumentsElements>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<TqSloppyArgumentsElements, default_delete<TqSloppyArgumentsElements>>::release(
                    __u,
                ))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSloppyArgumentsElements>(*unique_ptr::<
            TqSloppyArgumentsElements,
            default_delete<TqSloppyArgumentsElements>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_small_ordered_hash_map(
        __u: *mut unique_ptr<TqSmallOrderedHashMap, default_delete<TqSmallOrderedHashMap>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqSmallOrderedHashMap, default_delete<TqSmallOrderedHashMap>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSmallOrderedHashMap>(*unique_ptr::<
            TqSmallOrderedHashMap,
            default_delete<TqSmallOrderedHashMap>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_small_ordered_hash_set(
        __u: *mut unique_ptr<TqSmallOrderedHashSet, default_delete<TqSmallOrderedHashSet>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqSmallOrderedHashSet, default_delete<TqSmallOrderedHashSet>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSmallOrderedHashSet>(*unique_ptr::<
            TqSmallOrderedHashSet,
            default_delete<TqSmallOrderedHashSet>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_small_ordered_hash_table(
        __u: *mut unique_ptr<TqSmallOrderedHashTable, default_delete<TqSmallOrderedHashTable>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqSmallOrderedHashTable, default_delete<TqSmallOrderedHashTable>>::release(
                __u,
            ))
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSmallOrderedHashTable>(*unique_ptr::<
            TqSmallOrderedHashTable,
            default_delete<TqSmallOrderedHashTable>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_small_ordered_name_dictionary(
        __u: *mut unique_ptr<TqSmallOrderedNameDictionary, default_delete<TqSmallOrderedNameDictionary>>,
    ) -> Self {
        let this =
            Self {
                __ptr: &raw mut (*unique_ptr::<
                    TqSmallOrderedNameDictionary,
                    default_delete<TqSmallOrderedNameDictionary>,
                >::release(__u))
                .base
                .base
                .base,
                _of: std::marker::PhantomData,
            };
        _ = default_delete::<TqObject>::new::<TqSmallOrderedNameDictionary>(*unique_ptr::<
            TqSmallOrderedNameDictionary,
            default_delete<TqSmallOrderedNameDictionary>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_sort_state(
        __u: *mut unique_ptr<TqSortState, default_delete<TqSortState>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqSortState, default_delete<TqSortState>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSortState>(
            *unique_ptr::<TqSortState, default_delete<TqSortState>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_source_text_module(
        __u: *mut unique_ptr<TqSourceTextModule, default_delete<TqSourceTextModule>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqSourceTextModule, default_delete<TqSourceTextModule>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSourceTextModule>(*unique_ptr::<
            TqSourceTextModule,
            default_delete<TqSourceTextModule>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_source_text_module_info_entry(
        __u: *mut unique_ptr<TqSourceTextModuleInfoEntry, default_delete<TqSourceTextModuleInfoEntry>>,
    ) -> Self {
        let this = Self { __ptr: &raw mut (*unique_ptr::<TqSourceTextModuleInfoEntry, default_delete<TqSourceTextModuleInfoEntry>>::release(__u)).base.base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqSourceTextModuleInfoEntry>(*unique_ptr::<
            TqSourceTextModuleInfoEntry,
            default_delete<TqSourceTextModuleInfoEntry>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_stack_frame_info(
        __u: *mut unique_ptr<TqStackFrameInfo, default_delete<TqStackFrameInfo>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqStackFrameInfo, default_delete<TqStackFrameInfo>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqStackFrameInfo>(*unique_ptr::<
            TqStackFrameInfo,
            default_delete<TqStackFrameInfo>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_stack_trace_info(
        __u: *mut unique_ptr<TqStackTraceInfo, default_delete<TqStackTraceInfo>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqStackTraceInfo, default_delete<TqStackTraceInfo>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqStackTraceInfo>(*unique_ptr::<
            TqStackTraceInfo,
            default_delete<TqStackTraceInfo>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_string(__u: *mut unique_ptr<TqString, default_delete<TqString>>) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqString, default_delete<TqString>>::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqString>(
            *unique_ptr::<TqString, default_delete<TqString>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_struct(__u: *mut unique_ptr<TqStruct, default_delete<TqStruct>>) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqStruct, default_delete<TqStruct>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqStruct>(
            *unique_ptr::<TqStruct, default_delete<TqStruct>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_swiss_name_dictionary(
        __u: *mut unique_ptr<TqSwissNameDictionary, default_delete<TqSwissNameDictionary>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqSwissNameDictionary, default_delete<TqSwissNameDictionary>>::release(__u))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSwissNameDictionary>(*unique_ptr::<
            TqSwissNameDictionary,
            default_delete<TqSwissNameDictionary>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_symbol(__u: *mut unique_ptr<TqSymbol, default_delete<TqSymbol>>) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqSymbol, default_delete<TqSymbol>>::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSymbol>(
            *unique_ptr::<TqSymbol, default_delete<TqSymbol>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_synthetic_module(
        __u: *mut unique_ptr<TqSyntheticModule, default_delete<TqSyntheticModule>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqSyntheticModule, default_delete<TqSyntheticModule>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqSyntheticModule>(*unique_ptr::<
            TqSyntheticModule,
            default_delete<TqSyntheticModule>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_template_info(
        __u: *mut unique_ptr<TqTemplateInfo, default_delete<TqTemplateInfo>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqTemplateInfo, default_delete<TqTemplateInfo>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTemplateInfo>(*unique_ptr::<
            TqTemplateInfo,
            default_delete<TqTemplateInfo>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_template_info_with_properties(
        __u: *mut unique_ptr<TqTemplateInfoWithProperties, default_delete<TqTemplateInfoWithProperties>>,
    ) -> Self {
        let this =
            Self {
                __ptr: &raw mut (*unique_ptr::<
                    TqTemplateInfoWithProperties,
                    default_delete<TqTemplateInfoWithProperties>,
                >::release(__u))
                .base
                .base
                .base,
                _of: std::marker::PhantomData,
            };
        _ = default_delete::<TqObject>::new::<TqTemplateInfoWithProperties>(*unique_ptr::<
            TqTemplateInfoWithProperties,
            default_delete<TqTemplateInfoWithProperties>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_template_object_description(
        __u: *mut unique_ptr<TqTemplateObjectDescription, default_delete<TqTemplateObjectDescription>>,
    ) -> Self {
        let this = Self { __ptr: &raw mut (*unique_ptr::<TqTemplateObjectDescription, default_delete<TqTemplateObjectDescription>>::release(__u)).base.base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqTemplateObjectDescription>(*unique_ptr::<
            TqTemplateObjectDescription,
            default_delete<TqTemplateObjectDescription>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_thin_string(
        __u: *mut unique_ptr<TqThinString, default_delete<TqThinString>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqThinString, default_delete<TqThinString>>::release(__u))
                .base
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqThinString>(
            *unique_ptr::<TqThinString, default_delete<TqThinString>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_trusted_byte_array(
        __u: *mut unique_ptr<TqTrustedByteArray, default_delete<TqTrustedByteArray>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqTrustedByteArray, default_delete<TqTrustedByteArray>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTrustedByteArray>(*unique_ptr::<
            TqTrustedByteArray,
            default_delete<TqTrustedByteArray>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_trusted_fixed_array(
        __u: *mut unique_ptr<TqTrustedFixedArray, default_delete<TqTrustedFixedArray>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqTrustedFixedArray, default_delete<TqTrustedFixedArray>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTrustedFixedArray>(*unique_ptr::<
            TqTrustedFixedArray,
            default_delete<TqTrustedFixedArray>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_trusted_fixed_array_base(
        __u: *mut unique_ptr<TqTrustedFixedArrayBase, default_delete<TqTrustedFixedArrayBase>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqTrustedFixedArrayBase, default_delete<TqTrustedFixedArrayBase>>::release(
                __u,
            ))
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTrustedFixedArrayBase>(*unique_ptr::<
            TqTrustedFixedArrayBase,
            default_delete<TqTrustedFixedArrayBase>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_trusted_foreign(
        __u: *mut unique_ptr<TqTrustedForeign, default_delete<TqTrustedForeign>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqTrustedForeign, default_delete<TqTrustedForeign>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTrustedForeign>(*unique_ptr::<
            TqTrustedForeign,
            default_delete<TqTrustedForeign>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_trusted_object(
        __u: *mut unique_ptr<TqTrustedObject, default_delete<TqTrustedObject>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqTrustedObject, default_delete<TqTrustedObject>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTrustedObject>(*unique_ptr::<
            TqTrustedObject,
            default_delete<TqTrustedObject>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_trusted_weak_fixed_array(
        __u: *mut unique_ptr<TqTrustedWeakFixedArray, default_delete<TqTrustedWeakFixedArray>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqTrustedWeakFixedArray, default_delete<TqTrustedWeakFixedArray>>::release(
                __u,
            ))
            .base
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTrustedWeakFixedArray>(*unique_ptr::<
            TqTrustedWeakFixedArray,
            default_delete<TqTrustedWeakFixedArray>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turbofan_bitset_type(
        __u: *mut unique_ptr<TqTurbofanBitsetType, default_delete<TqTurbofanBitsetType>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqTurbofanBitsetType, default_delete<TqTurbofanBitsetType>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurbofanBitsetType>(*unique_ptr::<
            TqTurbofanBitsetType,
            default_delete<TqTurbofanBitsetType>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turbofan_heap_constant_type(
        __u: *mut unique_ptr<TqTurbofanHeapConstantType, default_delete<TqTurbofanHeapConstantType>>,
    ) -> Self {
        let this = Self { __ptr: &raw mut (*unique_ptr::<TqTurbofanHeapConstantType, default_delete<TqTurbofanHeapConstantType>>::release(__u)).base.base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqTurbofanHeapConstantType>(*unique_ptr::<
            TqTurbofanHeapConstantType,
            default_delete<TqTurbofanHeapConstantType>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turbofan_other_number_constant_type(
        __u: *mut unique_ptr<TqTurbofanOtherNumberConstantType, default_delete<TqTurbofanOtherNumberConstantType>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<
                TqTurbofanOtherNumberConstantType,
                default_delete<TqTurbofanOtherNumberConstantType>,
            >::release(__u))
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurbofanOtherNumberConstantType>(*unique_ptr::<
            TqTurbofanOtherNumberConstantType,
            default_delete<TqTurbofanOtherNumberConstantType>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turbofan_range_type(
        __u: *mut unique_ptr<TqTurbofanRangeType, default_delete<TqTurbofanRangeType>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqTurbofanRangeType, default_delete<TqTurbofanRangeType>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurbofanRangeType>(*unique_ptr::<
            TqTurbofanRangeType,
            default_delete<TqTurbofanRangeType>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turbofan_type(
        __u: *mut unique_ptr<TqTurbofanType, default_delete<TqTurbofanType>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqTurbofanType, default_delete<TqTurbofanType>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurbofanType>(*unique_ptr::<
            TqTurbofanType,
            default_delete<TqTurbofanType>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turbofan_union_type(
        __u: *mut unique_ptr<TqTurbofanUnionType, default_delete<TqTurbofanUnionType>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqTurbofanUnionType, default_delete<TqTurbofanUnionType>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurbofanUnionType>(*unique_ptr::<
            TqTurbofanUnionType,
            default_delete<TqTurbofanUnionType>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_float64_range_type(
        __u: *mut unique_ptr<TqTurboshaftFloat64RangeType, default_delete<TqTurboshaftFloat64RangeType>>,
    ) -> Self {
        let this =
            Self {
                __ptr: &raw mut (*unique_ptr::<
                    TqTurboshaftFloat64RangeType,
                    default_delete<TqTurboshaftFloat64RangeType>,
                >::release(__u))
                .base
                .base
                .base
                .base,
                _of: std::marker::PhantomData,
            };
        _ = default_delete::<TqObject>::new::<TqTurboshaftFloat64RangeType>(*unique_ptr::<
            TqTurboshaftFloat64RangeType,
            default_delete<TqTurboshaftFloat64RangeType>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_float64_set_type(
        __u: *mut unique_ptr<TqTurboshaftFloat64SetType, default_delete<TqTurboshaftFloat64SetType>>,
    ) -> Self {
        let this = Self { __ptr: &raw mut (*unique_ptr::<TqTurboshaftFloat64SetType, default_delete<TqTurboshaftFloat64SetType>>::release(__u)).base.base.base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqTurboshaftFloat64SetType>(*unique_ptr::<
            TqTurboshaftFloat64SetType,
            default_delete<TqTurboshaftFloat64SetType>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_float64_type(
        __u: *mut unique_ptr<TqTurboshaftFloat64Type, default_delete<TqTurboshaftFloat64Type>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqTurboshaftFloat64Type, default_delete<TqTurboshaftFloat64Type>>::release(
                __u,
            ))
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurboshaftFloat64Type>(*unique_ptr::<
            TqTurboshaftFloat64Type,
            default_delete<TqTurboshaftFloat64Type>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_type(
        __u: *mut unique_ptr<TqTurboshaftType, default_delete<TqTurboshaftType>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqTurboshaftType, default_delete<TqTurboshaftType>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurboshaftType>(*unique_ptr::<
            TqTurboshaftType,
            default_delete<TqTurboshaftType>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_word32_range_type(
        __u: *mut unique_ptr<TqTurboshaftWord32RangeType, default_delete<TqTurboshaftWord32RangeType>>,
    ) -> Self {
        let this = Self { __ptr: &raw mut (*unique_ptr::<TqTurboshaftWord32RangeType, default_delete<TqTurboshaftWord32RangeType>>::release(__u)).base.base.base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqTurboshaftWord32RangeType>(*unique_ptr::<
            TqTurboshaftWord32RangeType,
            default_delete<TqTurboshaftWord32RangeType>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_word32_set_type(
        __u: *mut unique_ptr<TqTurboshaftWord32SetType, default_delete<TqTurboshaftWord32SetType>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<TqTurboshaftWord32SetType, default_delete<TqTurboshaftWord32SetType>>::release(
                    __u,
                ))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurboshaftWord32SetType>(*unique_ptr::<
            TqTurboshaftWord32SetType,
            default_delete<TqTurboshaftWord32SetType>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_word32_type(
        __u: *mut unique_ptr<TqTurboshaftWord32Type, default_delete<TqTurboshaftWord32Type>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqTurboshaftWord32Type, default_delete<TqTurboshaftWord32Type>>::release(
                __u,
            ))
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurboshaftWord32Type>(*unique_ptr::<
            TqTurboshaftWord32Type,
            default_delete<TqTurboshaftWord32Type>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_word64_range_type(
        __u: *mut unique_ptr<TqTurboshaftWord64RangeType, default_delete<TqTurboshaftWord64RangeType>>,
    ) -> Self {
        let this = Self { __ptr: &raw mut (*unique_ptr::<TqTurboshaftWord64RangeType, default_delete<TqTurboshaftWord64RangeType>>::release(__u)).base.base.base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqTurboshaftWord64RangeType>(*unique_ptr::<
            TqTurboshaftWord64RangeType,
            default_delete<TqTurboshaftWord64RangeType>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_word64_set_type(
        __u: *mut unique_ptr<TqTurboshaftWord64SetType, default_delete<TqTurboshaftWord64SetType>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<TqTurboshaftWord64SetType, default_delete<TqTurboshaftWord64SetType>>::release(
                    __u,
                ))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurboshaftWord64SetType>(*unique_ptr::<
            TqTurboshaftWord64SetType,
            default_delete<TqTurboshaftWord64SetType>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_turboshaft_word64_type(
        __u: *mut unique_ptr<TqTurboshaftWord64Type, default_delete<TqTurboshaftWord64Type>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqTurboshaftWord64Type, default_delete<TqTurboshaftWord64Type>>::release(
                __u,
            ))
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqTurboshaftWord64Type>(*unique_ptr::<
            TqTurboshaftWord64Type,
            default_delete<TqTurboshaftWord64Type>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_uncompiled_data(
        __u: *mut unique_ptr<TqUncompiledData, default_delete<TqUncompiledData>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqUncompiledData, default_delete<TqUncompiledData>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqUncompiledData>(*unique_ptr::<
            TqUncompiledData,
            default_delete<TqUncompiledData>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_uncompiled_data_with_preparse_data(
        __u: *mut unique_ptr<TqUncompiledDataWithPreparseData, default_delete<TqUncompiledDataWithPreparseData>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<
                TqUncompiledDataWithPreparseData,
                default_delete<TqUncompiledDataWithPreparseData>,
            >::release(__u))
            .base
            .base
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqUncompiledDataWithPreparseData>(*unique_ptr::<
            TqUncompiledDataWithPreparseData,
            default_delete<TqUncompiledDataWithPreparseData>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_uncompiled_data_with_preparse_data_and_job(
        __u: *mut unique_ptr<
            TqUncompiledDataWithPreparseDataAndJob,
            default_delete<TqUncompiledDataWithPreparseDataAndJob>,
        >,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<
                TqUncompiledDataWithPreparseDataAndJob,
                default_delete<TqUncompiledDataWithPreparseDataAndJob>,
            >::release(__u))
            .base
            .base
            .base
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqUncompiledDataWithPreparseDataAndJob>(*unique_ptr::<
            TqUncompiledDataWithPreparseDataAndJob,
            default_delete<TqUncompiledDataWithPreparseDataAndJob>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_uncompiled_data_without_preparse_data(
        __u: *mut unique_ptr<TqUncompiledDataWithoutPreparseData, default_delete<TqUncompiledDataWithoutPreparseData>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<
                TqUncompiledDataWithoutPreparseData,
                default_delete<TqUncompiledDataWithoutPreparseData>,
            >::release(__u))
            .base
            .base
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqUncompiledDataWithoutPreparseData>(*unique_ptr::<
            TqUncompiledDataWithoutPreparseData,
            default_delete<TqUncompiledDataWithoutPreparseData>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_uncompiled_data_without_preparse_data_with_job(
        __u: *mut unique_ptr<
            TqUncompiledDataWithoutPreparseDataWithJob,
            default_delete<TqUncompiledDataWithoutPreparseDataWithJob>,
        >,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<
                TqUncompiledDataWithoutPreparseDataWithJob,
                default_delete<TqUncompiledDataWithoutPreparseDataWithJob>,
            >::release(__u))
            .base
            .base
            .base
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqUncompiledDataWithoutPreparseDataWithJob>(*unique_ptr::<
            TqUncompiledDataWithoutPreparseDataWithJob,
            default_delete<TqUncompiledDataWithoutPreparseDataWithJob>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_uninitialized_heap_number(
        __u: *mut unique_ptr<TqUninitializedHeapNumber, default_delete<TqUninitializedHeapNumber>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<TqUninitializedHeapNumber, default_delete<TqUninitializedHeapNumber>>::release(
                    __u,
                ))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqUninitializedHeapNumber>(*unique_ptr::<
            TqUninitializedHeapNumber,
            default_delete<TqUninitializedHeapNumber>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_array(
        __u: *mut unique_ptr<TqWasmArray, default_delete<TqWasmArray>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWasmArray, default_delete<TqWasmArray>>::release(__u)).base.base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmArray>(
            *unique_ptr::<TqWasmArray, default_delete<TqWasmArray>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_capi_function_data(
        __u: *mut unique_ptr<TqWasmCapiFunctionData, default_delete<TqWasmCapiFunctionData>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWasmCapiFunctionData, default_delete<TqWasmCapiFunctionData>>::release(
                __u,
            ))
            .base
            .base
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmCapiFunctionData>(*unique_ptr::<
            TqWasmCapiFunctionData,
            default_delete<TqWasmCapiFunctionData>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_continuation_object(
        __u: *mut unique_ptr<TqWasmContinuationObject, default_delete<TqWasmContinuationObject>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<TqWasmContinuationObject, default_delete<TqWasmContinuationObject>>::release(
                    __u,
                ))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmContinuationObject>(*unique_ptr::<
            TqWasmContinuationObject,
            default_delete<TqWasmContinuationObject>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_custom_map(
        __u: *mut unique_ptr<TqWasmCustomMap, default_delete<TqWasmCustomMap>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWasmCustomMap, default_delete<TqWasmCustomMap>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmCustomMap>(*unique_ptr::<
            TqWasmCustomMap,
            default_delete<TqWasmCustomMap>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_custom_map_wrapper(
        __u: *mut unique_ptr<TqWasmCustomMapWrapper, default_delete<TqWasmCustomMapWrapper>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWasmCustomMapWrapper, default_delete<TqWasmCustomMapWrapper>>::release(
                __u,
            ))
            .base
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmCustomMapWrapper>(*unique_ptr::<
            TqWasmCustomMapWrapper,
            default_delete<TqWasmCustomMapWrapper>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_exception_tag(
        __u: *mut unique_ptr<TqWasmExceptionTag, default_delete<TqWasmExceptionTag>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWasmExceptionTag, default_delete<TqWasmExceptionTag>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmExceptionTag>(*unique_ptr::<
            TqWasmExceptionTag,
            default_delete<TqWasmExceptionTag>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_exported_function_data(
        __u: *mut unique_ptr<TqWasmExportedFunctionData, default_delete<TqWasmExportedFunctionData>>,
    ) -> Self {
        let this = Self { __ptr: &raw mut (*unique_ptr::<TqWasmExportedFunctionData, default_delete<TqWasmExportedFunctionData>>::release(__u)).base.base.base.base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqWasmExportedFunctionData>(*unique_ptr::<
            TqWasmExportedFunctionData,
            default_delete<TqWasmExportedFunctionData>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_fast_api_call_data(
        __u: *mut unique_ptr<TqWasmFastApiCallData, default_delete<TqWasmFastApiCallData>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWasmFastApiCallData, default_delete<TqWasmFastApiCallData>>::release(__u))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmFastApiCallData>(*unique_ptr::<
            TqWasmFastApiCallData,
            default_delete<TqWasmFastApiCallData>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_func_ref(
        __u: *mut unique_ptr<TqWasmFuncRef, default_delete<TqWasmFuncRef>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWasmFuncRef, default_delete<TqWasmFuncRef>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmFuncRef>(
            *unique_ptr::<TqWasmFuncRef, default_delete<TqWasmFuncRef>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_function_data(
        __u: *mut unique_ptr<TqWasmFunctionData, default_delete<TqWasmFunctionData>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWasmFunctionData, default_delete<TqWasmFunctionData>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmFunctionData>(*unique_ptr::<
            TqWasmFunctionData,
            default_delete<TqWasmFunctionData>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_global_object(
        __u: *mut unique_ptr<TqWasmGlobalObject, default_delete<TqWasmGlobalObject>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWasmGlobalObject, default_delete<TqWasmGlobalObject>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmGlobalObject>(*unique_ptr::<
            TqWasmGlobalObject,
            default_delete<TqWasmGlobalObject>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_import_data(
        __u: *mut unique_ptr<TqWasmImportData, default_delete<TqWasmImportData>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWasmImportData, default_delete<TqWasmImportData>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmImportData>(*unique_ptr::<
            TqWasmImportData,
            default_delete<TqWasmImportData>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_instance_object(
        __u: *mut unique_ptr<TqWasmInstanceObject, default_delete<TqWasmInstanceObject>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWasmInstanceObject, default_delete<TqWasmInstanceObject>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmInstanceObject>(*unique_ptr::<
            TqWasmInstanceObject,
            default_delete<TqWasmInstanceObject>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_internal_function(
        __u: *mut unique_ptr<TqWasmInternalFunction, default_delete<TqWasmInternalFunction>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWasmInternalFunction, default_delete<TqWasmInternalFunction>>::release(
                __u,
            ))
            .base
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmInternalFunction>(*unique_ptr::<
            TqWasmInternalFunction,
            default_delete<TqWasmInternalFunction>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_memory_object(
        __u: *mut unique_ptr<TqWasmMemoryObject, default_delete<TqWasmMemoryObject>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWasmMemoryObject, default_delete<TqWasmMemoryObject>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmMemoryObject>(*unique_ptr::<
            TqWasmMemoryObject,
            default_delete<TqWasmMemoryObject>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_module_object(
        __u: *mut unique_ptr<TqWasmModuleObject, default_delete<TqWasmModuleObject>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWasmModuleObject, default_delete<TqWasmModuleObject>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmModuleObject>(*unique_ptr::<
            TqWasmModuleObject,
            default_delete<TqWasmModuleObject>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_object(
        __u: *mut unique_ptr<TqWasmObject, default_delete<TqWasmObject>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWasmObject, default_delete<TqWasmObject>>::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmObject>(
            *unique_ptr::<TqWasmObject, default_delete<TqWasmObject>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_resume_data(
        __u: *mut unique_ptr<TqWasmResumeData, default_delete<TqWasmResumeData>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWasmResumeData, default_delete<TqWasmResumeData>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmResumeData>(*unique_ptr::<
            TqWasmResumeData,
            default_delete<TqWasmResumeData>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_stack_object(
        __u: *mut unique_ptr<TqWasmStackObject, default_delete<TqWasmStackObject>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWasmStackObject, default_delete<TqWasmStackObject>>::release(__u))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmStackObject>(*unique_ptr::<
            TqWasmStackObject,
            default_delete<TqWasmStackObject>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_string_view_iter(
        __u: *mut unique_ptr<TqWasmStringViewIter, default_delete<TqWasmStringViewIter>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWasmStringViewIter, default_delete<TqWasmStringViewIter>>::release(__u))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmStringViewIter>(*unique_ptr::<
            TqWasmStringViewIter,
            default_delete<TqWasmStringViewIter>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_struct(
        __u: *mut unique_ptr<TqWasmStruct, default_delete<TqWasmStruct>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWasmStruct, default_delete<TqWasmStruct>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmStruct>(
            *unique_ptr::<TqWasmStruct, default_delete<TqWasmStruct>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_suspender_object(
        __u: *mut unique_ptr<TqWasmSuspenderObject, default_delete<TqWasmSuspenderObject>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWasmSuspenderObject, default_delete<TqWasmSuspenderObject>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmSuspenderObject>(*unique_ptr::<
            TqWasmSuspenderObject,
            default_delete<TqWasmSuspenderObject>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_suspending_object(
        __u: *mut unique_ptr<TqWasmSuspendingObject, default_delete<TqWasmSuspendingObject>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWasmSuspendingObject, default_delete<TqWasmSuspendingObject>>::release(
                __u,
            ))
            .base
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmSuspendingObject>(*unique_ptr::<
            TqWasmSuspendingObject,
            default_delete<TqWasmSuspendingObject>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_table_object(
        __u: *mut unique_ptr<TqWasmTableObject, default_delete<TqWasmTableObject>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWasmTableObject, default_delete<TqWasmTableObject>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmTableObject>(*unique_ptr::<
            TqWasmTableObject,
            default_delete<TqWasmTableObject>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_tag_object(
        __u: *mut unique_ptr<TqWasmTagObject, default_delete<TqWasmTagObject>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWasmTagObject, default_delete<TqWasmTagObject>>::release(__u))
                .base
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmTagObject>(*unique_ptr::<
            TqWasmTagObject,
            default_delete<TqWasmTagObject>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_wasm_type_info(
        __u: *mut unique_ptr<TqWasmTypeInfo, default_delete<TqWasmTypeInfo>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWasmTypeInfo, default_delete<TqWasmTypeInfo>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWasmTypeInfo>(*unique_ptr::<
            TqWasmTypeInfo,
            default_delete<TqWasmTypeInfo>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_weak_array_list(
        __u: *mut unique_ptr<TqWeakArrayList, default_delete<TqWeakArrayList>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWeakArrayList, default_delete<TqWeakArrayList>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWeakArrayList>(*unique_ptr::<
            TqWeakArrayList,
            default_delete<TqWeakArrayList>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_weak_cell(__u: *mut unique_ptr<TqWeakCell, default_delete<TqWeakCell>>) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWeakCell, default_delete<TqWeakCell>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWeakCell>(
            *unique_ptr::<TqWeakCell, default_delete<TqWeakCell>>::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_weak_fixed_array(
        __u: *mut unique_ptr<TqWeakFixedArray, default_delete<TqWeakFixedArray>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TqWeakFixedArray, default_delete<TqWeakFixedArray>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<TqObject>::new::<TqWeakFixedArray>(*unique_ptr::<
            TqWeakFixedArray,
            default_delete<TqWeakFixedArray>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tq_weak_homomorphic_fixed_array(
        __u: *mut unique_ptr<TqWeakHomomorphicFixedArray, default_delete<TqWeakHomomorphicFixedArray>>,
    ) -> Self {
        let this = Self { __ptr: &raw mut (*unique_ptr::<TqWeakHomomorphicFixedArray, default_delete<TqWeakHomomorphicFixedArray>>::release(__u)).base.base.base, _of: std::marker::PhantomData };
        _ = default_delete::<TqObject>::new::<TqWeakHomomorphicFixedArray>(*unique_ptr::<
            TqWeakHomomorphicFixedArray,
            default_delete<TqWeakHomomorphicFixedArray>,
        >::get_deleter(__u));
        this
    }
}

impl rt::Destroy for unique_ptr<ObjectPropertiesResult, default_delete<ObjectPropertiesResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ObjectPropertiesResult, default_delete<ObjectPropertiesResult>>) {
        unique_ptr::<ObjectPropertiesResult, default_delete<ObjectPropertiesResult>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<ObjectProperty, default_delete<ObjectProperty>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ObjectProperty, default_delete<ObjectProperty>>) {
        unique_ptr::<ObjectProperty, default_delete<ObjectProperty>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<StackFrameResult, default_delete<StackFrameResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StackFrameResult, default_delete<StackFrameResult>>) {
        unique_ptr::<StackFrameResult, default_delete<StackFrameResult>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<StructProperty, default_delete<StructProperty>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StructProperty, default_delete<StructProperty>>) {
        unique_ptr::<StructProperty, default_delete<StructProperty>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqAccessCheckInfo, default_delete<TqAccessCheckInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqAccessCheckInfo, default_delete<TqAccessCheckInfo>>) {
        unique_ptr::<TqAccessCheckInfo, default_delete<TqAccessCheckInfo>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqAccessorInfo, default_delete<TqAccessorInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqAccessorInfo, default_delete<TqAccessorInfo>>) {
        unique_ptr::<TqAccessorInfo, default_delete<TqAccessorInfo>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqAliasedArgumentsEntry, default_delete<TqAliasedArgumentsEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqAliasedArgumentsEntry, default_delete<TqAliasedArgumentsEntry>>) {
        unique_ptr::<TqAliasedArgumentsEntry, default_delete<TqAliasedArgumentsEntry>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqArrayBoilerplateDescription, default_delete<TqArrayBoilerplateDescription>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TqArrayBoilerplateDescription, default_delete<TqArrayBoilerplateDescription>>,
    ) {
        unique_ptr::<TqArrayBoilerplateDescription, default_delete<TqArrayBoilerplateDescription>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqArrayList, default_delete<TqArrayList>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqArrayList, default_delete<TqArrayList>>) {
        unique_ptr::<TqArrayList, default_delete<TqArrayList>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqAsyncGeneratorRequest, default_delete<TqAsyncGeneratorRequest>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqAsyncGeneratorRequest, default_delete<TqAsyncGeneratorRequest>>) {
        unique_ptr::<TqAsyncGeneratorRequest, default_delete<TqAsyncGeneratorRequest>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqAsyncResumeTask, default_delete<TqAsyncResumeTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqAsyncResumeTask, default_delete<TqAsyncResumeTask>>) {
        unique_ptr::<TqAsyncResumeTask, default_delete<TqAsyncResumeTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqAtomRegExpData, default_delete<TqAtomRegExpData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqAtomRegExpData, default_delete<TqAtomRegExpData>>) {
        unique_ptr::<TqAtomRegExpData, default_delete<TqAtomRegExpData>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqBreakPoint, default_delete<TqBreakPoint>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqBreakPoint, default_delete<TqBreakPoint>>) {
        unique_ptr::<TqBreakPoint, default_delete<TqBreakPoint>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqBreakPointInfo, default_delete<TqBreakPointInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqBreakPointInfo, default_delete<TqBreakPointInfo>>) {
        unique_ptr::<TqBreakPointInfo, default_delete<TqBreakPointInfo>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqByteArray, default_delete<TqByteArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqByteArray, default_delete<TqByteArray>>) {
        unique_ptr::<TqByteArray, default_delete<TqByteArray>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqBytecodeArray, default_delete<TqBytecodeArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqBytecodeArray, default_delete<TqBytecodeArray>>) {
        unique_ptr::<TqBytecodeArray, default_delete<TqBytecodeArray>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqBytecodeWrapper, default_delete<TqBytecodeWrapper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqBytecodeWrapper, default_delete<TqBytecodeWrapper>>) {
        unique_ptr::<TqBytecodeWrapper, default_delete<TqBytecodeWrapper>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqCallSiteInfo, default_delete<TqCallSiteInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqCallSiteInfo, default_delete<TqCallSiteInfo>>) {
        unique_ptr::<TqCallSiteInfo, default_delete<TqCallSiteInfo>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqCallableTask, default_delete<TqCallableTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqCallableTask, default_delete<TqCallableTask>>) {
        unique_ptr::<TqCallableTask, default_delete<TqCallableTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqCallbackTask, default_delete<TqCallbackTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqCallbackTask, default_delete<TqCallbackTask>>) {
        unique_ptr::<TqCallbackTask, default_delete<TqCallbackTask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqCell, default_delete<TqCell>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqCell, default_delete<TqCell>>) {
        unique_ptr::<TqCell, default_delete<TqCell>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqClassBoilerplate, default_delete<TqClassBoilerplate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqClassBoilerplate, default_delete<TqClassBoilerplate>>) {
        unique_ptr::<TqClassBoilerplate, default_delete<TqClassBoilerplate>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqClosureFeedbackCellArray, default_delete<TqClosureFeedbackCellArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqClosureFeedbackCellArray, default_delete<TqClosureFeedbackCellArray>>) {
        unique_ptr::<TqClosureFeedbackCellArray, default_delete<TqClosureFeedbackCellArray>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqConsString, default_delete<TqConsString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqConsString, default_delete<TqConsString>>) {
        unique_ptr::<TqConsString, default_delete<TqConsString>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqContext, default_delete<TqContext>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqContext, default_delete<TqContext>>) {
        unique_ptr::<TqContext, default_delete<TqContext>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqContextCell, default_delete<TqContextCell>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqContextCell, default_delete<TqContextCell>>) {
        unique_ptr::<TqContextCell, default_delete<TqContextCell>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqCoverageInfo, default_delete<TqCoverageInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqCoverageInfo, default_delete<TqCoverageInfo>>) {
        unique_ptr::<TqCoverageInfo, default_delete<TqCoverageInfo>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqCppGCManagedBase, default_delete<TqCppGCManagedBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqCppGCManagedBase, default_delete<TqCppGCManagedBase>>) {
        unique_ptr::<TqCppGCManagedBase, default_delete<TqCppGCManagedBase>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqCppHeapExternalObject, default_delete<TqCppHeapExternalObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqCppHeapExternalObject, default_delete<TqCppHeapExternalObject>>) {
        unique_ptr::<TqCppHeapExternalObject, default_delete<TqCppHeapExternalObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqDataHandler, default_delete<TqDataHandler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqDataHandler, default_delete<TqDataHandler>>) {
        unique_ptr::<TqDataHandler, default_delete<TqDataHandler>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqDebugInfo, default_delete<TqDebugInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqDebugInfo, default_delete<TqDebugInfo>>) {
        unique_ptr::<TqDebugInfo, default_delete<TqDebugInfo>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqDebugScriptScopeInfo, default_delete<TqDebugScriptScopeInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqDebugScriptScopeInfo, default_delete<TqDebugScriptScopeInfo>>) {
        unique_ptr::<TqDebugScriptScopeInfo, default_delete<TqDebugScriptScopeInfo>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqDescriptorArray, default_delete<TqDescriptorArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqDescriptorArray, default_delete<TqDescriptorArray>>) {
        unique_ptr::<TqDescriptorArray, default_delete<TqDescriptorArray>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqDictionaryTemplateInfo, default_delete<TqDictionaryTemplateInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqDictionaryTemplateInfo, default_delete<TqDictionaryTemplateInfo>>) {
        unique_ptr::<TqDictionaryTemplateInfo, default_delete<TqDictionaryTemplateInfo>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqEmbedderDataArray, default_delete<TqEmbedderDataArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqEmbedderDataArray, default_delete<TqEmbedderDataArray>>) {
        unique_ptr::<TqEmbedderDataArray, default_delete<TqEmbedderDataArray>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqEnumCache, default_delete<TqEnumCache>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqEnumCache, default_delete<TqEnumCache>>) {
        unique_ptr::<TqEnumCache, default_delete<TqEnumCache>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqErrorStackData, default_delete<TqErrorStackData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqErrorStackData, default_delete<TqErrorStackData>>) {
        unique_ptr::<TqErrorStackData, default_delete<TqErrorStackData>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqExposedTrustedObject, default_delete<TqExposedTrustedObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqExposedTrustedObject, default_delete<TqExposedTrustedObject>>) {
        unique_ptr::<TqExposedTrustedObject, default_delete<TqExposedTrustedObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqExternalOneByteString, default_delete<TqExternalOneByteString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqExternalOneByteString, default_delete<TqExternalOneByteString>>) {
        unique_ptr::<TqExternalOneByteString, default_delete<TqExternalOneByteString>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqExternalTwoByteString, default_delete<TqExternalTwoByteString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqExternalTwoByteString, default_delete<TqExternalTwoByteString>>) {
        unique_ptr::<TqExternalTwoByteString, default_delete<TqExternalTwoByteString>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqFeedbackCell, default_delete<TqFeedbackCell>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqFeedbackCell, default_delete<TqFeedbackCell>>) {
        unique_ptr::<TqFeedbackCell, default_delete<TqFeedbackCell>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqFeedbackMetadata, default_delete<TqFeedbackMetadata>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqFeedbackMetadata, default_delete<TqFeedbackMetadata>>) {
        unique_ptr::<TqFeedbackMetadata, default_delete<TqFeedbackMetadata>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqFeedbackVector, default_delete<TqFeedbackVector>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqFeedbackVector, default_delete<TqFeedbackVector>>) {
        unique_ptr::<TqFeedbackVector, default_delete<TqFeedbackVector>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqFixedArray, default_delete<TqFixedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqFixedArray, default_delete<TqFixedArray>>) {
        unique_ptr::<TqFixedArray, default_delete<TqFixedArray>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqFixedArrayBase, default_delete<TqFixedArrayBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqFixedArrayBase, default_delete<TqFixedArrayBase>>) {
        unique_ptr::<TqFixedArrayBase, default_delete<TqFixedArrayBase>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqFixedDoubleArray, default_delete<TqFixedDoubleArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqFixedDoubleArray, default_delete<TqFixedDoubleArray>>) {
        unique_ptr::<TqFixedDoubleArray, default_delete<TqFixedDoubleArray>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqForInEnumeratorHolder, default_delete<TqForInEnumeratorHolder>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqForInEnumeratorHolder, default_delete<TqForInEnumeratorHolder>>) {
        unique_ptr::<TqForInEnumeratorHolder, default_delete<TqForInEnumeratorHolder>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqForeign, default_delete<TqForeign>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqForeign, default_delete<TqForeign>>) {
        unique_ptr::<TqForeign, default_delete<TqForeign>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqFunctionTemplateInfo, default_delete<TqFunctionTemplateInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqFunctionTemplateInfo, default_delete<TqFunctionTemplateInfo>>) {
        unique_ptr::<TqFunctionTemplateInfo, default_delete<TqFunctionTemplateInfo>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqFunctionTemplateRareData, default_delete<TqFunctionTemplateRareData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqFunctionTemplateRareData, default_delete<TqFunctionTemplateRareData>>) {
        unique_ptr::<TqFunctionTemplateRareData, default_delete<TqFunctionTemplateRareData>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqHeapNumber, default_delete<TqHeapNumber>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqHeapNumber, default_delete<TqHeapNumber>>) {
        unique_ptr::<TqHeapNumber, default_delete<TqHeapNumber>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqHeapObject, default_delete<TqHeapObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqHeapObject, default_delete<TqHeapObject>>) {
        unique_ptr::<TqHeapObject, default_delete<TqHeapObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqInterceptorInfo, default_delete<TqInterceptorInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqInterceptorInfo, default_delete<TqInterceptorInfo>>) {
        unique_ptr::<TqInterceptorInfo, default_delete<TqInterceptorInfo>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqInterpreterData, default_delete<TqInterpreterData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqInterpreterData, default_delete<TqInterpreterData>>) {
        unique_ptr::<TqInterpreterData, default_delete<TqInterpreterData>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqIrRegExpData, default_delete<TqIrRegExpData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqIrRegExpData, default_delete<TqIrRegExpData>>) {
        unique_ptr::<TqIrRegExpData, default_delete<TqIrRegExpData>>::destroy::<(), (), ()>(this)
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
        >(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSArgumentsObject, default_delete<TqJSArgumentsObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSArgumentsObject, default_delete<TqJSArgumentsObject>>) {
        unique_ptr::<TqJSArgumentsObject, default_delete<TqJSArgumentsObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSArray, default_delete<TqJSArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSArray, default_delete<TqJSArray>>) {
        unique_ptr::<TqJSArray, default_delete<TqJSArray>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSArrayBuffer, default_delete<TqJSArrayBuffer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSArrayBuffer, default_delete<TqJSArrayBuffer>>) {
        unique_ptr::<TqJSArrayBuffer, default_delete<TqJSArrayBuffer>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSArrayBufferView, default_delete<TqJSArrayBufferView>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSArrayBufferView, default_delete<TqJSArrayBufferView>>) {
        unique_ptr::<TqJSArrayBufferView, default_delete<TqJSArrayBufferView>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSArrayIterator, default_delete<TqJSArrayIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSArrayIterator, default_delete<TqJSArrayIterator>>) {
        unique_ptr::<TqJSArrayIterator, default_delete<TqJSArrayIterator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSAsyncDisposableStack, default_delete<TqJSAsyncDisposableStack>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSAsyncDisposableStack, default_delete<TqJSAsyncDisposableStack>>) {
        unique_ptr::<TqJSAsyncDisposableStack, default_delete<TqJSAsyncDisposableStack>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSAsyncFromSyncIterator, default_delete<TqJSAsyncFromSyncIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSAsyncFromSyncIterator, default_delete<TqJSAsyncFromSyncIterator>>) {
        unique_ptr::<TqJSAsyncFromSyncIterator, default_delete<TqJSAsyncFromSyncIterator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSAsyncFunctionObject, default_delete<TqJSAsyncFunctionObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSAsyncFunctionObject, default_delete<TqJSAsyncFunctionObject>>) {
        unique_ptr::<TqJSAsyncFunctionObject, default_delete<TqJSAsyncFunctionObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSAsyncGeneratorObject, default_delete<TqJSAsyncGeneratorObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSAsyncGeneratorObject, default_delete<TqJSAsyncGeneratorObject>>) {
        unique_ptr::<TqJSAsyncGeneratorObject, default_delete<TqJSAsyncGeneratorObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSBoundFunction, default_delete<TqJSBoundFunction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSBoundFunction, default_delete<TqJSBoundFunction>>) {
        unique_ptr::<TqJSBoundFunction, default_delete<TqJSBoundFunction>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSCollator, default_delete<TqJSCollator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSCollator, default_delete<TqJSCollator>>) {
        unique_ptr::<TqJSCollator, default_delete<TqJSCollator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSCollection, default_delete<TqJSCollection>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSCollection, default_delete<TqJSCollection>>) {
        unique_ptr::<TqJSCollection, default_delete<TqJSCollection>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSCollectionIterator, default_delete<TqJSCollectionIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSCollectionIterator, default_delete<TqJSCollectionIterator>>) {
        unique_ptr::<TqJSCollectionIterator, default_delete<TqJSCollectionIterator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSCustomElementsObject, default_delete<TqJSCustomElementsObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSCustomElementsObject, default_delete<TqJSCustomElementsObject>>) {
        unique_ptr::<TqJSCustomElementsObject, default_delete<TqJSCustomElementsObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSDataView, default_delete<TqJSDataView>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSDataView, default_delete<TqJSDataView>>) {
        unique_ptr::<TqJSDataView, default_delete<TqJSDataView>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSDataViewOrRabGsabDataView, default_delete<TqJSDataViewOrRabGsabDataView>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TqJSDataViewOrRabGsabDataView, default_delete<TqJSDataViewOrRabGsabDataView>>,
    ) {
        unique_ptr::<TqJSDataViewOrRabGsabDataView, default_delete<TqJSDataViewOrRabGsabDataView>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSDate, default_delete<TqJSDate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSDate, default_delete<TqJSDate>>) {
        unique_ptr::<TqJSDate, default_delete<TqJSDate>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSDateTimeFormat, default_delete<TqJSDateTimeFormat>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSDateTimeFormat, default_delete<TqJSDateTimeFormat>>) {
        unique_ptr::<TqJSDateTimeFormat, default_delete<TqJSDateTimeFormat>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSDeferredModuleNamespace, default_delete<TqJSDeferredModuleNamespace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSDeferredModuleNamespace, default_delete<TqJSDeferredModuleNamespace>>) {
        unique_ptr::<TqJSDeferredModuleNamespace, default_delete<TqJSDeferredModuleNamespace>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSDetachedTypedArray, default_delete<TqJSDetachedTypedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSDetachedTypedArray, default_delete<TqJSDetachedTypedArray>>) {
        unique_ptr::<TqJSDetachedTypedArray, default_delete<TqJSDetachedTypedArray>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSDisplayNames, default_delete<TqJSDisplayNames>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSDisplayNames, default_delete<TqJSDisplayNames>>) {
        unique_ptr::<TqJSDisplayNames, default_delete<TqJSDisplayNames>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSDisposableStackBase, default_delete<TqJSDisposableStackBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSDisposableStackBase, default_delete<TqJSDisposableStackBase>>) {
        unique_ptr::<TqJSDisposableStackBase, default_delete<TqJSDisposableStackBase>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSDurationFormat, default_delete<TqJSDurationFormat>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSDurationFormat, default_delete<TqJSDurationFormat>>) {
        unique_ptr::<TqJSDurationFormat, default_delete<TqJSDurationFormat>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSExternalObject, default_delete<TqJSExternalObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSExternalObject, default_delete<TqJSExternalObject>>) {
        unique_ptr::<TqJSExternalObject, default_delete<TqJSExternalObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSFinalizationRegistry, default_delete<TqJSFinalizationRegistry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSFinalizationRegistry, default_delete<TqJSFinalizationRegistry>>) {
        unique_ptr::<TqJSFinalizationRegistry, default_delete<TqJSFinalizationRegistry>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSFunction, default_delete<TqJSFunction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSFunction, default_delete<TqJSFunction>>) {
        unique_ptr::<TqJSFunction, default_delete<TqJSFunction>>::destroy::<(), (), ()>(this)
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
        >::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSFunctionWithPrototype, default_delete<TqJSFunctionWithPrototype>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSFunctionWithPrototype, default_delete<TqJSFunctionWithPrototype>>) {
        unique_ptr::<TqJSFunctionWithPrototype, default_delete<TqJSFunctionWithPrototype>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSFunctionWithoutPrototype, default_delete<TqJSFunctionWithoutPrototype>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TqJSFunctionWithoutPrototype, default_delete<TqJSFunctionWithoutPrototype>>,
    ) {
        unique_ptr::<TqJSFunctionWithoutPrototype, default_delete<TqJSFunctionWithoutPrototype>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSGeneratorObject, default_delete<TqJSGeneratorObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSGeneratorObject, default_delete<TqJSGeneratorObject>>) {
        unique_ptr::<TqJSGeneratorObject, default_delete<TqJSGeneratorObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSGlobalObject, default_delete<TqJSGlobalObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSGlobalObject, default_delete<TqJSGlobalObject>>) {
        unique_ptr::<TqJSGlobalObject, default_delete<TqJSGlobalObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSGlobalProxy, default_delete<TqJSGlobalProxy>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSGlobalProxy, default_delete<TqJSGlobalProxy>>) {
        unique_ptr::<TqJSGlobalProxy, default_delete<TqJSGlobalProxy>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSIteratorConcatHelper, default_delete<TqJSIteratorConcatHelper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSIteratorConcatHelper, default_delete<TqJSIteratorConcatHelper>>) {
        unique_ptr::<TqJSIteratorConcatHelper, default_delete<TqJSIteratorConcatHelper>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSIteratorDropHelper, default_delete<TqJSIteratorDropHelper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSIteratorDropHelper, default_delete<TqJSIteratorDropHelper>>) {
        unique_ptr::<TqJSIteratorDropHelper, default_delete<TqJSIteratorDropHelper>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSIteratorFilterHelper, default_delete<TqJSIteratorFilterHelper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSIteratorFilterHelper, default_delete<TqJSIteratorFilterHelper>>) {
        unique_ptr::<TqJSIteratorFilterHelper, default_delete<TqJSIteratorFilterHelper>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSIteratorFlatMapHelper, default_delete<TqJSIteratorFlatMapHelper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSIteratorFlatMapHelper, default_delete<TqJSIteratorFlatMapHelper>>) {
        unique_ptr::<TqJSIteratorFlatMapHelper, default_delete<TqJSIteratorFlatMapHelper>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSIteratorHelper, default_delete<TqJSIteratorHelper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSIteratorHelper, default_delete<TqJSIteratorHelper>>) {
        unique_ptr::<TqJSIteratorHelper, default_delete<TqJSIteratorHelper>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSIteratorHelperSimple, default_delete<TqJSIteratorHelperSimple>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSIteratorHelperSimple, default_delete<TqJSIteratorHelperSimple>>) {
        unique_ptr::<TqJSIteratorHelperSimple, default_delete<TqJSIteratorHelperSimple>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSIteratorMapHelper, default_delete<TqJSIteratorMapHelper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSIteratorMapHelper, default_delete<TqJSIteratorMapHelper>>) {
        unique_ptr::<TqJSIteratorMapHelper, default_delete<TqJSIteratorMapHelper>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSIteratorTakeHelper, default_delete<TqJSIteratorTakeHelper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSIteratorTakeHelper, default_delete<TqJSIteratorTakeHelper>>) {
        unique_ptr::<TqJSIteratorTakeHelper, default_delete<TqJSIteratorTakeHelper>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSIteratorZipHelper, default_delete<TqJSIteratorZipHelper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSIteratorZipHelper, default_delete<TqJSIteratorZipHelper>>) {
        unique_ptr::<TqJSIteratorZipHelper, default_delete<TqJSIteratorZipHelper>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSIteratorZipKeyedHelper, default_delete<TqJSIteratorZipKeyedHelper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSIteratorZipKeyedHelper, default_delete<TqJSIteratorZipKeyedHelper>>) {
        unique_ptr::<TqJSIteratorZipKeyedHelper, default_delete<TqJSIteratorZipKeyedHelper>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSListFormat, default_delete<TqJSListFormat>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSListFormat, default_delete<TqJSListFormat>>) {
        unique_ptr::<TqJSListFormat, default_delete<TqJSListFormat>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSLocale, default_delete<TqJSLocale>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSLocale, default_delete<TqJSLocale>>) {
        unique_ptr::<TqJSLocale, default_delete<TqJSLocale>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSMap, default_delete<TqJSMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSMap, default_delete<TqJSMap>>) {
        unique_ptr::<TqJSMap, default_delete<TqJSMap>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSMapIterator, default_delete<TqJSMapIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSMapIterator, default_delete<TqJSMapIterator>>) {
        unique_ptr::<TqJSMapIterator, default_delete<TqJSMapIterator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSMessageObject, default_delete<TqJSMessageObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSMessageObject, default_delete<TqJSMessageObject>>) {
        unique_ptr::<TqJSMessageObject, default_delete<TqJSMessageObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSModuleNamespace, default_delete<TqJSModuleNamespace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSModuleNamespace, default_delete<TqJSModuleNamespace>>) {
        unique_ptr::<TqJSModuleNamespace, default_delete<TqJSModuleNamespace>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSNumberFormat, default_delete<TqJSNumberFormat>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSNumberFormat, default_delete<TqJSNumberFormat>>) {
        unique_ptr::<TqJSNumberFormat, default_delete<TqJSNumberFormat>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSObject, default_delete<TqJSObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSObject, default_delete<TqJSObject>>) {
        unique_ptr::<TqJSObject, default_delete<TqJSObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSObjectWithEmbedderSlots, default_delete<TqJSObjectWithEmbedderSlots>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSObjectWithEmbedderSlots, default_delete<TqJSObjectWithEmbedderSlots>>) {
        unique_ptr::<TqJSObjectWithEmbedderSlots, default_delete<TqJSObjectWithEmbedderSlots>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSPluralRules, default_delete<TqJSPluralRules>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSPluralRules, default_delete<TqJSPluralRules>>) {
        unique_ptr::<TqJSPluralRules, default_delete<TqJSPluralRules>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSPrimitiveWrapper, default_delete<TqJSPrimitiveWrapper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSPrimitiveWrapper, default_delete<TqJSPrimitiveWrapper>>) {
        unique_ptr::<TqJSPrimitiveWrapper, default_delete<TqJSPrimitiveWrapper>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSPromise, default_delete<TqJSPromise>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSPromise, default_delete<TqJSPromise>>) {
        unique_ptr::<TqJSPromise, default_delete<TqJSPromise>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSProxy, default_delete<TqJSProxy>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSProxy, default_delete<TqJSProxy>>) {
        unique_ptr::<TqJSProxy, default_delete<TqJSProxy>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSRabGsabDataView, default_delete<TqJSRabGsabDataView>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSRabGsabDataView, default_delete<TqJSRabGsabDataView>>) {
        unique_ptr::<TqJSRabGsabDataView, default_delete<TqJSRabGsabDataView>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSRawJson, default_delete<TqJSRawJson>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSRawJson, default_delete<TqJSRawJson>>) {
        unique_ptr::<TqJSRawJson, default_delete<TqJSRawJson>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSReceiver, default_delete<TqJSReceiver>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSReceiver, default_delete<TqJSReceiver>>) {
        unique_ptr::<TqJSReceiver, default_delete<TqJSReceiver>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSRegExp, default_delete<TqJSRegExp>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSRegExp, default_delete<TqJSRegExp>>) {
        unique_ptr::<TqJSRegExp, default_delete<TqJSRegExp>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSRegExpStringIterator, default_delete<TqJSRegExpStringIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSRegExpStringIterator, default_delete<TqJSRegExpStringIterator>>) {
        unique_ptr::<TqJSRegExpStringIterator, default_delete<TqJSRegExpStringIterator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSRelativeTimeFormat, default_delete<TqJSRelativeTimeFormat>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSRelativeTimeFormat, default_delete<TqJSRelativeTimeFormat>>) {
        unique_ptr::<TqJSRelativeTimeFormat, default_delete<TqJSRelativeTimeFormat>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSSegmentIterator, default_delete<TqJSSegmentIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSSegmentIterator, default_delete<TqJSSegmentIterator>>) {
        unique_ptr::<TqJSSegmentIterator, default_delete<TqJSSegmentIterator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSSegmenter, default_delete<TqJSSegmenter>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSSegmenter, default_delete<TqJSSegmenter>>) {
        unique_ptr::<TqJSSegmenter, default_delete<TqJSSegmenter>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSSegments, default_delete<TqJSSegments>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSSegments, default_delete<TqJSSegments>>) {
        unique_ptr::<TqJSSegments, default_delete<TqJSSegments>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSSet, default_delete<TqJSSet>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSSet, default_delete<TqJSSet>>) {
        unique_ptr::<TqJSSet, default_delete<TqJSSet>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSSetIterator, default_delete<TqJSSetIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSSetIterator, default_delete<TqJSSetIterator>>) {
        unique_ptr::<TqJSSetIterator, default_delete<TqJSSetIterator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSShadowRealm, default_delete<TqJSShadowRealm>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSShadowRealm, default_delete<TqJSShadowRealm>>) {
        unique_ptr::<TqJSShadowRealm, default_delete<TqJSShadowRealm>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSSpecialObject, default_delete<TqJSSpecialObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSSpecialObject, default_delete<TqJSSpecialObject>>) {
        unique_ptr::<TqJSSpecialObject, default_delete<TqJSSpecialObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSStringIterator, default_delete<TqJSStringIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSStringIterator, default_delete<TqJSStringIterator>>) {
        unique_ptr::<TqJSStringIterator, default_delete<TqJSStringIterator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSSyncDisposableStack, default_delete<TqJSSyncDisposableStack>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSSyncDisposableStack, default_delete<TqJSSyncDisposableStack>>) {
        unique_ptr::<TqJSSyncDisposableStack, default_delete<TqJSSyncDisposableStack>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSTemporalDuration, default_delete<TqJSTemporalDuration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSTemporalDuration, default_delete<TqJSTemporalDuration>>) {
        unique_ptr::<TqJSTemporalDuration, default_delete<TqJSTemporalDuration>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSTemporalInstant, default_delete<TqJSTemporalInstant>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSTemporalInstant, default_delete<TqJSTemporalInstant>>) {
        unique_ptr::<TqJSTemporalInstant, default_delete<TqJSTemporalInstant>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSTemporalPlainDate, default_delete<TqJSTemporalPlainDate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSTemporalPlainDate, default_delete<TqJSTemporalPlainDate>>) {
        unique_ptr::<TqJSTemporalPlainDate, default_delete<TqJSTemporalPlainDate>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSTemporalPlainDateTime, default_delete<TqJSTemporalPlainDateTime>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSTemporalPlainDateTime, default_delete<TqJSTemporalPlainDateTime>>) {
        unique_ptr::<TqJSTemporalPlainDateTime, default_delete<TqJSTemporalPlainDateTime>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSTemporalPlainMonthDay, default_delete<TqJSTemporalPlainMonthDay>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSTemporalPlainMonthDay, default_delete<TqJSTemporalPlainMonthDay>>) {
        unique_ptr::<TqJSTemporalPlainMonthDay, default_delete<TqJSTemporalPlainMonthDay>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSTemporalPlainTime, default_delete<TqJSTemporalPlainTime>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSTemporalPlainTime, default_delete<TqJSTemporalPlainTime>>) {
        unique_ptr::<TqJSTemporalPlainTime, default_delete<TqJSTemporalPlainTime>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSTemporalPlainYearMonth, default_delete<TqJSTemporalPlainYearMonth>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSTemporalPlainYearMonth, default_delete<TqJSTemporalPlainYearMonth>>) {
        unique_ptr::<TqJSTemporalPlainYearMonth, default_delete<TqJSTemporalPlainYearMonth>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqJSTemporalZonedDateTime, default_delete<TqJSTemporalZonedDateTime>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSTemporalZonedDateTime, default_delete<TqJSTemporalZonedDateTime>>) {
        unique_ptr::<TqJSTemporalZonedDateTime, default_delete<TqJSTemporalZonedDateTime>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSTypedArray, default_delete<TqJSTypedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSTypedArray, default_delete<TqJSTypedArray>>) {
        unique_ptr::<TqJSTypedArray, default_delete<TqJSTypedArray>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSV8BreakIterator, default_delete<TqJSV8BreakIterator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSV8BreakIterator, default_delete<TqJSV8BreakIterator>>) {
        unique_ptr::<TqJSV8BreakIterator, default_delete<TqJSV8BreakIterator>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSValidIteratorWrapper, default_delete<TqJSValidIteratorWrapper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSValidIteratorWrapper, default_delete<TqJSValidIteratorWrapper>>) {
        unique_ptr::<TqJSValidIteratorWrapper, default_delete<TqJSValidIteratorWrapper>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSWeakCollection, default_delete<TqJSWeakCollection>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSWeakCollection, default_delete<TqJSWeakCollection>>) {
        unique_ptr::<TqJSWeakCollection, default_delete<TqJSWeakCollection>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSWeakMap, default_delete<TqJSWeakMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSWeakMap, default_delete<TqJSWeakMap>>) {
        unique_ptr::<TqJSWeakMap, default_delete<TqJSWeakMap>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSWeakRef, default_delete<TqJSWeakRef>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSWeakRef, default_delete<TqJSWeakRef>>) {
        unique_ptr::<TqJSWeakRef, default_delete<TqJSWeakRef>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSWeakSet, default_delete<TqJSWeakSet>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSWeakSet, default_delete<TqJSWeakSet>>) {
        unique_ptr::<TqJSWeakSet, default_delete<TqJSWeakSet>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqJSWrappedFunction, default_delete<TqJSWrappedFunction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqJSWrappedFunction, default_delete<TqJSWrappedFunction>>) {
        unique_ptr::<TqJSWrappedFunction, default_delete<TqJSWrappedFunction>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqMap, default_delete<TqMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqMap, default_delete<TqMap>>) {
        unique_ptr::<TqMap, default_delete<TqMap>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqMegaDomHandler, default_delete<TqMegaDomHandler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqMegaDomHandler, default_delete<TqMegaDomHandler>>) {
        unique_ptr::<TqMegaDomHandler, default_delete<TqMegaDomHandler>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqMicrotask, default_delete<TqMicrotask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqMicrotask, default_delete<TqMicrotask>>) {
        unique_ptr::<TqMicrotask, default_delete<TqMicrotask>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqModule, default_delete<TqModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqModule, default_delete<TqModule>>) {
        unique_ptr::<TqModule, default_delete<TqModule>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqModuleRequest, default_delete<TqModuleRequest>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqModuleRequest, default_delete<TqModuleRequest>>) {
        unique_ptr::<TqModuleRequest, default_delete<TqModuleRequest>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqName, default_delete<TqName>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqName, default_delete<TqName>>) {
        unique_ptr::<TqName, default_delete<TqName>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqObject, default_delete<TqObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqObject, default_delete<TqObject>>) {
        unique_ptr::<TqObject, default_delete<TqObject>>::destroy::<(), (), ()>(this)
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
        >(this)
    }
}

impl rt::Destroy for unique_ptr<TqObjectTemplateInfo, default_delete<TqObjectTemplateInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqObjectTemplateInfo, default_delete<TqObjectTemplateInfo>>) {
        unique_ptr::<TqObjectTemplateInfo, default_delete<TqObjectTemplateInfo>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqOddball, default_delete<TqOddball>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqOddball, default_delete<TqOddball>>) {
        unique_ptr::<TqOddball, default_delete<TqOddball>>::destroy::<(), (), ()>(this)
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
        >(this)
    }
}

impl rt::Destroy for unique_ptr<TqPreparseData, default_delete<TqPreparseData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqPreparseData, default_delete<TqPreparseData>>) {
        unique_ptr::<TqPreparseData, default_delete<TqPreparseData>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqPrimitiveHeapObject, default_delete<TqPrimitiveHeapObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqPrimitiveHeapObject, default_delete<TqPrimitiveHeapObject>>) {
        unique_ptr::<TqPrimitiveHeapObject, default_delete<TqPrimitiveHeapObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqPromiseCapability, default_delete<TqPromiseCapability>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqPromiseCapability, default_delete<TqPromiseCapability>>) {
        unique_ptr::<TqPromiseCapability, default_delete<TqPromiseCapability>>::destroy::<(), (), ()>(this)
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
        >(this)
    }
}

impl rt::Destroy for unique_ptr<TqPromiseReaction, default_delete<TqPromiseReaction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqPromiseReaction, default_delete<TqPromiseReaction>>) {
        unique_ptr::<TqPromiseReaction, default_delete<TqPromiseReaction>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqPromiseReactionJobTask, default_delete<TqPromiseReactionJobTask>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqPromiseReactionJobTask, default_delete<TqPromiseReactionJobTask>>) {
        unique_ptr::<TqPromiseReactionJobTask, default_delete<TqPromiseReactionJobTask>>::destroy::<(), (), ()>(this)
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
        >(this)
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
        >(this)
    }
}

impl rt::Destroy for unique_ptr<TqPropertyArray, default_delete<TqPropertyArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqPropertyArray, default_delete<TqPropertyArray>>) {
        unique_ptr::<TqPropertyArray, default_delete<TqPropertyArray>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqPropertyCell, default_delete<TqPropertyCell>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqPropertyCell, default_delete<TqPropertyCell>>) {
        unique_ptr::<TqPropertyCell, default_delete<TqPropertyCell>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqPropertyDescriptorObject, default_delete<TqPropertyDescriptorObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqPropertyDescriptorObject, default_delete<TqPropertyDescriptorObject>>) {
        unique_ptr::<TqPropertyDescriptorObject, default_delete<TqPropertyDescriptorObject>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqProtectedFixedArray, default_delete<TqProtectedFixedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqProtectedFixedArray, default_delete<TqProtectedFixedArray>>) {
        unique_ptr::<TqProtectedFixedArray, default_delete<TqProtectedFixedArray>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqProtectedWeakFixedArray, default_delete<TqProtectedWeakFixedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqProtectedWeakFixedArray, default_delete<TqProtectedWeakFixedArray>>) {
        unique_ptr::<TqProtectedWeakFixedArray, default_delete<TqProtectedWeakFixedArray>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqPrototypeInfo, default_delete<TqPrototypeInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqPrototypeInfo, default_delete<TqPrototypeInfo>>) {
        unique_ptr::<TqPrototypeInfo, default_delete<TqPrototypeInfo>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqPrototypeSharedClosureInfo, default_delete<TqPrototypeSharedClosureInfo>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TqPrototypeSharedClosureInfo, default_delete<TqPrototypeSharedClosureInfo>>,
    ) {
        unique_ptr::<TqPrototypeSharedClosureInfo, default_delete<TqPrototypeSharedClosureInfo>>::destroy::<(), (), ()>(
            this,
        )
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
        >(this)
    }
}

impl rt::Destroy for unique_ptr<TqRegExpData, default_delete<TqRegExpData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqRegExpData, default_delete<TqRegExpData>>) {
        unique_ptr::<TqRegExpData, default_delete<TqRegExpData>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqRegExpDataWrapper, default_delete<TqRegExpDataWrapper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqRegExpDataWrapper, default_delete<TqRegExpDataWrapper>>) {
        unique_ptr::<TqRegExpDataWrapper, default_delete<TqRegExpDataWrapper>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqRegExpMatchInfo, default_delete<TqRegExpMatchInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqRegExpMatchInfo, default_delete<TqRegExpMatchInfo>>) {
        unique_ptr::<TqRegExpMatchInfo, default_delete<TqRegExpMatchInfo>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqScopeInfo, default_delete<TqScopeInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqScopeInfo, default_delete<TqScopeInfo>>) {
        unique_ptr::<TqScopeInfo, default_delete<TqScopeInfo>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqScript, default_delete<TqScript>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqScript, default_delete<TqScript>>) {
        unique_ptr::<TqScript, default_delete<TqScript>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqScriptContextTable, default_delete<TqScriptContextTable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqScriptContextTable, default_delete<TqScriptContextTable>>) {
        unique_ptr::<TqScriptContextTable, default_delete<TqScriptContextTable>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqScriptOrModule, default_delete<TqScriptOrModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqScriptOrModule, default_delete<TqScriptOrModule>>) {
        unique_ptr::<TqScriptOrModule, default_delete<TqScriptOrModule>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqSeqOneByteString, default_delete<TqSeqOneByteString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSeqOneByteString, default_delete<TqSeqOneByteString>>) {
        unique_ptr::<TqSeqOneByteString, default_delete<TqSeqOneByteString>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqSeqTwoByteString, default_delete<TqSeqTwoByteString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSeqTwoByteString, default_delete<TqSeqTwoByteString>>) {
        unique_ptr::<TqSeqTwoByteString, default_delete<TqSeqTwoByteString>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqSharedFunctionInfo, default_delete<TqSharedFunctionInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSharedFunctionInfo, default_delete<TqSharedFunctionInfo>>) {
        unique_ptr::<TqSharedFunctionInfo, default_delete<TqSharedFunctionInfo>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqSharedFunctionInfoWrapper, default_delete<TqSharedFunctionInfoWrapper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSharedFunctionInfoWrapper, default_delete<TqSharedFunctionInfoWrapper>>) {
        unique_ptr::<TqSharedFunctionInfoWrapper, default_delete<TqSharedFunctionInfoWrapper>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqSlicedString, default_delete<TqSlicedString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSlicedString, default_delete<TqSlicedString>>) {
        unique_ptr::<TqSlicedString, default_delete<TqSlicedString>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqSloppyArgumentsElements, default_delete<TqSloppyArgumentsElements>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSloppyArgumentsElements, default_delete<TqSloppyArgumentsElements>>) {
        unique_ptr::<TqSloppyArgumentsElements, default_delete<TqSloppyArgumentsElements>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqSmallOrderedHashMap, default_delete<TqSmallOrderedHashMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSmallOrderedHashMap, default_delete<TqSmallOrderedHashMap>>) {
        unique_ptr::<TqSmallOrderedHashMap, default_delete<TqSmallOrderedHashMap>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqSmallOrderedHashSet, default_delete<TqSmallOrderedHashSet>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSmallOrderedHashSet, default_delete<TqSmallOrderedHashSet>>) {
        unique_ptr::<TqSmallOrderedHashSet, default_delete<TqSmallOrderedHashSet>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqSmallOrderedHashTable, default_delete<TqSmallOrderedHashTable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSmallOrderedHashTable, default_delete<TqSmallOrderedHashTable>>) {
        unique_ptr::<TqSmallOrderedHashTable, default_delete<TqSmallOrderedHashTable>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqSmallOrderedNameDictionary, default_delete<TqSmallOrderedNameDictionary>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TqSmallOrderedNameDictionary, default_delete<TqSmallOrderedNameDictionary>>,
    ) {
        unique_ptr::<TqSmallOrderedNameDictionary, default_delete<TqSmallOrderedNameDictionary>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqSortState, default_delete<TqSortState>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSortState, default_delete<TqSortState>>) {
        unique_ptr::<TqSortState, default_delete<TqSortState>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqSourceTextModule, default_delete<TqSourceTextModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSourceTextModule, default_delete<TqSourceTextModule>>) {
        unique_ptr::<TqSourceTextModule, default_delete<TqSourceTextModule>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqSourceTextModuleInfoEntry, default_delete<TqSourceTextModuleInfoEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSourceTextModuleInfoEntry, default_delete<TqSourceTextModuleInfoEntry>>) {
        unique_ptr::<TqSourceTextModuleInfoEntry, default_delete<TqSourceTextModuleInfoEntry>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqStackFrameInfo, default_delete<TqStackFrameInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqStackFrameInfo, default_delete<TqStackFrameInfo>>) {
        unique_ptr::<TqStackFrameInfo, default_delete<TqStackFrameInfo>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqStackTraceInfo, default_delete<TqStackTraceInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqStackTraceInfo, default_delete<TqStackTraceInfo>>) {
        unique_ptr::<TqStackTraceInfo, default_delete<TqStackTraceInfo>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqString, default_delete<TqString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqString, default_delete<TqString>>) {
        unique_ptr::<TqString, default_delete<TqString>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqStruct, default_delete<TqStruct>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqStruct, default_delete<TqStruct>>) {
        unique_ptr::<TqStruct, default_delete<TqStruct>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqSwissNameDictionary, default_delete<TqSwissNameDictionary>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSwissNameDictionary, default_delete<TqSwissNameDictionary>>) {
        unique_ptr::<TqSwissNameDictionary, default_delete<TqSwissNameDictionary>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqSymbol, default_delete<TqSymbol>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSymbol, default_delete<TqSymbol>>) {
        unique_ptr::<TqSymbol, default_delete<TqSymbol>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqSyntheticModule, default_delete<TqSyntheticModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqSyntheticModule, default_delete<TqSyntheticModule>>) {
        unique_ptr::<TqSyntheticModule, default_delete<TqSyntheticModule>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqTemplateInfo, default_delete<TqTemplateInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTemplateInfo, default_delete<TqTemplateInfo>>) {
        unique_ptr::<TqTemplateInfo, default_delete<TqTemplateInfo>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqTemplateInfoWithProperties, default_delete<TqTemplateInfoWithProperties>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TqTemplateInfoWithProperties, default_delete<TqTemplateInfoWithProperties>>,
    ) {
        unique_ptr::<TqTemplateInfoWithProperties, default_delete<TqTemplateInfoWithProperties>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqTemplateObjectDescription, default_delete<TqTemplateObjectDescription>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTemplateObjectDescription, default_delete<TqTemplateObjectDescription>>) {
        unique_ptr::<TqTemplateObjectDescription, default_delete<TqTemplateObjectDescription>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqThinString, default_delete<TqThinString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqThinString, default_delete<TqThinString>>) {
        unique_ptr::<TqThinString, default_delete<TqThinString>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqTrustedByteArray, default_delete<TqTrustedByteArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTrustedByteArray, default_delete<TqTrustedByteArray>>) {
        unique_ptr::<TqTrustedByteArray, default_delete<TqTrustedByteArray>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqTrustedFixedArray, default_delete<TqTrustedFixedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTrustedFixedArray, default_delete<TqTrustedFixedArray>>) {
        unique_ptr::<TqTrustedFixedArray, default_delete<TqTrustedFixedArray>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqTrustedFixedArrayBase, default_delete<TqTrustedFixedArrayBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTrustedFixedArrayBase, default_delete<TqTrustedFixedArrayBase>>) {
        unique_ptr::<TqTrustedFixedArrayBase, default_delete<TqTrustedFixedArrayBase>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqTrustedForeign, default_delete<TqTrustedForeign>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTrustedForeign, default_delete<TqTrustedForeign>>) {
        unique_ptr::<TqTrustedForeign, default_delete<TqTrustedForeign>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqTrustedObject, default_delete<TqTrustedObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTrustedObject, default_delete<TqTrustedObject>>) {
        unique_ptr::<TqTrustedObject, default_delete<TqTrustedObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqTrustedWeakFixedArray, default_delete<TqTrustedWeakFixedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTrustedWeakFixedArray, default_delete<TqTrustedWeakFixedArray>>) {
        unique_ptr::<TqTrustedWeakFixedArray, default_delete<TqTrustedWeakFixedArray>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqTurbofanBitsetType, default_delete<TqTurbofanBitsetType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurbofanBitsetType, default_delete<TqTurbofanBitsetType>>) {
        unique_ptr::<TqTurbofanBitsetType, default_delete<TqTurbofanBitsetType>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqTurbofanHeapConstantType, default_delete<TqTurbofanHeapConstantType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurbofanHeapConstantType, default_delete<TqTurbofanHeapConstantType>>) {
        unique_ptr::<TqTurbofanHeapConstantType, default_delete<TqTurbofanHeapConstantType>>::destroy::<(), (), ()>(
            this,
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
        >(this)
    }
}

impl rt::Destroy for unique_ptr<TqTurbofanRangeType, default_delete<TqTurbofanRangeType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurbofanRangeType, default_delete<TqTurbofanRangeType>>) {
        unique_ptr::<TqTurbofanRangeType, default_delete<TqTurbofanRangeType>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqTurbofanType, default_delete<TqTurbofanType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurbofanType, default_delete<TqTurbofanType>>) {
        unique_ptr::<TqTurbofanType, default_delete<TqTurbofanType>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqTurbofanUnionType, default_delete<TqTurbofanUnionType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurbofanUnionType, default_delete<TqTurbofanUnionType>>) {
        unique_ptr::<TqTurbofanUnionType, default_delete<TqTurbofanUnionType>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqTurboshaftFloat64RangeType, default_delete<TqTurboshaftFloat64RangeType>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<TqTurboshaftFloat64RangeType, default_delete<TqTurboshaftFloat64RangeType>>,
    ) {
        unique_ptr::<TqTurboshaftFloat64RangeType, default_delete<TqTurboshaftFloat64RangeType>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqTurboshaftFloat64SetType, default_delete<TqTurboshaftFloat64SetType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurboshaftFloat64SetType, default_delete<TqTurboshaftFloat64SetType>>) {
        unique_ptr::<TqTurboshaftFloat64SetType, default_delete<TqTurboshaftFloat64SetType>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqTurboshaftFloat64Type, default_delete<TqTurboshaftFloat64Type>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurboshaftFloat64Type, default_delete<TqTurboshaftFloat64Type>>) {
        unique_ptr::<TqTurboshaftFloat64Type, default_delete<TqTurboshaftFloat64Type>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqTurboshaftType, default_delete<TqTurboshaftType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurboshaftType, default_delete<TqTurboshaftType>>) {
        unique_ptr::<TqTurboshaftType, default_delete<TqTurboshaftType>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqTurboshaftWord32RangeType, default_delete<TqTurboshaftWord32RangeType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurboshaftWord32RangeType, default_delete<TqTurboshaftWord32RangeType>>) {
        unique_ptr::<TqTurboshaftWord32RangeType, default_delete<TqTurboshaftWord32RangeType>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqTurboshaftWord32SetType, default_delete<TqTurboshaftWord32SetType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurboshaftWord32SetType, default_delete<TqTurboshaftWord32SetType>>) {
        unique_ptr::<TqTurboshaftWord32SetType, default_delete<TqTurboshaftWord32SetType>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqTurboshaftWord32Type, default_delete<TqTurboshaftWord32Type>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurboshaftWord32Type, default_delete<TqTurboshaftWord32Type>>) {
        unique_ptr::<TqTurboshaftWord32Type, default_delete<TqTurboshaftWord32Type>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqTurboshaftWord64RangeType, default_delete<TqTurboshaftWord64RangeType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurboshaftWord64RangeType, default_delete<TqTurboshaftWord64RangeType>>) {
        unique_ptr::<TqTurboshaftWord64RangeType, default_delete<TqTurboshaftWord64RangeType>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqTurboshaftWord64SetType, default_delete<TqTurboshaftWord64SetType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurboshaftWord64SetType, default_delete<TqTurboshaftWord64SetType>>) {
        unique_ptr::<TqTurboshaftWord64SetType, default_delete<TqTurboshaftWord64SetType>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqTurboshaftWord64Type, default_delete<TqTurboshaftWord64Type>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqTurboshaftWord64Type, default_delete<TqTurboshaftWord64Type>>) {
        unique_ptr::<TqTurboshaftWord64Type, default_delete<TqTurboshaftWord64Type>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqUncompiledData, default_delete<TqUncompiledData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqUncompiledData, default_delete<TqUncompiledData>>) {
        unique_ptr::<TqUncompiledData, default_delete<TqUncompiledData>>::destroy::<(), (), ()>(this)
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
        >(this)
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
        unique_ptr::<TqUncompiledDataWithPreparseDataAndJob, default_delete<TqUncompiledDataWithPreparseDataAndJob>>::destroy::<(), (), ()>(this)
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
        >(this)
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
        >::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqUninitializedHeapNumber, default_delete<TqUninitializedHeapNumber>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqUninitializedHeapNumber, default_delete<TqUninitializedHeapNumber>>) {
        unique_ptr::<TqUninitializedHeapNumber, default_delete<TqUninitializedHeapNumber>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmArray, default_delete<TqWasmArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmArray, default_delete<TqWasmArray>>) {
        unique_ptr::<TqWasmArray, default_delete<TqWasmArray>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmCapiFunctionData, default_delete<TqWasmCapiFunctionData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmCapiFunctionData, default_delete<TqWasmCapiFunctionData>>) {
        unique_ptr::<TqWasmCapiFunctionData, default_delete<TqWasmCapiFunctionData>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmContinuationObject, default_delete<TqWasmContinuationObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmContinuationObject, default_delete<TqWasmContinuationObject>>) {
        unique_ptr::<TqWasmContinuationObject, default_delete<TqWasmContinuationObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmCustomMap, default_delete<TqWasmCustomMap>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmCustomMap, default_delete<TqWasmCustomMap>>) {
        unique_ptr::<TqWasmCustomMap, default_delete<TqWasmCustomMap>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmCustomMapWrapper, default_delete<TqWasmCustomMapWrapper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmCustomMapWrapper, default_delete<TqWasmCustomMapWrapper>>) {
        unique_ptr::<TqWasmCustomMapWrapper, default_delete<TqWasmCustomMapWrapper>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmExceptionTag, default_delete<TqWasmExceptionTag>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmExceptionTag, default_delete<TqWasmExceptionTag>>) {
        unique_ptr::<TqWasmExceptionTag, default_delete<TqWasmExceptionTag>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmExportedFunctionData, default_delete<TqWasmExportedFunctionData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmExportedFunctionData, default_delete<TqWasmExportedFunctionData>>) {
        unique_ptr::<TqWasmExportedFunctionData, default_delete<TqWasmExportedFunctionData>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<TqWasmFastApiCallData, default_delete<TqWasmFastApiCallData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmFastApiCallData, default_delete<TqWasmFastApiCallData>>) {
        unique_ptr::<TqWasmFastApiCallData, default_delete<TqWasmFastApiCallData>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmFuncRef, default_delete<TqWasmFuncRef>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmFuncRef, default_delete<TqWasmFuncRef>>) {
        unique_ptr::<TqWasmFuncRef, default_delete<TqWasmFuncRef>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmFunctionData, default_delete<TqWasmFunctionData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmFunctionData, default_delete<TqWasmFunctionData>>) {
        unique_ptr::<TqWasmFunctionData, default_delete<TqWasmFunctionData>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmGlobalObject, default_delete<TqWasmGlobalObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmGlobalObject, default_delete<TqWasmGlobalObject>>) {
        unique_ptr::<TqWasmGlobalObject, default_delete<TqWasmGlobalObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmImportData, default_delete<TqWasmImportData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmImportData, default_delete<TqWasmImportData>>) {
        unique_ptr::<TqWasmImportData, default_delete<TqWasmImportData>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmInstanceObject, default_delete<TqWasmInstanceObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmInstanceObject, default_delete<TqWasmInstanceObject>>) {
        unique_ptr::<TqWasmInstanceObject, default_delete<TqWasmInstanceObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmInternalFunction, default_delete<TqWasmInternalFunction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmInternalFunction, default_delete<TqWasmInternalFunction>>) {
        unique_ptr::<TqWasmInternalFunction, default_delete<TqWasmInternalFunction>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmMemoryObject, default_delete<TqWasmMemoryObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmMemoryObject, default_delete<TqWasmMemoryObject>>) {
        unique_ptr::<TqWasmMemoryObject, default_delete<TqWasmMemoryObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmModuleObject, default_delete<TqWasmModuleObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmModuleObject, default_delete<TqWasmModuleObject>>) {
        unique_ptr::<TqWasmModuleObject, default_delete<TqWasmModuleObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmObject, default_delete<TqWasmObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmObject, default_delete<TqWasmObject>>) {
        unique_ptr::<TqWasmObject, default_delete<TqWasmObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmResumeData, default_delete<TqWasmResumeData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmResumeData, default_delete<TqWasmResumeData>>) {
        unique_ptr::<TqWasmResumeData, default_delete<TqWasmResumeData>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmStackObject, default_delete<TqWasmStackObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmStackObject, default_delete<TqWasmStackObject>>) {
        unique_ptr::<TqWasmStackObject, default_delete<TqWasmStackObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmStringViewIter, default_delete<TqWasmStringViewIter>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmStringViewIter, default_delete<TqWasmStringViewIter>>) {
        unique_ptr::<TqWasmStringViewIter, default_delete<TqWasmStringViewIter>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmStruct, default_delete<TqWasmStruct>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmStruct, default_delete<TqWasmStruct>>) {
        unique_ptr::<TqWasmStruct, default_delete<TqWasmStruct>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmSuspenderObject, default_delete<TqWasmSuspenderObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmSuspenderObject, default_delete<TqWasmSuspenderObject>>) {
        unique_ptr::<TqWasmSuspenderObject, default_delete<TqWasmSuspenderObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmSuspendingObject, default_delete<TqWasmSuspendingObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmSuspendingObject, default_delete<TqWasmSuspendingObject>>) {
        unique_ptr::<TqWasmSuspendingObject, default_delete<TqWasmSuspendingObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmTableObject, default_delete<TqWasmTableObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmTableObject, default_delete<TqWasmTableObject>>) {
        unique_ptr::<TqWasmTableObject, default_delete<TqWasmTableObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmTagObject, default_delete<TqWasmTagObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmTagObject, default_delete<TqWasmTagObject>>) {
        unique_ptr::<TqWasmTagObject, default_delete<TqWasmTagObject>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWasmTypeInfo, default_delete<TqWasmTypeInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWasmTypeInfo, default_delete<TqWasmTypeInfo>>) {
        unique_ptr::<TqWasmTypeInfo, default_delete<TqWasmTypeInfo>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWeakArrayList, default_delete<TqWeakArrayList>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWeakArrayList, default_delete<TqWeakArrayList>>) {
        unique_ptr::<TqWeakArrayList, default_delete<TqWeakArrayList>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWeakCell, default_delete<TqWeakCell>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWeakCell, default_delete<TqWeakCell>>) {
        unique_ptr::<TqWeakCell, default_delete<TqWeakCell>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWeakFixedArray, default_delete<TqWeakFixedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWeakFixedArray, default_delete<TqWeakFixedArray>>) {
        unique_ptr::<TqWeakFixedArray, default_delete<TqWeakFixedArray>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TqWeakHomomorphicFixedArray, default_delete<TqWeakHomomorphicFixedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TqWeakHomomorphicFixedArray, default_delete<TqWeakHomomorphicFixedArray>>) {
        unique_ptr::<TqWeakHomomorphicFixedArray, default_delete<TqWeakHomomorphicFixedArray>>::destroy::<(), (), ()>(
            this,
        )
    }
}

#[inline]
pub unsafe fn make_unique_string_ref_ref(
    __args: TypeCheckResult,
    __args_2: *mut string,
    __args_3: *mut *const i8,
    __args_4: *mut VectorObjectProperty,
    __args_5: *mut vector<string, allocator<string>>,
) -> unique_ptr<ObjectPropertiesResult, default_delete<ObjectPropertiesResult>> {
    rt::temp!(t, string);
    rt::temp!(t_2, string);
    rt::temp!(t_3, VectorObjectProperty);
    rt::temp!(t_4, vector<string, allocator<string>>);
    let p = rt::operator_new(size_of::<ObjectPropertiesResult>()) as *mut ObjectPropertiesResult;
    ObjectPropertiesResult::construct_with_properties(
        p,
        __args,
        {
            *t.p() = string::new_copy(__args_2);
            t.live()
        },
        {
            *t_2.p() = string::with_s(*__args_3, rt::zeroed!(allocator<i8>));
            t_2.live()
        },
        {
            *t_3.p() = VectorObjectProperty::new_move(__args_4);
            t_3.live()
        },
        {
            *t_4.p() = vector::<string, allocator<string>>::new_move(__args_5);
            t_4.live()
        },
    );
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_i8_object_properties_result(
    __args: TypeCheckResult,
    __args_2: *const [i8; 17],
    __args_3: *const [i8; 25],
) -> unique_ptr<ObjectPropertiesResult, default_delete<ObjectPropertiesResult>> {
    rt::temp!(t, string);
    rt::temp!(t_2, string);
    let p = rt::operator_new(size_of::<ObjectPropertiesResult>()) as *mut ObjectPropertiesResult;
    ObjectPropertiesResult::construct(
        p,
        __args,
        {
            *t.p() = string::with_s(__args_2 as *const i8, rt::zeroed!(allocator<i8>));
            t.live()
        },
        {
            *t_2.p() = string::with_s(__args_3 as *const i8, rt::zeroed!(allocator<i8>));
            t_2.live()
        },
    );
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_string_ref(
    __args: TypeCheckResult,
    __args_2: *mut string,
    __args_3: *const [i8; 26],
) -> unique_ptr<ObjectPropertiesResult, default_delete<ObjectPropertiesResult>> {
    rt::temp!(t, string);
    rt::temp!(t_2, string);
    let p = rt::operator_new(size_of::<ObjectPropertiesResult>()) as *mut ObjectPropertiesResult;
    ObjectPropertiesResult::construct(
        p,
        __args,
        {
            *t.p() = string::new_copy(__args_2);
            t.live()
        },
        {
            *t_2.p() = string::with_s(__args_3 as *const i8, rt::zeroed!(allocator<i8>));
            t_2.live()
        },
    );
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_string_basic_string(
    __args: TypeCheckResult,
    __args_2: *mut string,
    __args_3: *const [i8; 18],
) -> unique_ptr<ObjectPropertiesResult, default_delete<ObjectPropertiesResult>> {
    rt::temp!(t, string);
    rt::temp!(t_2, string);
    let p = rt::operator_new(size_of::<ObjectPropertiesResult>()) as *mut ObjectPropertiesResult;
    ObjectPropertiesResult::construct(
        p,
        __args,
        {
            *t.p() = string::new_move(__args_2);
            t.live()
        },
        {
            *t_2.p() = string::with_s(__args_3 as *const i8, rt::zeroed!(allocator<i8>));
            t_2.live()
        },
    );
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_str_usize(
    __args: *const [i8; 10],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut usize,
    __args_5: *const i32,
    __args_6: *mut VectorStructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr<ObjectProperty, default_delete<ObjectProperty>> {
    rt::temp!(t, string);
    rt::temp!(t_2, string);
    rt::temp!(t_3, VectorStructProperty);
    let p = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    *t.p() = string::with_s(__args as *const i8, rt::zeroed!(allocator<i8>));
    ObjectProperty::construct(
        p,
        t.live(),
        {
            *t_2.p() = string::with_s(*__args_2, rt::zeroed!(allocator<i8>));
            t_2.live()
        },
        *__args_3,
        *__args_4,
        *__args_5 as usize,
        {
            *t_3.p() = VectorStructProperty::new_move(__args_6);
            t_3.live()
        },
        *__args_7,
    );
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_i8_object_property(
    __args: *const [i8; 20],
    __args_2: *const [i8; 49],
    __args_3: *mut usize,
    __args_4: *const i32,
    __args_5: *const i32,
    __args_6: *mut VectorStructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr<ObjectProperty, default_delete<ObjectProperty>> {
    rt::temp!(t, string);
    rt::temp!(t_2, string);
    rt::temp!(t_3, VectorStructProperty);
    let p = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    *t.p() = string::with_s(__args as *const i8, rt::zeroed!(allocator<i8>));
    ObjectProperty::construct(
        p,
        t.live(),
        {
            *t_2.p() = string::with_s(__args_2 as *const i8, rt::zeroed!(allocator<i8>));
            t_2.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5 as usize,
        {
            *t_3.p() = VectorStructProperty::new_move(__args_6);
            t_3.live()
        },
        *__args_7,
    );
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_str_i32(
    __args: *const [i8; 31],
    __args_2: *mut *const i8,
    __args_3: *mut usize,
    __args_4: *mut i32,
    __args_5: *mut usize,
    __args_6: *mut VectorStructProperty,
    __args_7: *mut PropertyKind,
) -> unique_ptr<ObjectProperty, default_delete<ObjectProperty>> {
    rt::temp!(t, string);
    rt::temp!(t_2, string);
    rt::temp!(t_3, VectorStructProperty);
    let p = rt::operator_new(size_of::<ObjectProperty>()) as *mut ObjectProperty;
    *t.p() = string::with_s(__args as *const i8, rt::zeroed!(allocator<i8>));
    ObjectProperty::construct(
        p,
        t.live(),
        {
            *t_2.p() = string::with_s(*__args_2, rt::zeroed!(allocator<i8>));
            t_2.live()
        },
        *__args_3,
        *__args_4 as usize,
        *__args_5,
        {
            *t_3.p() = VectorStructProperty::new_move(__args_6);
            t_3.live()
        },
        *__args_7,
    );
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_0(
    __args: *mut VectorObjectProperty,
) -> unique_ptr<StackFrameResult, default_delete<StackFrameResult>> {
    rt::temp!(t, VectorObjectProperty);
    let p = rt::operator_new(size_of::<StackFrameResult>()) as *mut StackFrameResult;
    *t.p() = VectorObjectProperty::new_move(__args);
    StackFrameResult::construct(p, t.live());
    unique_ptr::with_p(p)
}

#[inline]
pub unsafe fn make_unique_str_ref(
    __args: *const i8,
    __args_2: *mut *const i8,
    __args_3: *mut i32,
    __args_4: *const i32,
    __args_5: *mut i32,
) -> unique_ptr<StructProperty, default_delete<StructProperty>> {
    unique_ptr::<StructProperty, default_delete<StructProperty>>::with_p(rt::new_at(
        rt::operator_new(size_of::<StructProperty>()) as *mut StructProperty,
        StructProperty::new(
            &mut rt::scoped(string::with_s(__args, rt::zeroed!(allocator<i8>))).0,
            &mut rt::scoped(string::with_s(*__args_2, rt::zeroed!(allocator<i8>))).0,
            *__args_3 as usize,
            *__args_4 as u8,
            *__args_5 as u8,
        ),
    ))
}
