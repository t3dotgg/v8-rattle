// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime.cc, src/runtime/runtime.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7};
use crate::lib::__memory::unique_ptr::unique_ptr_Function_array;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::base::hashmap::{
    CustomMatcherTemplateHashMapImpl, DefaultAllocationPolicy, TemplateHashMapImpl_void_ptr_97a1,
    TemplateHashMapImpl_void_ptr_97a1_Impl, kDefaultHashMapCapacity,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::copies::base::once::CallOnce;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::ic::ic::{
    Runtime_CloneObjectIC_Miss, Runtime_CloneObjectIC_Slow, Runtime_DefineKeyedOwnIC_Miss,
    Runtime_DefineKeyedOwnIC_Slow, Runtime_DefineNamedOwnIC_Miss, Runtime_DefineNamedOwnIC_Slow,
    Runtime_ElementsTransitionAndStoreIC_Miss, Runtime_GetStringLengthAndUpdateFeedback,
    Runtime_HasElementWithInterceptor, Runtime_KeyedHasIC_Miss, Runtime_KeyedLoadIC_Miss, Runtime_KeyedStoreIC_Miss,
    Runtime_KeyedStoreIC_Slow, Runtime_LoadElementWithInterceptor, Runtime_LoadGlobalIC_Miss,
    Runtime_LoadGlobalIC_Slow, Runtime_LoadIC_Miss, Runtime_LoadIC_Miss_FromBaseline, Runtime_LoadNoFeedbackIC_Miss,
    Runtime_LoadPropertyPastInterceptor, Runtime_LoadWithReceiverIC_Miss, Runtime_LoadWithReceiverNoFeedbackIC_Miss,
    Runtime_ObjectAssignTryFastcase, Runtime_PatchLoadICUninitializedBaseline, Runtime_StoreCallbackProperty,
    Runtime_StoreGlobalICNoFeedback_Miss, Runtime_StoreGlobalIC_Miss, Runtime_StoreGlobalIC_Slow, Runtime_StoreIC_Miss,
    Runtime_StoreInArrayLiteralIC_Miss, Runtime_StoreInArrayLiteralIC_Slow, Runtime_StorePropertyPastInterceptor,
};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::runtime::runtime_array::{
    Runtime_ArrayIncludes_Slow, Runtime_ArrayIndexOf, Runtime_ArrayIsArray, Runtime_ArraySpeciesConstructor,
    Runtime_GrowArrayElements, Runtime_IsArray, Runtime_NewArray, Runtime_NormalizeElements,
    Runtime_TransitionElementsKind, Runtime_TransitionElementsKindWithKind,
};
use crate::src::runtime::runtime_atomics::{
    Runtime_AtomicsAdd, Runtime_AtomicsAnd, Runtime_AtomicsCompareExchange, Runtime_AtomicsExchange,
    Runtime_AtomicsLoad64, Runtime_AtomicsOr, Runtime_AtomicsStore64, Runtime_AtomicsSub, Runtime_AtomicsXor,
};
use crate::src::runtime::runtime_bigint::{
    Runtime_BigIntCompareToNumber, Runtime_BigIntCompareToString, Runtime_BigIntEqualToBigInt,
    Runtime_BigIntEqualToNumber, Runtime_BigIntEqualToString, Runtime_BigIntExponentiate, Runtime_BigIntToNumber,
    Runtime_BigIntUnaryOp, Runtime_ToBigInt, Runtime_ToBigIntConvertNumber,
};
use crate::src::runtime::runtime_classes::{
    Runtime_DefineClass, Runtime_LoadFromSuper, Runtime_LoadKeyedFromSuper, Runtime_StoreKeyedToSuper,
    Runtime_StoreToSuper, Runtime_ThrowConstructorNonCallableError, Runtime_ThrowNotSuperConstructor,
    Runtime_ThrowStaticPrototypeError, Runtime_ThrowSuperAlreadyCalledError, Runtime_ThrowSuperNotCalled,
    Runtime_ThrowUnsupportedSuperError,
};
use crate::src::runtime::runtime_collections::{
    Runtime_MapGrow, Runtime_MapShrink, Runtime_OrderedHashMapGrow, Runtime_OrderedHashSetGrow,
    Runtime_OrderedHashSetShrink, Runtime_SetGrow, Runtime_SetShrink, Runtime_TheHole, Runtime_WeakCollectionDelete,
    Runtime_WeakCollectionSet,
};
use crate::src::runtime::runtime_compiler::{
    Runtime_CheckTurboshaftTypeOf, Runtime_CompileLazy, Runtime_CompileOptimizedOSR,
    Runtime_CompileOptimizedOSRFromMaglev, Runtime_CompileOptimizedOSRFromMaglevInlined,
    Runtime_FunctionLogNextExecution, Runtime_InstallBaselineCode, Runtime_InstallSFICode,
    Runtime_LogOrTraceOptimizedOSREntry, Runtime_MarkLazyDeoptimizedOrFlushed, Runtime_NotifyDeoptimized,
    Runtime_ObserveNode, Runtime_OptimizeMaglevEager, Runtime_OptimizeTurbofanEager, Runtime_PatchBinopBaselineCode,
    Runtime_PatchBinopBaselineCodeAndThrow, Runtime_PatchCompareOpBaselineCode,
    Runtime_PatchCompareOpBaselineCodeAndThrow, Runtime_PatchUnaryOpBaselineCode,
    Runtime_PatchUnaryOpBaselineCodeAndThrow, Runtime_ResolvePossiblyDirectEval, Runtime_StartMaglevOptimizeJob,
    Runtime_StartTurbofanOptimizeJob, Runtime_VerifyType,
};
use crate::src::runtime::runtime_date::Runtime_DateCurrentTime;
use crate::src::runtime::runtime_debug::{
    Runtime_ClearStepping, Runtime_CollectGarbage, Runtime_DebugAsyncFunctionSuspended, Runtime_DebugBreakAtEntry,
    Runtime_DebugBreakOnBytecode, Runtime_DebugCollectCoverage, Runtime_DebugCollectWasmCoverage,
    Runtime_DebugGetLoadedScriptIds, Runtime_DebugOnFunctionCall, Runtime_DebugPrepareStepInSuspendedGenerator,
    Runtime_DebugPromiseThen, Runtime_DebugToggleBlockCoverage, Runtime_DebugTogglePreciseCoverage,
    Runtime_FunctionGetInferredName, Runtime_GetBreakLocations, Runtime_GetGeneratorScopeCount,
    Runtime_GetGeneratorScopeDetails, Runtime_HandleDebuggerStatement, Runtime_IncBlockCounter,
    Runtime_IsBreakOnException, Runtime_IterableForEach, Runtime_ProfileCreateSnapshotDataBlob, Runtime_ScheduleBreak,
    Runtime_ScriptLocationFromLine2, Runtime_SetGeneratorScopeVariableValue,
};
use crate::src::runtime::runtime_forin::{Runtime_ForInEnumerate, Runtime_ForInHasProperty};
use crate::src::runtime::runtime_function::{
    Runtime_Call, Runtime_FunctionGetScriptId, Runtime_FunctionGetScriptSource,
    Runtime_FunctionGetScriptSourcePosition, Runtime_FunctionGetSourceCode, Runtime_FunctionIsAPIFunction,
};
use crate::src::runtime::runtime_futex::{
    Runtime_AtomicsNumUnresolvedAsyncPromisesForTesting, Runtime_AtomicsNumWaitersForTesting,
    Runtime_SetAllowAtomicsWait,
};
use crate::src::runtime::runtime_generator::{
    Runtime_AsyncFunctionAwait, Runtime_AsyncFunctionEnter, Runtime_AsyncFunctionReject, Runtime_AsyncFunctionResolve,
    Runtime_AsyncGeneratorAwait, Runtime_AsyncGeneratorReject, Runtime_AsyncGeneratorResolve,
    Runtime_AsyncGeneratorYieldWithAwait, Runtime_CreateJSGeneratorObject, Runtime_GeneratorClose,
    Runtime_GeneratorGetFunction, Runtime_GeneratorGetResumeMode, Runtime_GeneratorYieldResult,
};
use crate::src::runtime::runtime_internal::{
    Runtime_AccessCheck, Runtime_AddLhsIsStringConstantInternalize, Runtime_AddRhsIsStringConstantInternalize,
    Runtime_AllocateByteArray, Runtime_AllocateInOldGeneration, Runtime_AllocateInSharedHeap,
    Runtime_AllocateInYoungGeneration, Runtime_AllowDynamicFunction,
    Runtime_BytecodeBudgetInterruptWithStackCheck_Ignition, Runtime_BytecodeBudgetInterruptWithStackCheck_Sparkplug,
    Runtime_BytecodeBudgetInterrupt_Ignition, Runtime_BytecodeBudgetInterrupt_Maglev,
    Runtime_BytecodeBudgetInterrupt_Sparkplug, Runtime_BytecodeBudgetLoopInterrupt_Maglev,
    Runtime_CreateAsyncFromSyncIterator, Runtime_CreateListFromArrayLike, Runtime_DoubleToStringWithRadix,
    Runtime_FatalInvalidSize, Runtime_FatalProcessOutOfMemoryInAllocateRaw,
    Runtime_FatalProcessOutOfMemoryInvalidArrayLength, Runtime_GetAndResetRuntimeCallStats,
    Runtime_GetAndResetTurboProfilingData, Runtime_GetInitializerFunction, Runtime_GetTemplateObject,
    Runtime_HandleNoHeapWritesInterrupts, Runtime_IncrementUseCounter,
    Runtime_InvalidateStringWrapperToPrimitiveProtector, Runtime_NewError, Runtime_NewReferenceError,
    Runtime_NewTypeError, Runtime_NotifyContextCellStateWillChange, Runtime_OrdinaryHasInstance,
    Runtime_PropagateException, Runtime_ReThrow, Runtime_ReThrowWithMessage, Runtime_ReportMessageFromMicrotask,
    Runtime_StackGuard, Runtime_StackGuardWithGap, Runtime_TerminateExecution, Runtime_Throw,
    Runtime_ThrowAccessedUninitializedVariable, Runtime_ThrowCalledNonCallable,
    Runtime_ThrowConstructedNonConstructable, Runtime_ThrowConstructorReturnedNonObject,
    Runtime_ThrowInvalidStringLength, Runtime_ThrowInvalidTypedArrayAlignment, Runtime_ThrowIteratorError,
    Runtime_ThrowIteratorResultNotAnObject, Runtime_ThrowNoAccess, Runtime_ThrowNotConstructor,
    Runtime_ThrowPatternAssignmentNonCoercible, Runtime_ThrowRangeError, Runtime_ThrowReferenceError,
    Runtime_ThrowSpreadArgError, Runtime_ThrowStackOverflow, Runtime_ThrowSymbolAsyncIteratorInvalid,
    Runtime_ThrowSymbolIteratorInvalid, Runtime_ThrowTargetNonFunction, Runtime_ThrowThrowMethodMissing,
    Runtime_ThrowTypeError, Runtime_ThrowTypeErrorIfStrict, Runtime_Typeof, Runtime_UnwindAndFindExceptionHandler,
    Runtime_VarargStackOverflow,
};
use crate::src::runtime::runtime_intl::{
    Runtime_FormatList, Runtime_FormatListToParts, Runtime_StringToLocaleLowerCase, Runtime_StringToLowerCaseIntl,
    Runtime_StringToUpperCaseIntl,
};
use crate::src::runtime::runtime_literals::{
    Runtime_CreateArrayLiteral, Runtime_CreateObjectLiteral, Runtime_CreateRegExpLiteral,
    Runtime_SetPrototypeProperties,
};
use crate::src::runtime::runtime_module::{
    Runtime_DynamicImportCall, Runtime_GetImportMetaObject, Runtime_GetModuleNamespace,
    Runtime_GetModuleNamespaceExport,
};
use crate::src::runtime::runtime_numbers::{
    Runtime_Float64ToStringSlow, Runtime_IsSmi, Runtime_MaxSmi, Runtime_NumberToStringSlow, Runtime_StringParseFloat,
    Runtime_StringParseInt, Runtime_StringToNumber,
};
use crate::src::runtime::runtime_object::{
    Runtime_AddDictionaryProperty, Runtime_AddPrivateBrand, Runtime_AllocateHeapNumber,
    Runtime_CheckFastIterableToListPrototype, Runtime_CompleteInobjectSlackTrackingForMap, Runtime_CopyDataProperties,
    Runtime_CopyDataPropertiesWithExcludedPropertiesOnStack, Runtime_CreateDataProperty,
    Runtime_CreateIterResultObject, Runtime_CreatePrivateAccessors, Runtime_DefineAccessorPropertyUnchecked,
    Runtime_DefineGetterPropertyUnchecked, Runtime_DefineKeyedOwnPropertyInLiteral, Runtime_DefineObjectOwnProperty,
    Runtime_DefineSetterPropertyUnchecked, Runtime_DeleteProperty, Runtime_GetDerivedMap, Runtime_GetFunctionName,
    Runtime_GetOwnPropertyDescriptorObject, Runtime_GetOwnPropertyKeys, Runtime_GetPrivateMember, Runtime_GetProperty,
    Runtime_HasFastPackedElements, Runtime_HasInPrototypeChain, Runtime_HasOwnConstDataProperty,
    Runtime_HasPrivateMember, Runtime_HasProperty, Runtime_InternalSetPrototype,
    Runtime_IsDictPropertyConstTrackingEnabled, Runtime_IsJSReceiver, Runtime_IterableToListWithInterceptor,
    Runtime_JSReceiverGetPrototypeOf, Runtime_JSReceiverPreventExtensionsDontThrow,
    Runtime_JSReceiverPreventExtensionsThrow, Runtime_JSReceiverSetPrototypeOfDontThrow,
    Runtime_JSReceiverSetPrototypeOfThrow, Runtime_LoadPrivateGetter, Runtime_LoadPrivateSetter, Runtime_NewObject,
    Runtime_ObjectCreate, Runtime_ObjectEntries, Runtime_ObjectEntriesSkipFastPath, Runtime_ObjectGetOwnPropertyNames,
    Runtime_ObjectGetOwnPropertyNamesTryFast, Runtime_ObjectHasOwnProperty, Runtime_ObjectIsExtensible,
    Runtime_ObjectKeys, Runtime_ObjectValues, Runtime_ObjectValuesSkipFastPath,
    Runtime_OptimizeObjectForAddingMultipleProperties, Runtime_SetDataProperties, Runtime_SetFunctionName,
    Runtime_SetKeyedProperty, Runtime_SetNamedProperty, Runtime_SetOwnPropertyIgnoreAttributes,
    Runtime_SetPrivateMember, Runtime_ShrinkNameDictionary, Runtime_ShrinkSwissNameDictionary, Runtime_SwissTableAdd,
    Runtime_SwissTableAllocate, Runtime_SwissTableDelete, Runtime_SwissTableDetailsAt, Runtime_SwissTableElementsCount,
    Runtime_SwissTableEquals, Runtime_SwissTableFindEntry, Runtime_SwissTableKeyAt, Runtime_SwissTableUpdate,
    Runtime_SwissTableValueAt, Runtime_ToFastProperties, Runtime_ToLength, Runtime_ToName, Runtime_ToNumber,
    Runtime_ToNumeric, Runtime_ToObject, Runtime_ToString, Runtime_TryMigrateInstance,
    Runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget,
};
use crate::src::runtime::runtime_operators::{
    Runtime_Add, Runtime_Equal, Runtime_GreaterThan, Runtime_GreaterThanOrEqual, Runtime_LessThan,
    Runtime_LessThanOrEqual, Runtime_NotEqual, Runtime_ReferenceEqual, Runtime_StrictEqual, Runtime_StrictNotEqual,
};
use crate::src::runtime::runtime_promise::{
    Runtime_ConstructAggregateErrorHelper, Runtime_ConstructInternalAggregateErrorHelper,
    Runtime_ConstructSuppressedError, Runtime_EnqueueMicrotask, Runtime_PerformMicrotaskCheckpoint,
    Runtime_PromiseHookAfter, Runtime_PromiseHookBefore, Runtime_PromiseHookInit, Runtime_PromiseRejectEventFromStack,
    Runtime_PromiseRevokeReject, Runtime_RejectPromise, Runtime_ResolvePromise, Runtime_RunMicrotaskCallback,
};
use crate::src::runtime::runtime_proxy::{
    Runtime_CheckProxyDeleteTrapResult, Runtime_CheckProxyGetSetTrapResult, Runtime_CheckProxyHasTrapResult,
    Runtime_GetPropertyWithReceiver, Runtime_IsJSProxy, Runtime_JSProxyGetHandler, Runtime_JSProxyGetTarget,
    Runtime_SetPropertyWithReceiver,
};
use crate::src::runtime::runtime_regexp::{
    Runtime_RegExpBuildIndices, Runtime_RegExpExec, Runtime_RegExpExecMultiple, Runtime_RegExpExperimentalOneshotExec,
    Runtime_RegExpGrowRegExpMatchInfo, Runtime_RegExpInitializeAndCompile, Runtime_RegExpMatchGlobalAtom,
    Runtime_RegExpReplaceRT, Runtime_RegExpSplit, Runtime_RegExpStringFromFlags,
    Runtime_StringReplaceNonGlobalRegExpWithFunction, Runtime_StringSplit,
};
use crate::src::runtime::runtime_scopes::{
    Runtime_AddAsyncDisposableValue, Runtime_AddDisposableValue, Runtime_DeclareEvalFunction, Runtime_DeclareEvalVar,
    Runtime_DeclareGlobals, Runtime_DeclareModuleExports, Runtime_DeleteLookupSlot, Runtime_DisposeDisposableStack,
    Runtime_HandleExceptionsInDisposeDisposableStack, Runtime_InitializeDisposableStack, Runtime_LoadLookupSlot,
    Runtime_LoadLookupSlotForCall, Runtime_LoadLookupSlotForCall_Baseline, Runtime_LoadLookupSlotInsideTypeof,
    Runtime_NewClosure, Runtime_NewFunctionContext, Runtime_NewRestParameter, Runtime_NewSloppyArguments,
    Runtime_NewStrictArguments, Runtime_PushBlockContext, Runtime_PushCatchContext, Runtime_PushWithContext,
    Runtime_StoreGlobalNoHoleCheckForReplLetOrConst, Runtime_StoreLookupSlot_Sloppy,
    Runtime_StoreLookupSlot_SloppyHoisting, Runtime_StoreLookupSlot_Strict, Runtime_ThrowAwaitUsingAssignError,
    Runtime_ThrowConstAssignError, Runtime_ThrowUsingAssignError,
};
use crate::src::runtime::runtime_shadow_realm::{
    Runtime_ShadowRealmImportValue, Runtime_ShadowRealmThrow, Runtime_ShadowRealmWrappedFunctionCreate,
};
use crate::src::runtime::runtime_strings::{
    Runtime_FlattenString, Runtime_GetSubstitution, Runtime_InternalizeString, Runtime_StringAdd,
    Runtime_StringAdd_LhsIsStringConstant_Internalize, Runtime_StringAdd_RhsIsStringConstant_Internalize,
    Runtime_StringBuilderConcat, Runtime_StringCharCodeAt, Runtime_StringCodePointAt, Runtime_StringCompare,
    Runtime_StringEqual, Runtime_StringEscapeQuotes, Runtime_StringGreaterThan, Runtime_StringGreaterThanOrEqual,
    Runtime_StringIsWellFormed, Runtime_StringLastIndexOf, Runtime_StringLessThan, Runtime_StringLessThanOrEqual,
    Runtime_StringMaxLength, Runtime_StringReplaceOneCharWithString, Runtime_StringSubstring, Runtime_StringToArray,
    Runtime_StringToWellFormed,
};
use crate::src::runtime::runtime_symbol::{
    Runtime_CreatePrivateBrandSymbol, Runtime_CreatePrivateNameSymbol, Runtime_CreatePrivateSymbol,
    Runtime_SymbolDescriptiveString, Runtime_SymbolIsPrivate,
};
use crate::src::runtime::runtime_test::{
    Runtime_Abort, Runtime_AbortCSADcheck, Runtime_AbortJS, Runtime_ActiveTierIsIgnition, Runtime_ActiveTierIsMaglev,
    Runtime_ActiveTierIsSparkplug, Runtime_ActiveTierIsTurbofan, Runtime_AllocateHeapNumberWithValue,
    Runtime_ArrayBufferDetachForceWasm, Runtime_ArrayIteratorProtector, Runtime_ArraySpeciesProtector,
    Runtime_AssertEscapeAnalysisElided, Runtime_AssertNotPeeled, Runtime_AssertPeeled, Runtime_BaselineOsr,
    Runtime_BenchMaglev, Runtime_BenchTurbofan, Runtime_BigIntMaxBits, Runtime_BlockAt, Runtime_ClearFunctionFeedback,
    Runtime_ClearMegamorphicStubCache, Runtime_CompileBaseline, Runtime_CompleteInobjectSlackTracking,
    Runtime_ConstructConsString, Runtime_ConstructDouble, Runtime_ConstructInternalizedString,
    Runtime_ConstructSlicedString, Runtime_ConstructThinString, Runtime_ConsumeCodeCache,
    Runtime_CurrentFrameIsTurbofan, Runtime_DebugPrint, Runtime_DebugPrintCppHeapPointerTable,
    Runtime_DebugPrintCppHeapPointerTableFilterTag, Runtime_DebugPrintExternalPointerTable,
    Runtime_DebugPrintExternalPointerTableFilterTag, Runtime_DebugPrintFloat, Runtime_DebugPrintGeneric,
    Runtime_DebugPrintPtr, Runtime_DebugPrintWord, Runtime_DebugTrace, Runtime_DebugTraceMinimal,
    Runtime_DeoptimizeFunction, Runtime_DeoptimizeNow, Runtime_DisableEagerInlining,
    Runtime_DisableOptimizationFinalization, Runtime_DisallowCodegenFromStrings, Runtime_DisassembleFunction,
    Runtime_EnableCodeLoggingForTesting, Runtime_EnsureFeedbackVectorForFunction, Runtime_ExhaustInterruptBudget,
    Runtime_FinalizeOptimization, Runtime_ForceFlush, Runtime_GetAbstractModuleSource, Runtime_GetBytecode,
    Runtime_GetCallable, Runtime_GetCodeCache, Runtime_GetFeedback, Runtime_GetFunctionForCurrentFrame,
    Runtime_GetHoleNaN, Runtime_GetHoleNaNLower, Runtime_GetHoleNaNUpper, Runtime_GetOptimizationStatus,
    Runtime_GetUndefinedNaN, Runtime_GetUndetectable, Runtime_GetWeakCollectionSize, Runtime_GlobalPrint,
    Runtime_HasCowElements, Runtime_HasDictionaryElements, Runtime_HasDoubleElements,
    Runtime_HasElementsInALargeObjectSpace, Runtime_HasFastElements, Runtime_HasFastProperties,
    Runtime_HasFixedBigInt64Elements, Runtime_HasFixedBigUint64Elements, Runtime_HasFixedFloat16Elements,
    Runtime_HasFixedFloat32Elements, Runtime_HasFixedFloat64Elements, Runtime_HasFixedInt16Elements,
    Runtime_HasFixedInt32Elements, Runtime_HasFixedInt8Elements, Runtime_HasFixedUint16Elements,
    Runtime_HasFixedUint32Elements, Runtime_HasFixedUint8ClampedElements, Runtime_HasFixedUint8Elements,
    Runtime_HasHoleyElements, Runtime_HasObjectElements, Runtime_HasPackedElements, Runtime_HasSloppyArgumentsElements,
    Runtime_HasSmiElements, Runtime_HasSmiOrObjectElements, Runtime_HaveSameMap, Runtime_HeapObjectVerify,
    Runtime_ICsAreEnabled, Runtime_InLargeObjectSpace, Runtime_InYoungGeneration, Runtime_InstallBytecode,
    Runtime_Is64Bit, Runtime_IsAtomicsWaitAllowed, Runtime_IsBeingInterpreted, Runtime_IsConcatSpreadableProtector,
    Runtime_IsConcurrentRecompilationSupported, Runtime_IsEfficiencyModeEnabled, Runtime_IsInPlaceInternalizableString,
    Runtime_IsInWritableSharedSpace, Runtime_IsInternalizedString, Runtime_IsMaglevEnabled, Runtime_IsSameHeapObject,
    Runtime_IsSharedString, Runtime_IsSparkplugEnabled, Runtime_IsTurbofanEnabled, Runtime_IsUndefinedDoubleEnabled,
    Runtime_IsWasmTieringPredictable, Runtime_LeakHole, Runtime_MajorGCForCompilerTesting,
    Runtime_MapIteratorProtector, Runtime_NeverOptimizeFunction, Runtime_NewRegExpWithBacktrackLimit,
    Runtime_NoElementsProtector, Runtime_NotifyContextDisposed, Runtime_OptimizeFunctionOnNextCall,
    Runtime_OptimizeMaglevOnNextCall, Runtime_OptimizeOsr, Runtime_PrepareFunctionForOptimization,
    Runtime_PrintWithNameForAssert, Runtime_PromiseSpeciesProtector, Runtime_RegExpSpeciesProtector,
    Runtime_RegexpHasBytecode, Runtime_RegexpHasNativeCode, Runtime_RegexpIsUnmodified,
    Runtime_RegexpQuickCheckRejects, Runtime_RegexpTypeTag, Runtime_Resume, Runtime_RunningInSimulator,
    Runtime_RuntimeEvaluateREPL, Runtime_ScheduleGCInStackCheck, Runtime_SerializeDeserializeNow,
    Runtime_SetAllocationTimeout, Runtime_SetBatterySaverMode, Runtime_SetDispatchTableGCInterval,
    Runtime_SetForceSlowPath, Runtime_SetIteratorProtector, Runtime_SetPriorityBestEffort,
    Runtime_SetPriorityUserBlocking, Runtime_SetPriorityUserVisible, Runtime_ShareObject, Runtime_SharedGC,
    Runtime_SimulateNewspaceFull, Runtime_StringIsFlat, Runtime_StringIsOneByteRepresentation,
    Runtime_StringIteratorProtector, Runtime_StringToCString, Runtime_StringUtf8Value,
    Runtime_StringWrapperToPrimitiveProtector, Runtime_SystemBreak, Runtime_TakeHeapSnapshot, Runtime_TraceEnter,
    Runtime_TraceExit, Runtime_TurbofanStaticAssert, Runtime_TypedArraySpeciesProtector,
    Runtime_VerifyGetJSBuiltinState, Runtime_WaitForBackgroundOptimization, Runtime_WaitUntilBlocked,
};
use crate::src::runtime::runtime_test_wasm::{
    Runtime_BuildRefTypeBitfield, Runtime_CheckIsOnCentralStack, Runtime_CountUnoptimizedWasmToJSWrapper,
    Runtime_DisallowWasmCodegen, Runtime_EstimateCurrentMemoryConsumption, Runtime_FlushLiftoffCode,
    Runtime_FreezeWasmLazyCompilation, Runtime_GenerateWasmCompilationHints, Runtime_GetWasmExceptionTagId,
    Runtime_GetWasmExceptionValues, Runtime_GetWasmRecoveredTrapCount, Runtime_HasUnoptimizedWasmToJSWrapper,
    Runtime_IsLiftoffFunction, Runtime_IsTurboFanFunction, Runtime_IsUncompiledWasmFunction, Runtime_IsWasmCode,
    Runtime_IsWasmDebugFunction, Runtime_IsWasmPartialOOBWriteNoop, Runtime_IsWasmTrapHandlerEnabled,
    Runtime_SetWasmCompileControls, Runtime_SetWasmInstantiateControls, Runtime_WasmArray,
    Runtime_WasmCompiledExportWrappersCount, Runtime_WasmDeoptsExecutedCount, Runtime_WasmDeoptsExecutedForFunction,
    Runtime_WasmEnterDebugging, Runtime_WasmGenerateRandomModule, Runtime_WasmGetNumberOfInstances,
    Runtime_WasmLeaveDebugging, Runtime_WasmNumCodeSpaces, Runtime_WasmStruct,
    Runtime_WasmSwitchToTheCentralStackCount, Runtime_WasmTierUpFunction, Runtime_WasmTraceEnter,
    Runtime_WasmTraceExit, Runtime_WasmTraceGlobal, Runtime_WasmTraceMemory, Runtime_WasmTriggerCodeGC,
    Runtime_WasmTriggerTierUpForTesting,
};
use crate::src::runtime::runtime_typedarray::{
    Runtime_ArrayBufferDetach, Runtime_ArrayBufferMaxByteLength, Runtime_ArrayBufferSetDetachKey,
    Runtime_GrowableSharedArrayBufferByteLength, Runtime_TypedArrayCopyElements, Runtime_TypedArrayGetBuffer,
    Runtime_TypedArraySet, Runtime_TypedArraySortFast,
};
use crate::src::runtime::runtime_utils::ObjectPair;
use crate::src::runtime::runtime_wasm::{
    Runtime_ClearWasmSuspenderResumeField, Runtime_IsWasmExternalFunction, Runtime_ThrowWasmError,
    Runtime_ThrowWasmFXSuspendError, Runtime_ThrowWasmJSPISuspendError, Runtime_ThrowWasmStackOverflow,
    Runtime_TierUpJSToWasmWrapper, Runtime_TierUpWasmToJSWrapper, Runtime_WasmAllocateContinuation,
    Runtime_WasmAllocateDescriptorStruct, Runtime_WasmAllocateFeedbackVector, Runtime_WasmAllocateSuspender,
    Runtime_WasmArrayCopy, Runtime_WasmArrayInitSegment, Runtime_WasmArrayNewSegment,
    Runtime_WasmCastToSpecialPrimitiveArray, Runtime_WasmCompileLazy, Runtime_WasmConfigureAllPrototypes,
    Runtime_WasmConfigureAllPrototypesOpt, Runtime_WasmDebugBreak, Runtime_WasmExternConvertAny,
    Runtime_WasmFunctionTableGet, Runtime_WasmFunctionTableSet, Runtime_WasmI32AtomicWait, Runtime_WasmI64AtomicWait,
    Runtime_WasmInternalFunctionCreateExternal, Runtime_WasmJSToWasmObject, Runtime_WasmLiftoffDeoptFinish,
    Runtime_WasmManagedObjectWait32, Runtime_WasmManagedObjectWait64, Runtime_WasmManagedObjectWaitRef,
    Runtime_WasmMemoryGrow, Runtime_WasmReThrow, Runtime_WasmRefFunc, Runtime_WasmStackGuard,
    Runtime_WasmStackGuardLoop, Runtime_WasmStringAdd_NoMapCheck_Shared, Runtime_WasmStringAsWtf8,
    Runtime_WasmStringConst, Runtime_WasmStringEncodeWtf16, Runtime_WasmStringEncodeWtf8,
    Runtime_WasmStringEncodeWtf8Array, Runtime_WasmStringFromCodePoint, Runtime_WasmStringHash,
    Runtime_WasmStringMeasureUtf8, Runtime_WasmStringMeasureWtf8, Runtime_WasmStringNewSegmentWtf8,
    Runtime_WasmStringNewWtf16, Runtime_WasmStringNewWtf16Array, Runtime_WasmStringNewWtf8,
    Runtime_WasmStringNewWtf8Array, Runtime_WasmStringToUtf8Array, Runtime_WasmStringViewWtf8Encode,
    Runtime_WasmStringViewWtf8Slice, Runtime_WasmSubstring, Runtime_WasmSubstringShared, Runtime_WasmSuspended,
    Runtime_WasmTableCopy, Runtime_WasmTableFill, Runtime_WasmTableGrow, Runtime_WasmTableInit, Runtime_WasmThrow,
    Runtime_WasmThrowDataViewDetachedError, Runtime_WasmThrowDataViewTypeError, Runtime_WasmThrowJSTypeError,
    Runtime_WasmThrowRangeError, Runtime_WasmThrowTypeError, Runtime_WasmTriggerTierUp,
    Runtime_WasmTypeAssertionFailed, Runtime_WasmWaitqueueNew, Runtime_WasmWasmToJSObject,
};
use crate::src::runtime::runtime_weak_refs::{
    Runtime_JSFinalizationRegistryRegisterWeakCellWithUnregisterToken, Runtime_JSWeakRefAddToKeptObjects,
};
use crate::src::strings::string_hasher::StringHasher;
use crate::src::utils::utils::CompareCharsEqual_u8_u8;

// clang-format on

pub static kIntrinsicFunctions: rt::ConstWords<[Runtime_Function; 724], 2896> = rt::ConstWords::new([
    0usize as *const (),
    c"DebugBreakOnBytecode".as_ptr() as *const (),
    rt::word(Runtime_DebugBreakOnBytecode as unsafe fn(i32, *mut usize, *mut Isolate) -> ObjectPair),
    513usize as *const (),
    1usize as *const (),
    c"LoadLookupSlotForCall".as_ptr() as *const (),
    rt::word(Runtime_LoadLookupSlotForCall as unsafe fn(i32, *mut usize, *mut Isolate) -> ObjectPair),
    513usize as *const (),
    2usize as *const (),
    c"ArrayIncludes_Slow".as_ptr() as *const (),
    rt::word(Runtime_ArrayIncludes_Slow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    3usize as *const (),
    c"ArrayIndexOf".as_ptr() as *const (),
    rt::word(Runtime_ArrayIndexOf as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    4usize as *const (),
    c"ArrayIsArray".as_ptr() as *const (),
    rt::word(Runtime_ArrayIsArray as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    5usize as *const (),
    c"ArraySpeciesConstructor".as_ptr() as *const (),
    rt::word(Runtime_ArraySpeciesConstructor as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    6usize as *const (),
    c"GrowArrayElements".as_ptr() as *const (),
    rt::word(Runtime_GrowArrayElements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    7usize as *const (),
    c"IsArray".as_ptr() as *const (),
    rt::word(Runtime_IsArray as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    8usize as *const (),
    c"NewArray".as_ptr() as *const (),
    rt::word(Runtime_NewArray as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    9usize as *const (),
    c"NormalizeElements".as_ptr() as *const (),
    rt::word(Runtime_NormalizeElements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    10usize as *const (),
    c"TransitionElementsKind".as_ptr() as *const (),
    rt::word(Runtime_TransitionElementsKind as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    11usize as *const (),
    c"TransitionElementsKindWithKind".as_ptr() as *const (),
    rt::word(Runtime_TransitionElementsKindWithKind as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    12usize as *const (),
    c"AtomicsLoad64".as_ptr() as *const (),
    rt::word(Runtime_AtomicsLoad64 as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    13usize as *const (),
    c"AtomicsStore64".as_ptr() as *const (),
    rt::word(Runtime_AtomicsStore64 as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    14usize as *const (),
    c"AtomicsAdd".as_ptr() as *const (),
    rt::word(Runtime_AtomicsAdd as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    15usize as *const (),
    c"AtomicsAnd".as_ptr() as *const (),
    rt::word(Runtime_AtomicsAnd as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    16usize as *const (),
    c"AtomicsCompareExchange".as_ptr() as *const (),
    rt::word(Runtime_AtomicsCompareExchange as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    17usize as *const (),
    c"AtomicsExchange".as_ptr() as *const (),
    rt::word(Runtime_AtomicsExchange as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    18usize as *const (),
    c"AtomicsNumWaitersForTesting".as_ptr() as *const (),
    rt::word(Runtime_AtomicsNumWaitersForTesting as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    19usize as *const (),
    c"AtomicsNumUnresolvedAsyncPromisesForTesting".as_ptr() as *const (),
    rt::word(Runtime_AtomicsNumUnresolvedAsyncPromisesForTesting as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    20usize as *const (),
    c"AtomicsOr".as_ptr() as *const (),
    rt::word(Runtime_AtomicsOr as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    21usize as *const (),
    c"AtomicsSub".as_ptr() as *const (),
    rt::word(Runtime_AtomicsSub as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    22usize as *const (),
    c"AtomicsXor".as_ptr() as *const (),
    rt::word(Runtime_AtomicsXor as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    23usize as *const (),
    c"SetAllowAtomicsWait".as_ptr() as *const (),
    rt::word(Runtime_SetAllowAtomicsWait as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    24usize as *const (),
    c"BigIntCompareToNumber".as_ptr() as *const (),
    rt::word(Runtime_BigIntCompareToNumber as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    25usize as *const (),
    c"BigIntCompareToString".as_ptr() as *const (),
    rt::word(Runtime_BigIntCompareToString as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    26usize as *const (),
    c"BigIntEqualToBigInt".as_ptr() as *const (),
    rt::word(Runtime_BigIntEqualToBigInt as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    27usize as *const (),
    c"BigIntEqualToNumber".as_ptr() as *const (),
    rt::word(Runtime_BigIntEqualToNumber as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    28usize as *const (),
    c"BigIntEqualToString".as_ptr() as *const (),
    rt::word(Runtime_BigIntEqualToString as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    29usize as *const (),
    c"BigIntExponentiate".as_ptr() as *const (),
    rt::word(Runtime_BigIntExponentiate as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    30usize as *const (),
    c"BigIntToNumber".as_ptr() as *const (),
    rt::word(Runtime_BigIntToNumber as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    31usize as *const (),
    c"BigIntUnaryOp".as_ptr() as *const (),
    rt::word(Runtime_BigIntUnaryOp as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    32usize as *const (),
    c"ToBigInt".as_ptr() as *const (),
    rt::word(Runtime_ToBigInt as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    33usize as *const (),
    c"ToBigIntConvertNumber".as_ptr() as *const (),
    rt::word(Runtime_ToBigIntConvertNumber as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    34usize as *const (),
    c"ThrowConstructorNonCallableError".as_ptr() as *const (),
    rt::word(Runtime_ThrowConstructorNonCallableError as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    35usize as *const (),
    c"ThrowNotSuperConstructor".as_ptr() as *const (),
    rt::word(Runtime_ThrowNotSuperConstructor as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    36usize as *const (),
    c"ThrowStaticPrototypeError".as_ptr() as *const (),
    rt::word(Runtime_ThrowStaticPrototypeError as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    37usize as *const (),
    c"ThrowSuperAlreadyCalledError".as_ptr() as *const (),
    rt::word(Runtime_ThrowSuperAlreadyCalledError as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    38usize as *const (),
    c"ThrowSuperNotCalled".as_ptr() as *const (),
    rt::word(Runtime_ThrowSuperNotCalled as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    39usize as *const (),
    c"ThrowUnsupportedSuperError".as_ptr() as *const (),
    rt::word(Runtime_ThrowUnsupportedSuperError as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    40usize as *const (),
    c"DefineClass".as_ptr() as *const (),
    rt::word(Runtime_DefineClass as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    41usize as *const (),
    c"LoadFromSuper".as_ptr() as *const (),
    rt::word(Runtime_LoadFromSuper as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    42usize as *const (),
    c"LoadKeyedFromSuper".as_ptr() as *const (),
    rt::word(Runtime_LoadKeyedFromSuper as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    43usize as *const (),
    c"StoreKeyedToSuper".as_ptr() as *const (),
    rt::word(Runtime_StoreKeyedToSuper as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    44usize as *const (),
    c"StoreToSuper".as_ptr() as *const (),
    rt::word(Runtime_StoreToSuper as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    45usize as *const (),
    c"MapGrow".as_ptr() as *const (),
    rt::word(Runtime_MapGrow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    46usize as *const (),
    c"MapShrink".as_ptr() as *const (),
    rt::word(Runtime_MapShrink as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    47usize as *const (),
    c"OrderedHashSetGrow".as_ptr() as *const (),
    rt::word(Runtime_OrderedHashSetGrow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    48usize as *const (),
    c"SetGrow".as_ptr() as *const (),
    rt::word(Runtime_SetGrow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    49usize as *const (),
    c"SetShrink".as_ptr() as *const (),
    rt::word(Runtime_SetShrink as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    50usize as *const (),
    c"OrderedHashSetShrink".as_ptr() as *const (),
    rt::word(Runtime_OrderedHashSetShrink as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    51usize as *const (),
    c"TheHole".as_ptr() as *const (),
    rt::word(Runtime_TheHole as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    52usize as *const (),
    c"WeakCollectionDelete".as_ptr() as *const (),
    rt::word(Runtime_WeakCollectionDelete as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    53usize as *const (),
    c"WeakCollectionSet".as_ptr() as *const (),
    rt::word(Runtime_WeakCollectionSet as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    54usize as *const (),
    c"OrderedHashMapGrow".as_ptr() as *const (),
    rt::word(Runtime_OrderedHashMapGrow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    55usize as *const (),
    c"CompileOptimizedOSR".as_ptr() as *const (),
    rt::word(Runtime_CompileOptimizedOSR as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    56usize as *const (),
    c"CompileOptimizedOSRFromMaglev".as_ptr() as *const (),
    rt::word(Runtime_CompileOptimizedOSRFromMaglev as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    57usize as *const (),
    c"CompileOptimizedOSRFromMaglevInlined".as_ptr() as *const (),
    rt::word(Runtime_CompileOptimizedOSRFromMaglevInlined as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    58usize as *const (),
    c"LogOrTraceOptimizedOSREntry".as_ptr() as *const (),
    rt::word(Runtime_LogOrTraceOptimizedOSREntry as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    59usize as *const (),
    c"CompileLazy".as_ptr() as *const (),
    rt::word(Runtime_CompileLazy as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    60usize as *const (),
    c"InstallBaselineCode".as_ptr() as *const (),
    rt::word(Runtime_InstallBaselineCode as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    61usize as *const (),
    c"InstallSFICode".as_ptr() as *const (),
    rt::word(Runtime_InstallSFICode as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    62usize as *const (),
    c"NotifyDeoptimized".as_ptr() as *const (),
    rt::word(Runtime_NotifyDeoptimized as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    63usize as *const (),
    c"ObserveNode".as_ptr() as *const (),
    rt::word(Runtime_ObserveNode as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    64usize as *const (),
    c"ResolvePossiblyDirectEval".as_ptr() as *const (),
    rt::word(Runtime_ResolvePossiblyDirectEval as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    262usize as *const (),
    65usize as *const (),
    c"VerifyType".as_ptr() as *const (),
    rt::word(Runtime_VerifyType as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    66usize as *const (),
    c"CheckTurboshaftTypeOf".as_ptr() as *const (),
    rt::word(Runtime_CheckTurboshaftTypeOf as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    67usize as *const (),
    c"PatchCompareOpBaselineCode".as_ptr() as *const (),
    rt::word(Runtime_PatchCompareOpBaselineCode as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    68usize as *const (),
    c"PatchCompareOpBaselineCodeAndThrow".as_ptr() as *const (),
    rt::word(Runtime_PatchCompareOpBaselineCodeAndThrow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    69usize as *const (),
    c"PatchBinopBaselineCode".as_ptr() as *const (),
    rt::word(Runtime_PatchBinopBaselineCode as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    70usize as *const (),
    c"PatchBinopBaselineCodeAndThrow".as_ptr() as *const (),
    rt::word(Runtime_PatchBinopBaselineCodeAndThrow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    71usize as *const (),
    c"PatchUnaryOpBaselineCode".as_ptr() as *const (),
    rt::word(Runtime_PatchUnaryOpBaselineCode as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    72usize as *const (),
    c"PatchUnaryOpBaselineCodeAndThrow".as_ptr() as *const (),
    rt::word(Runtime_PatchUnaryOpBaselineCodeAndThrow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    73usize as *const (),
    c"FunctionLogNextExecution".as_ptr() as *const (),
    rt::word(Runtime_FunctionLogNextExecution as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    74usize as *const (),
    c"OptimizeMaglevEager".as_ptr() as *const (),
    rt::word(Runtime_OptimizeMaglevEager as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    75usize as *const (),
    c"StartMaglevOptimizeJob".as_ptr() as *const (),
    rt::word(Runtime_StartMaglevOptimizeJob as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    76usize as *const (),
    c"OptimizeTurbofanEager".as_ptr() as *const (),
    rt::word(Runtime_OptimizeTurbofanEager as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    77usize as *const (),
    c"StartTurbofanOptimizeJob".as_ptr() as *const (),
    rt::word(Runtime_StartTurbofanOptimizeJob as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    78usize as *const (),
    c"MarkLazyDeoptimizedOrFlushed".as_ptr() as *const (),
    rt::word(Runtime_MarkLazyDeoptimizedOrFlushed as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    79usize as *const (),
    c"DateCurrentTime".as_ptr() as *const (),
    rt::word(Runtime_DateCurrentTime as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    80usize as *const (),
    c"ClearStepping".as_ptr() as *const (),
    rt::word(Runtime_ClearStepping as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    81usize as *const (),
    c"CollectGarbage".as_ptr() as *const (),
    rt::word(Runtime_CollectGarbage as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    82usize as *const (),
    c"DebugAsyncFunctionSuspended".as_ptr() as *const (),
    rt::word(Runtime_DebugAsyncFunctionSuspended as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    83usize as *const (),
    c"DebugBreakAtEntry".as_ptr() as *const (),
    rt::word(Runtime_DebugBreakAtEntry as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    84usize as *const (),
    c"DebugCollectCoverage".as_ptr() as *const (),
    rt::word(Runtime_DebugCollectCoverage as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    85usize as *const (),
    c"DebugGetLoadedScriptIds".as_ptr() as *const (),
    rt::word(Runtime_DebugGetLoadedScriptIds as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    86usize as *const (),
    c"DebugOnFunctionCall".as_ptr() as *const (),
    rt::word(Runtime_DebugOnFunctionCall as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    87usize as *const (),
    c"DebugPrepareStepInSuspendedGenerator".as_ptr() as *const (),
    rt::word(Runtime_DebugPrepareStepInSuspendedGenerator as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    88usize as *const (),
    c"DebugPromiseThen".as_ptr() as *const (),
    rt::word(Runtime_DebugPromiseThen as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    89usize as *const (),
    c"DebugToggleBlockCoverage".as_ptr() as *const (),
    rt::word(Runtime_DebugToggleBlockCoverage as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    90usize as *const (),
    c"DebugTogglePreciseCoverage".as_ptr() as *const (),
    rt::word(Runtime_DebugTogglePreciseCoverage as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    91usize as *const (),
    c"FunctionGetInferredName".as_ptr() as *const (),
    rt::word(Runtime_FunctionGetInferredName as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    92usize as *const (),
    c"GetBreakLocations".as_ptr() as *const (),
    rt::word(Runtime_GetBreakLocations as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    93usize as *const (),
    c"GetGeneratorScopeCount".as_ptr() as *const (),
    rt::word(Runtime_GetGeneratorScopeCount as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    94usize as *const (),
    c"GetGeneratorScopeDetails".as_ptr() as *const (),
    rt::word(Runtime_GetGeneratorScopeDetails as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    95usize as *const (),
    c"HandleDebuggerStatement".as_ptr() as *const (),
    rt::word(Runtime_HandleDebuggerStatement as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    96usize as *const (),
    c"IsBreakOnException".as_ptr() as *const (),
    rt::word(Runtime_IsBreakOnException as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    97usize as *const (),
    c"IterableForEach".as_ptr() as *const (),
    rt::word(Runtime_IterableForEach as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    98usize as *const (),
    c"ProfileCreateSnapshotDataBlob".as_ptr() as *const (),
    rt::word(Runtime_ProfileCreateSnapshotDataBlob as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    99usize as *const (),
    c"ScheduleBreak".as_ptr() as *const (),
    rt::word(Runtime_ScheduleBreak as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    100usize as *const (),
    c"ScriptLocationFromLine2".as_ptr() as *const (),
    rt::word(Runtime_ScriptLocationFromLine2 as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    101usize as *const (),
    c"SetGeneratorScopeVariableValue".as_ptr() as *const (),
    rt::word(Runtime_SetGeneratorScopeVariableValue as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    102usize as *const (),
    c"IncBlockCounter".as_ptr() as *const (),
    rt::word(Runtime_IncBlockCounter as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    103usize as *const (),
    c"ForInEnumerate".as_ptr() as *const (),
    rt::word(Runtime_ForInEnumerate as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    104usize as *const (),
    c"ForInHasProperty".as_ptr() as *const (),
    rt::word(Runtime_ForInHasProperty as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    105usize as *const (),
    c"Call".as_ptr() as *const (),
    rt::word(Runtime_Call as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    106usize as *const (),
    c"FunctionGetScriptSource".as_ptr() as *const (),
    rt::word(Runtime_FunctionGetScriptSource as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    107usize as *const (),
    c"FunctionGetScriptId".as_ptr() as *const (),
    rt::word(Runtime_FunctionGetScriptId as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    108usize as *const (),
    c"FunctionGetScriptSourcePosition".as_ptr() as *const (),
    rt::word(Runtime_FunctionGetScriptSourcePosition as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    109usize as *const (),
    c"FunctionGetSourceCode".as_ptr() as *const (),
    rt::word(Runtime_FunctionGetSourceCode as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    110usize as *const (),
    c"FunctionIsAPIFunction".as_ptr() as *const (),
    rt::word(Runtime_FunctionIsAPIFunction as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    111usize as *const (),
    c"AsyncFunctionAwait".as_ptr() as *const (),
    rt::word(Runtime_AsyncFunctionAwait as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    112usize as *const (),
    c"AsyncFunctionEnter".as_ptr() as *const (),
    rt::word(Runtime_AsyncFunctionEnter as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    113usize as *const (),
    c"AsyncFunctionReject".as_ptr() as *const (),
    rt::word(Runtime_AsyncFunctionReject as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    114usize as *const (),
    c"AsyncFunctionResolve".as_ptr() as *const (),
    rt::word(Runtime_AsyncFunctionResolve as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    115usize as *const (),
    c"AsyncGeneratorAwait".as_ptr() as *const (),
    rt::word(Runtime_AsyncGeneratorAwait as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    116usize as *const (),
    c"AsyncGeneratorReject".as_ptr() as *const (),
    rt::word(Runtime_AsyncGeneratorReject as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    117usize as *const (),
    c"AsyncGeneratorResolve".as_ptr() as *const (),
    rt::word(Runtime_AsyncGeneratorResolve as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    118usize as *const (),
    c"AsyncGeneratorYieldWithAwait".as_ptr() as *const (),
    rt::word(Runtime_AsyncGeneratorYieldWithAwait as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    119usize as *const (),
    c"CreateJSGeneratorObject".as_ptr() as *const (),
    rt::word(Runtime_CreateJSGeneratorObject as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    120usize as *const (),
    c"GeneratorClose".as_ptr() as *const (),
    rt::word(Runtime_GeneratorClose as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    121usize as *const (),
    c"GeneratorGetFunction".as_ptr() as *const (),
    rt::word(Runtime_GeneratorGetFunction as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    122usize as *const (),
    c"GeneratorGetResumeMode".as_ptr() as *const (),
    rt::word(Runtime_GeneratorGetResumeMode as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    123usize as *const (),
    c"ElementsTransitionAndStoreIC_Miss".as_ptr() as *const (),
    rt::word(Runtime_ElementsTransitionAndStoreIC_Miss as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    262usize as *const (),
    124usize as *const (),
    c"KeyedLoadIC_Miss".as_ptr() as *const (),
    rt::word(Runtime_KeyedLoadIC_Miss as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    125usize as *const (),
    c"KeyedStoreIC_Miss".as_ptr() as *const (),
    rt::word(Runtime_KeyedStoreIC_Miss as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    261usize as *const (),
    126usize as *const (),
    c"DefineKeyedOwnIC_Miss".as_ptr() as *const (),
    rt::word(Runtime_DefineKeyedOwnIC_Miss as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    261usize as *const (),
    127usize as *const (),
    c"StoreInArrayLiteralIC_Miss".as_ptr() as *const (),
    rt::word(Runtime_StoreInArrayLiteralIC_Miss as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    261usize as *const (),
    128usize as *const (),
    c"DefineNamedOwnIC_Slow".as_ptr() as *const (),
    rt::word(Runtime_DefineNamedOwnIC_Slow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    129usize as *const (),
    c"KeyedStoreIC_Slow".as_ptr() as *const (),
    rt::word(Runtime_KeyedStoreIC_Slow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    130usize as *const (),
    c"DefineKeyedOwnIC_Slow".as_ptr() as *const (),
    rt::word(Runtime_DefineKeyedOwnIC_Slow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    131usize as *const (),
    c"LoadElementWithInterceptor".as_ptr() as *const (),
    rt::word(Runtime_LoadElementWithInterceptor as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    132usize as *const (),
    c"LoadGlobalIC_Miss".as_ptr() as *const (),
    rt::word(Runtime_LoadGlobalIC_Miss as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    133usize as *const (),
    c"LoadGlobalIC_Slow".as_ptr() as *const (),
    rt::word(Runtime_LoadGlobalIC_Slow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    134usize as *const (),
    c"LoadIC_Miss".as_ptr() as *const (),
    rt::word(Runtime_LoadIC_Miss as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    135usize as *const (),
    c"LoadIC_Miss_FromBaseline".as_ptr() as *const (),
    rt::word(Runtime_LoadIC_Miss_FromBaseline as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    136usize as *const (),
    c"PatchLoadICUninitializedBaseline".as_ptr() as *const (),
    rt::word(Runtime_PatchLoadICUninitializedBaseline as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    137usize as *const (),
    c"GetStringLengthAndUpdateFeedback".as_ptr() as *const (),
    rt::word(Runtime_GetStringLengthAndUpdateFeedback as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    138usize as *const (),
    c"LoadNoFeedbackIC_Miss".as_ptr() as *const (),
    rt::word(Runtime_LoadNoFeedbackIC_Miss as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    139usize as *const (),
    c"LoadWithReceiverIC_Miss".as_ptr() as *const (),
    rt::word(Runtime_LoadWithReceiverIC_Miss as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    261usize as *const (),
    140usize as *const (),
    c"LoadWithReceiverNoFeedbackIC_Miss".as_ptr() as *const (),
    rt::word(Runtime_LoadWithReceiverNoFeedbackIC_Miss as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    141usize as *const (),
    c"LoadPropertyPastInterceptor".as_ptr() as *const (),
    rt::word(Runtime_LoadPropertyPastInterceptor as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    262usize as *const (),
    142usize as *const (),
    c"StoreCallbackProperty".as_ptr() as *const (),
    rt::word(Runtime_StoreCallbackProperty as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    261usize as *const (),
    143usize as *const (),
    c"StoreGlobalIC_Miss".as_ptr() as *const (),
    rt::word(Runtime_StoreGlobalIC_Miss as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    144usize as *const (),
    c"StoreGlobalICNoFeedback_Miss".as_ptr() as *const (),
    rt::word(Runtime_StoreGlobalICNoFeedback_Miss as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    145usize as *const (),
    c"StoreGlobalIC_Slow".as_ptr() as *const (),
    rt::word(Runtime_StoreGlobalIC_Slow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    261usize as *const (),
    146usize as *const (),
    c"StoreIC_Miss".as_ptr() as *const (),
    rt::word(Runtime_StoreIC_Miss as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    261usize as *const (),
    147usize as *const (),
    c"DefineNamedOwnIC_Miss".as_ptr() as *const (),
    rt::word(Runtime_DefineNamedOwnIC_Miss as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    261usize as *const (),
    148usize as *const (),
    c"StoreInArrayLiteralIC_Slow".as_ptr() as *const (),
    rt::word(Runtime_StoreInArrayLiteralIC_Slow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    149usize as *const (),
    c"StorePropertyPastInterceptor".as_ptr() as *const (),
    rt::word(Runtime_StorePropertyPastInterceptor as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    150usize as *const (),
    c"CloneObjectIC_Slow".as_ptr() as *const (),
    rt::word(Runtime_CloneObjectIC_Slow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    151usize as *const (),
    c"CloneObjectIC_Miss".as_ptr() as *const (),
    rt::word(Runtime_CloneObjectIC_Miss as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    152usize as *const (),
    c"KeyedHasIC_Miss".as_ptr() as *const (),
    rt::word(Runtime_KeyedHasIC_Miss as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    153usize as *const (),
    c"HasElementWithInterceptor".as_ptr() as *const (),
    rt::word(Runtime_HasElementWithInterceptor as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    154usize as *const (),
    c"ObjectAssignTryFastcase".as_ptr() as *const (),
    rt::word(Runtime_ObjectAssignTryFastcase as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    155usize as *const (),
    c"Throw".as_ptr() as *const (),
    rt::word(Runtime_Throw as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    156usize as *const (),
    c"ThrowTargetNonFunction".as_ptr() as *const (),
    rt::word(Runtime_ThrowTargetNonFunction as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    157usize as *const (),
    c"ThrowCalledNonCallable".as_ptr() as *const (),
    rt::word(Runtime_ThrowCalledNonCallable as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    158usize as *const (),
    c"ThrowConstructedNonConstructable".as_ptr() as *const (),
    rt::word(Runtime_ThrowConstructedNonConstructable as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    159usize as *const (),
    c"ThrowConstructorReturnedNonObject".as_ptr() as *const (),
    rt::word(Runtime_ThrowConstructorReturnedNonObject as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    160usize as *const (),
    c"ThrowInvalidStringLength".as_ptr() as *const (),
    rt::word(Runtime_ThrowInvalidStringLength as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    161usize as *const (),
    c"ThrowInvalidTypedArrayAlignment".as_ptr() as *const (),
    rt::word(Runtime_ThrowInvalidTypedArrayAlignment as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    162usize as *const (),
    c"ThrowIteratorError".as_ptr() as *const (),
    rt::word(Runtime_ThrowIteratorError as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    163usize as *const (),
    c"ThrowSpreadArgError".as_ptr() as *const (),
    rt::word(Runtime_ThrowSpreadArgError as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    164usize as *const (),
    c"ThrowIteratorResultNotAnObject".as_ptr() as *const (),
    rt::word(Runtime_ThrowIteratorResultNotAnObject as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    165usize as *const (),
    c"ThrowNoAccess".as_ptr() as *const (),
    rt::word(Runtime_ThrowNoAccess as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    166usize as *const (),
    c"ThrowNotConstructor".as_ptr() as *const (),
    rt::word(Runtime_ThrowNotConstructor as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    167usize as *const (),
    c"ThrowPatternAssignmentNonCoercible".as_ptr() as *const (),
    rt::word(Runtime_ThrowPatternAssignmentNonCoercible as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    168usize as *const (),
    c"ThrowRangeError".as_ptr() as *const (),
    rt::word(Runtime_ThrowRangeError as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    169usize as *const (),
    c"ThrowReferenceError".as_ptr() as *const (),
    rt::word(Runtime_ThrowReferenceError as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    170usize as *const (),
    c"ThrowAccessedUninitializedVariable".as_ptr() as *const (),
    rt::word(Runtime_ThrowAccessedUninitializedVariable as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    171usize as *const (),
    c"VarargStackOverflow".as_ptr() as *const (),
    rt::word(Runtime_VarargStackOverflow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    172usize as *const (),
    c"ThrowStackOverflow".as_ptr() as *const (),
    rt::word(Runtime_ThrowStackOverflow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    173usize as *const (),
    c"ThrowSymbolAsyncIteratorInvalid".as_ptr() as *const (),
    rt::word(Runtime_ThrowSymbolAsyncIteratorInvalid as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    174usize as *const (),
    c"ThrowSymbolIteratorInvalid".as_ptr() as *const (),
    rt::word(Runtime_ThrowSymbolIteratorInvalid as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    175usize as *const (),
    c"ThrowThrowMethodMissing".as_ptr() as *const (),
    rt::word(Runtime_ThrowThrowMethodMissing as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    176usize as *const (),
    c"ThrowTypeError".as_ptr() as *const (),
    rt::word(Runtime_ThrowTypeError as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    177usize as *const (),
    c"ThrowTypeErrorIfStrict".as_ptr() as *const (),
    rt::word(Runtime_ThrowTypeErrorIfStrict as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    178usize as *const (),
    c"ReThrow".as_ptr() as *const (),
    rt::word(Runtime_ReThrow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    179usize as *const (),
    c"ReThrowWithMessage".as_ptr() as *const (),
    rt::word(Runtime_ReThrowWithMessage as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    180usize as *const (),
    c"AccessCheck".as_ptr() as *const (),
    rt::word(Runtime_AccessCheck as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    181usize as *const (),
    c"AllocateByteArray".as_ptr() as *const (),
    rt::word(Runtime_AllocateByteArray as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    182usize as *const (),
    c"AllocateInYoungGeneration".as_ptr() as *const (),
    rt::word(Runtime_AllocateInYoungGeneration as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    183usize as *const (),
    c"AllocateInOldGeneration".as_ptr() as *const (),
    rt::word(Runtime_AllocateInOldGeneration as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    184usize as *const (),
    c"AllocateInSharedHeap".as_ptr() as *const (),
    rt::word(Runtime_AllocateInSharedHeap as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    185usize as *const (),
    c"AllowDynamicFunction".as_ptr() as *const (),
    rt::word(Runtime_AllowDynamicFunction as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    186usize as *const (),
    c"CreateAsyncFromSyncIterator".as_ptr() as *const (),
    rt::word(Runtime_CreateAsyncFromSyncIterator as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    187usize as *const (),
    c"CreateListFromArrayLike".as_ptr() as *const (),
    rt::word(Runtime_CreateListFromArrayLike as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    188usize as *const (),
    c"DoubleToStringWithRadix".as_ptr() as *const (),
    rt::word(Runtime_DoubleToStringWithRadix as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    189usize as *const (),
    c"FatalProcessOutOfMemoryInAllocateRaw".as_ptr() as *const (),
    rt::word(Runtime_FatalProcessOutOfMemoryInAllocateRaw as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    190usize as *const (),
    c"FatalProcessOutOfMemoryInvalidArrayLength".as_ptr() as *const (),
    rt::word(Runtime_FatalProcessOutOfMemoryInvalidArrayLength as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    191usize as *const (),
    c"FatalInvalidSize".as_ptr() as *const (),
    rt::word(Runtime_FatalInvalidSize as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    192usize as *const (),
    c"GetAndResetRuntimeCallStats".as_ptr() as *const (),
    rt::word(Runtime_GetAndResetRuntimeCallStats as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    193usize as *const (),
    c"GetAndResetTurboProfilingData".as_ptr() as *const (),
    rt::word(Runtime_GetAndResetTurboProfilingData as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    194usize as *const (),
    c"GetTemplateObject".as_ptr() as *const (),
    rt::word(Runtime_GetTemplateObject as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    195usize as *const (),
    c"IncrementUseCounter".as_ptr() as *const (),
    rt::word(Runtime_IncrementUseCounter as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    196usize as *const (),
    c"InvalidateStringWrapperToPrimitiveProtector".as_ptr() as *const (),
    rt::word(Runtime_InvalidateStringWrapperToPrimitiveProtector as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    197usize as *const (),
    c"BytecodeBudgetInterrupt_Ignition".as_ptr() as *const (),
    rt::word(Runtime_BytecodeBudgetInterrupt_Ignition as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    198usize as *const (),
    c"BytecodeBudgetInterruptWithStackCheck_Ignition".as_ptr() as *const (),
    rt::word(
        Runtime_BytecodeBudgetInterruptWithStackCheck_Ignition as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
    ),
    257usize as *const (),
    199usize as *const (),
    c"BytecodeBudgetInterrupt_Sparkplug".as_ptr() as *const (),
    rt::word(Runtime_BytecodeBudgetInterrupt_Sparkplug as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    200usize as *const (),
    c"BytecodeBudgetInterruptWithStackCheck_Sparkplug".as_ptr() as *const (),
    rt::word(
        Runtime_BytecodeBudgetInterruptWithStackCheck_Sparkplug as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
    ),
    257usize as *const (),
    201usize as *const (),
    c"BytecodeBudgetInterrupt_Maglev".as_ptr() as *const (),
    rt::word(Runtime_BytecodeBudgetInterrupt_Maglev as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    202usize as *const (),
    c"BytecodeBudgetLoopInterrupt_Maglev".as_ptr() as *const (),
    rt::word(Runtime_BytecodeBudgetLoopInterrupt_Maglev as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    203usize as *const (),
    c"NotifyContextCellStateWillChange".as_ptr() as *const (),
    rt::word(Runtime_NotifyContextCellStateWillChange as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    204usize as *const (),
    c"NewError".as_ptr() as *const (),
    rt::word(Runtime_NewError as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    205usize as *const (),
    c"NewReferenceError".as_ptr() as *const (),
    rt::word(Runtime_NewReferenceError as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    206usize as *const (),
    c"NewTypeError".as_ptr() as *const (),
    rt::word(Runtime_NewTypeError as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    207usize as *const (),
    c"OrdinaryHasInstance".as_ptr() as *const (),
    rt::word(Runtime_OrdinaryHasInstance as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    208usize as *const (),
    c"PropagateException".as_ptr() as *const (),
    rt::word(Runtime_PropagateException as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    209usize as *const (),
    c"ReportMessageFromMicrotask".as_ptr() as *const (),
    rt::word(Runtime_ReportMessageFromMicrotask as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    210usize as *const (),
    c"RunMicrotaskCallback".as_ptr() as *const (),
    rt::word(Runtime_RunMicrotaskCallback as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    211usize as *const (),
    c"PerformMicrotaskCheckpoint".as_ptr() as *const (),
    rt::word(Runtime_PerformMicrotaskCheckpoint as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    212usize as *const (),
    c"StackGuard".as_ptr() as *const (),
    rt::word(Runtime_StackGuard as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    213usize as *const (),
    c"HandleNoHeapWritesInterrupts".as_ptr() as *const (),
    rt::word(Runtime_HandleNoHeapWritesInterrupts as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    214usize as *const (),
    c"StackGuardWithGap".as_ptr() as *const (),
    rt::word(Runtime_StackGuardWithGap as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    215usize as *const (),
    c"TerminateExecution".as_ptr() as *const (),
    rt::word(Runtime_TerminateExecution as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    216usize as *const (),
    c"Typeof".as_ptr() as *const (),
    rt::word(Runtime_Typeof as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    217usize as *const (),
    c"UnwindAndFindExceptionHandler".as_ptr() as *const (),
    rt::word(Runtime_UnwindAndFindExceptionHandler as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    218usize as *const (),
    c"AddLhsIsStringConstantInternalize".as_ptr() as *const (),
    rt::word(Runtime_AddLhsIsStringConstantInternalize as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    219usize as *const (),
    c"AddRhsIsStringConstantInternalize".as_ptr() as *const (),
    rt::word(Runtime_AddRhsIsStringConstantInternalize as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    220usize as *const (),
    c"FormatList".as_ptr() as *const (),
    rt::word(Runtime_FormatList as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    221usize as *const (),
    c"FormatListToParts".as_ptr() as *const (),
    rt::word(Runtime_FormatListToParts as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    222usize as *const (),
    c"StringToLowerCaseIntl".as_ptr() as *const (),
    rt::word(Runtime_StringToLowerCaseIntl as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    223usize as *const (),
    c"StringToLocaleLowerCase".as_ptr() as *const (),
    rt::word(Runtime_StringToLocaleLowerCase as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    224usize as *const (),
    c"StringToUpperCaseIntl".as_ptr() as *const (),
    rt::word(Runtime_StringToUpperCaseIntl as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    225usize as *const (),
    c"CreateArrayLiteral".as_ptr() as *const (),
    rt::word(Runtime_CreateArrayLiteral as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    226usize as *const (),
    c"CreateObjectLiteral".as_ptr() as *const (),
    rt::word(Runtime_CreateObjectLiteral as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    227usize as *const (),
    c"SetPrototypeProperties".as_ptr() as *const (),
    rt::word(Runtime_SetPrototypeProperties as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    228usize as *const (),
    c"CreateRegExpLiteral".as_ptr() as *const (),
    rt::word(Runtime_CreateRegExpLiteral as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    229usize as *const (),
    c"DynamicImportCall".as_ptr() as *const (),
    rt::word(Runtime_DynamicImportCall as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    230usize as *const (),
    c"GetImportMetaObject".as_ptr() as *const (),
    rt::word(Runtime_GetImportMetaObject as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    231usize as *const (),
    c"GetModuleNamespace".as_ptr() as *const (),
    rt::word(Runtime_GetModuleNamespace as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    232usize as *const (),
    c"GetModuleNamespaceExport".as_ptr() as *const (),
    rt::word(Runtime_GetModuleNamespaceExport as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    233usize as *const (),
    c"ArrayBufferMaxByteLength".as_ptr() as *const (),
    rt::word(Runtime_ArrayBufferMaxByteLength as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    234usize as *const (),
    c"IsSmi".as_ptr() as *const (),
    rt::word(Runtime_IsSmi as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    235usize as *const (),
    c"MaxSmi".as_ptr() as *const (),
    rt::word(Runtime_MaxSmi as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    236usize as *const (),
    c"NumberToStringSlow".as_ptr() as *const (),
    rt::word(Runtime_NumberToStringSlow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    237usize as *const (),
    c"Float64ToStringSlow".as_ptr() as *const (),
    rt::word(Runtime_Float64ToStringSlow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    238usize as *const (),
    c"StringParseFloat".as_ptr() as *const (),
    rt::word(Runtime_StringParseFloat as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    239usize as *const (),
    c"StringParseInt".as_ptr() as *const (),
    rt::word(Runtime_StringParseInt as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    240usize as *const (),
    c"StringToNumber".as_ptr() as *const (),
    rt::word(Runtime_StringToNumber as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    241usize as *const (),
    c"AddAsyncDisposableValue".as_ptr() as *const (),
    rt::word(Runtime_AddAsyncDisposableValue as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    242usize as *const (),
    c"AddDictionaryProperty".as_ptr() as *const (),
    rt::word(Runtime_AddDictionaryProperty as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    243usize as *const (),
    c"AddDisposableValue".as_ptr() as *const (),
    rt::word(Runtime_AddDisposableValue as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    244usize as *const (),
    c"AddPrivateBrand".as_ptr() as *const (),
    rt::word(Runtime_AddPrivateBrand as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    245usize as *const (),
    c"AllocateHeapNumber".as_ptr() as *const (),
    rt::word(Runtime_AllocateHeapNumber as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    246usize as *const (),
    c"CompleteInobjectSlackTrackingForMap".as_ptr() as *const (),
    rt::word(Runtime_CompleteInobjectSlackTrackingForMap as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    247usize as *const (),
    c"CopyDataProperties".as_ptr() as *const (),
    rt::word(Runtime_CopyDataProperties as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    248usize as *const (),
    c"CopyDataPropertiesWithExcludedPropertiesOnStack".as_ptr() as *const (),
    rt::word(
        Runtime_CopyDataPropertiesWithExcludedPropertiesOnStack as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
    ),
    511usize as *const (),
    249usize as *const (),
    c"CreateDataProperty".as_ptr() as *const (),
    rt::word(Runtime_CreateDataProperty as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    250usize as *const (),
    c"CreateIterResultObject".as_ptr() as *const (),
    rt::word(Runtime_CreateIterResultObject as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    251usize as *const (),
    c"IterableToListWithInterceptor".as_ptr() as *const (),
    rt::word(Runtime_IterableToListWithInterceptor as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    252usize as *const (),
    c"CheckFastIterableToListPrototype".as_ptr() as *const (),
    rt::word(Runtime_CheckFastIterableToListPrototype as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    253usize as *const (),
    c"CreatePrivateAccessors".as_ptr() as *const (),
    rt::word(Runtime_CreatePrivateAccessors as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    254usize as *const (),
    c"DefineAccessorPropertyUnchecked".as_ptr() as *const (),
    rt::word(Runtime_DefineAccessorPropertyUnchecked as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    261usize as *const (),
    255usize as *const (),
    c"DefineKeyedOwnPropertyInLiteral".as_ptr() as *const (),
    rt::word(Runtime_DefineKeyedOwnPropertyInLiteral as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    262usize as *const (),
    256usize as *const (),
    c"DefineGetterPropertyUnchecked".as_ptr() as *const (),
    rt::word(Runtime_DefineGetterPropertyUnchecked as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    257usize as *const (),
    c"DefineSetterPropertyUnchecked".as_ptr() as *const (),
    rt::word(Runtime_DefineSetterPropertyUnchecked as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    258usize as *const (),
    c"DeleteProperty".as_ptr() as *const (),
    rt::word(Runtime_DeleteProperty as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    259usize as *const (),
    c"DisposeDisposableStack".as_ptr() as *const (),
    rt::word(Runtime_DisposeDisposableStack as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    261usize as *const (),
    260usize as *const (),
    c"GeneratorYieldResult".as_ptr() as *const (),
    rt::word(Runtime_GeneratorYieldResult as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    261usize as *const (),
    c"GetDerivedMap".as_ptr() as *const (),
    rt::word(Runtime_GetDerivedMap as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    262usize as *const (),
    c"GetFunctionName".as_ptr() as *const (),
    rt::word(Runtime_GetFunctionName as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    263usize as *const (),
    c"GetOwnPropertyDescriptorObject".as_ptr() as *const (),
    rt::word(Runtime_GetOwnPropertyDescriptorObject as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    264usize as *const (),
    c"GetOwnPropertyKeys".as_ptr() as *const (),
    rt::word(Runtime_GetOwnPropertyKeys as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    265usize as *const (),
    c"GetPrivateMember".as_ptr() as *const (),
    rt::word(Runtime_GetPrivateMember as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    266usize as *const (),
    c"GetProperty".as_ptr() as *const (),
    rt::word(Runtime_GetProperty as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    267usize as *const (),
    c"HandleExceptionsInDisposeDisposableStack".as_ptr() as *const (),
    rt::word(Runtime_HandleExceptionsInDisposeDisposableStack as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    268usize as *const (),
    c"HasFastPackedElements".as_ptr() as *const (),
    rt::word(Runtime_HasFastPackedElements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    269usize as *const (),
    c"HasInPrototypeChain".as_ptr() as *const (),
    rt::word(Runtime_HasInPrototypeChain as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    270usize as *const (),
    c"HasPrivateMember".as_ptr() as *const (),
    rt::word(Runtime_HasPrivateMember as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    271usize as *const (),
    c"HasProperty".as_ptr() as *const (),
    rt::word(Runtime_HasProperty as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    272usize as *const (),
    c"InitializeDisposableStack".as_ptr() as *const (),
    rt::word(Runtime_InitializeDisposableStack as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    273usize as *const (),
    c"InternalSetPrototype".as_ptr() as *const (),
    rt::word(Runtime_InternalSetPrototype as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    274usize as *const (),
    c"IsJSReceiver".as_ptr() as *const (),
    rt::word(Runtime_IsJSReceiver as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    275usize as *const (),
    c"JSReceiverPreventExtensionsDontThrow".as_ptr() as *const (),
    rt::word(Runtime_JSReceiverPreventExtensionsDontThrow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    276usize as *const (),
    c"JSReceiverPreventExtensionsThrow".as_ptr() as *const (),
    rt::word(Runtime_JSReceiverPreventExtensionsThrow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    277usize as *const (),
    c"JSReceiverGetPrototypeOf".as_ptr() as *const (),
    rt::word(Runtime_JSReceiverGetPrototypeOf as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    278usize as *const (),
    c"JSReceiverSetPrototypeOfDontThrow".as_ptr() as *const (),
    rt::word(Runtime_JSReceiverSetPrototypeOfDontThrow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    279usize as *const (),
    c"JSReceiverSetPrototypeOfThrow".as_ptr() as *const (),
    rt::word(Runtime_JSReceiverSetPrototypeOfThrow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    280usize as *const (),
    c"LoadPrivateGetter".as_ptr() as *const (),
    rt::word(Runtime_LoadPrivateGetter as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    281usize as *const (),
    c"LoadPrivateSetter".as_ptr() as *const (),
    rt::word(Runtime_LoadPrivateSetter as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    282usize as *const (),
    c"NewObject".as_ptr() as *const (),
    rt::word(Runtime_NewObject as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    283usize as *const (),
    c"ObjectCreate".as_ptr() as *const (),
    rt::word(Runtime_ObjectCreate as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    284usize as *const (),
    c"ObjectEntries".as_ptr() as *const (),
    rt::word(Runtime_ObjectEntries as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    285usize as *const (),
    c"ObjectEntriesSkipFastPath".as_ptr() as *const (),
    rt::word(Runtime_ObjectEntriesSkipFastPath as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    286usize as *const (),
    c"ObjectGetOwnPropertyNames".as_ptr() as *const (),
    rt::word(Runtime_ObjectGetOwnPropertyNames as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    287usize as *const (),
    c"ObjectGetOwnPropertyNamesTryFast".as_ptr() as *const (),
    rt::word(Runtime_ObjectGetOwnPropertyNamesTryFast as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    288usize as *const (),
    c"ObjectHasOwnProperty".as_ptr() as *const (),
    rt::word(Runtime_ObjectHasOwnProperty as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    289usize as *const (),
    c"HasOwnConstDataProperty".as_ptr() as *const (),
    rt::word(Runtime_HasOwnConstDataProperty as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    290usize as *const (),
    c"ObjectIsExtensible".as_ptr() as *const (),
    rt::word(Runtime_ObjectIsExtensible as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    291usize as *const (),
    c"ObjectKeys".as_ptr() as *const (),
    rt::word(Runtime_ObjectKeys as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    292usize as *const (),
    c"ObjectValues".as_ptr() as *const (),
    rt::word(Runtime_ObjectValues as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    293usize as *const (),
    c"ObjectValuesSkipFastPath".as_ptr() as *const (),
    rt::word(Runtime_ObjectValuesSkipFastPath as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    294usize as *const (),
    c"OptimizeObjectForAddingMultipleProperties".as_ptr() as *const (),
    rt::word(Runtime_OptimizeObjectForAddingMultipleProperties as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    295usize as *const (),
    c"SetDataProperties".as_ptr() as *const (),
    rt::word(Runtime_SetDataProperties as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    296usize as *const (),
    c"SetFunctionName".as_ptr() as *const (),
    rt::word(Runtime_SetFunctionName as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    297usize as *const (),
    c"SetKeyedProperty".as_ptr() as *const (),
    rt::word(Runtime_SetKeyedProperty as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    298usize as *const (),
    c"DefineObjectOwnProperty".as_ptr() as *const (),
    rt::word(Runtime_DefineObjectOwnProperty as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    299usize as *const (),
    c"SetNamedProperty".as_ptr() as *const (),
    rt::word(Runtime_SetNamedProperty as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    300usize as *const (),
    c"SetOwnPropertyIgnoreAttributes".as_ptr() as *const (),
    rt::word(Runtime_SetOwnPropertyIgnoreAttributes as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    301usize as *const (),
    c"ShrinkNameDictionary".as_ptr() as *const (),
    rt::word(Runtime_ShrinkNameDictionary as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    302usize as *const (),
    c"ShrinkSwissNameDictionary".as_ptr() as *const (),
    rt::word(Runtime_ShrinkSwissNameDictionary as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    303usize as *const (),
    c"ToFastProperties".as_ptr() as *const (),
    rt::word(Runtime_ToFastProperties as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    304usize as *const (),
    c"ToLength".as_ptr() as *const (),
    rt::word(Runtime_ToLength as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    305usize as *const (),
    c"ToName".as_ptr() as *const (),
    rt::word(Runtime_ToName as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    306usize as *const (),
    c"ToNumber".as_ptr() as *const (),
    rt::word(Runtime_ToNumber as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    307usize as *const (),
    c"ToNumeric".as_ptr() as *const (),
    rt::word(Runtime_ToNumeric as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    308usize as *const (),
    c"ToObject".as_ptr() as *const (),
    rt::word(Runtime_ToObject as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    309usize as *const (),
    c"ToString".as_ptr() as *const (),
    rt::word(Runtime_ToString as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    310usize as *const (),
    c"TryMigrateInstance".as_ptr() as *const (),
    rt::word(Runtime_TryMigrateInstance as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    311usize as *const (),
    c"TryMigrateInstanceAndMarkMapAsMigrationTarget".as_ptr() as *const (),
    rt::word(
        Runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
    ),
    257usize as *const (),
    312usize as *const (),
    c"SetPrivateMember".as_ptr() as *const (),
    rt::word(Runtime_SetPrivateMember as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    313usize as *const (),
    c"SwissTableAdd".as_ptr() as *const (),
    rt::word(Runtime_SwissTableAdd as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    314usize as *const (),
    c"SwissTableAllocate".as_ptr() as *const (),
    rt::word(Runtime_SwissTableAllocate as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    315usize as *const (),
    c"SwissTableDelete".as_ptr() as *const (),
    rt::word(Runtime_SwissTableDelete as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    316usize as *const (),
    c"SwissTableDetailsAt".as_ptr() as *const (),
    rt::word(Runtime_SwissTableDetailsAt as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    317usize as *const (),
    c"SwissTableElementsCount".as_ptr() as *const (),
    rt::word(Runtime_SwissTableElementsCount as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    318usize as *const (),
    c"SwissTableEquals".as_ptr() as *const (),
    rt::word(Runtime_SwissTableEquals as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    319usize as *const (),
    c"SwissTableFindEntry".as_ptr() as *const (),
    rt::word(Runtime_SwissTableFindEntry as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    320usize as *const (),
    c"SwissTableUpdate".as_ptr() as *const (),
    rt::word(Runtime_SwissTableUpdate as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    321usize as *const (),
    c"SwissTableValueAt".as_ptr() as *const (),
    rt::word(Runtime_SwissTableValueAt as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    322usize as *const (),
    c"SwissTableKeyAt".as_ptr() as *const (),
    rt::word(Runtime_SwissTableKeyAt as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    323usize as *const (),
    c"Add".as_ptr() as *const (),
    rt::word(Runtime_Add as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    324usize as *const (),
    c"Equal".as_ptr() as *const (),
    rt::word(Runtime_Equal as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    325usize as *const (),
    c"GreaterThan".as_ptr() as *const (),
    rt::word(Runtime_GreaterThan as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    326usize as *const (),
    c"GreaterThanOrEqual".as_ptr() as *const (),
    rt::word(Runtime_GreaterThanOrEqual as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    327usize as *const (),
    c"LessThan".as_ptr() as *const (),
    rt::word(Runtime_LessThan as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    328usize as *const (),
    c"LessThanOrEqual".as_ptr() as *const (),
    rt::word(Runtime_LessThanOrEqual as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    329usize as *const (),
    c"NotEqual".as_ptr() as *const (),
    rt::word(Runtime_NotEqual as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    330usize as *const (),
    c"StrictEqual".as_ptr() as *const (),
    rt::word(Runtime_StrictEqual as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    331usize as *const (),
    c"StrictNotEqual".as_ptr() as *const (),
    rt::word(Runtime_StrictNotEqual as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    332usize as *const (),
    c"ReferenceEqual".as_ptr() as *const (),
    rt::word(Runtime_ReferenceEqual as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    333usize as *const (),
    c"EnqueueMicrotask".as_ptr() as *const (),
    rt::word(Runtime_EnqueueMicrotask as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    334usize as *const (),
    c"PromiseHookAfter".as_ptr() as *const (),
    rt::word(Runtime_PromiseHookAfter as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    335usize as *const (),
    c"PromiseHookBefore".as_ptr() as *const (),
    rt::word(Runtime_PromiseHookBefore as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    336usize as *const (),
    c"PromiseHookInit".as_ptr() as *const (),
    rt::word(Runtime_PromiseHookInit as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    337usize as *const (),
    c"PromiseRejectEventFromStack".as_ptr() as *const (),
    rt::word(Runtime_PromiseRejectEventFromStack as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    338usize as *const (),
    c"PromiseRevokeReject".as_ptr() as *const (),
    rt::word(Runtime_PromiseRevokeReject as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    339usize as *const (),
    c"RejectPromise".as_ptr() as *const (),
    rt::word(Runtime_RejectPromise as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    340usize as *const (),
    c"ResolvePromise".as_ptr() as *const (),
    rt::word(Runtime_ResolvePromise as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    341usize as *const (),
    c"ConstructSuppressedError".as_ptr() as *const (),
    rt::word(Runtime_ConstructSuppressedError as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    342usize as *const (),
    c"ConstructAggregateErrorHelper".as_ptr() as *const (),
    rt::word(Runtime_ConstructAggregateErrorHelper as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    343usize as *const (),
    c"ConstructInternalAggregateErrorHelper".as_ptr() as *const (),
    rt::word(Runtime_ConstructInternalAggregateErrorHelper as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    344usize as *const (),
    c"CheckProxyGetSetTrapResult".as_ptr() as *const (),
    rt::word(Runtime_CheckProxyGetSetTrapResult as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    345usize as *const (),
    c"CheckProxyHasTrapResult".as_ptr() as *const (),
    rt::word(Runtime_CheckProxyHasTrapResult as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    346usize as *const (),
    c"CheckProxyDeleteTrapResult".as_ptr() as *const (),
    rt::word(Runtime_CheckProxyDeleteTrapResult as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    347usize as *const (),
    c"GetPropertyWithReceiver".as_ptr() as *const (),
    rt::word(Runtime_GetPropertyWithReceiver as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    348usize as *const (),
    c"IsJSProxy".as_ptr() as *const (),
    rt::word(Runtime_IsJSProxy as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    349usize as *const (),
    c"JSProxyGetHandler".as_ptr() as *const (),
    rt::word(Runtime_JSProxyGetHandler as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    350usize as *const (),
    c"JSProxyGetTarget".as_ptr() as *const (),
    rt::word(Runtime_JSProxyGetTarget as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    351usize as *const (),
    c"SetPropertyWithReceiver".as_ptr() as *const (),
    rt::word(Runtime_SetPropertyWithReceiver as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    352usize as *const (),
    c"RegExpBuildIndices".as_ptr() as *const (),
    rt::word(Runtime_RegExpBuildIndices as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    353usize as *const (),
    c"RegExpGrowRegExpMatchInfo".as_ptr() as *const (),
    rt::word(Runtime_RegExpGrowRegExpMatchInfo as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    354usize as *const (),
    c"RegExpExecMultiple".as_ptr() as *const (),
    rt::word(Runtime_RegExpExecMultiple as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    355usize as *const (),
    c"RegExpInitializeAndCompile".as_ptr() as *const (),
    rt::word(Runtime_RegExpInitializeAndCompile as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    356usize as *const (),
    c"RegExpMatchGlobalAtom".as_ptr() as *const (),
    rt::word(Runtime_RegExpMatchGlobalAtom as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    357usize as *const (),
    c"RegExpReplaceRT".as_ptr() as *const (),
    rt::word(Runtime_RegExpReplaceRT as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    358usize as *const (),
    c"RegExpSplit".as_ptr() as *const (),
    rt::word(Runtime_RegExpSplit as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    359usize as *const (),
    c"RegExpStringFromFlags".as_ptr() as *const (),
    rt::word(Runtime_RegExpStringFromFlags as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    360usize as *const (),
    c"StringReplaceNonGlobalRegExpWithFunction".as_ptr() as *const (),
    rt::word(Runtime_StringReplaceNonGlobalRegExpWithFunction as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    361usize as *const (),
    c"StringSplit".as_ptr() as *const (),
    rt::word(Runtime_StringSplit as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    362usize as *const (),
    c"RegExpExec".as_ptr() as *const (),
    rt::word(Runtime_RegExpExec as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    363usize as *const (),
    c"RegExpExperimentalOneshotExec".as_ptr() as *const (),
    rt::word(Runtime_RegExpExperimentalOneshotExec as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    364usize as *const (),
    c"ThrowConstAssignError".as_ptr() as *const (),
    rt::word(Runtime_ThrowConstAssignError as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    365usize as *const (),
    c"ThrowUsingAssignError".as_ptr() as *const (),
    rt::word(Runtime_ThrowUsingAssignError as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    366usize as *const (),
    c"ThrowAwaitUsingAssignError".as_ptr() as *const (),
    rt::word(Runtime_ThrowAwaitUsingAssignError as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    367usize as *const (),
    c"DeclareEvalFunction".as_ptr() as *const (),
    rt::word(Runtime_DeclareEvalFunction as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    368usize as *const (),
    c"DeclareEvalVar".as_ptr() as *const (),
    rt::word(Runtime_DeclareEvalVar as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    369usize as *const (),
    c"DeclareGlobals".as_ptr() as *const (),
    rt::word(Runtime_DeclareGlobals as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    370usize as *const (),
    c"DeclareModuleExports".as_ptr() as *const (),
    rt::word(Runtime_DeclareModuleExports as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    371usize as *const (),
    c"DeleteLookupSlot".as_ptr() as *const (),
    rt::word(Runtime_DeleteLookupSlot as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    372usize as *const (),
    c"LoadLookupSlot".as_ptr() as *const (),
    rt::word(Runtime_LoadLookupSlot as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    373usize as *const (),
    c"LoadLookupSlotInsideTypeof".as_ptr() as *const (),
    rt::word(Runtime_LoadLookupSlotInsideTypeof as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    374usize as *const (),
    c"LoadLookupSlotForCall_Baseline".as_ptr() as *const (),
    rt::word(Runtime_LoadLookupSlotForCall_Baseline as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    375usize as *const (),
    c"NewClosure".as_ptr() as *const (),
    rt::word(Runtime_NewClosure as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    376usize as *const (),
    c"NewFunctionContext".as_ptr() as *const (),
    rt::word(Runtime_NewFunctionContext as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    377usize as *const (),
    c"NewRestParameter".as_ptr() as *const (),
    rt::word(Runtime_NewRestParameter as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    378usize as *const (),
    c"NewSloppyArguments".as_ptr() as *const (),
    rt::word(Runtime_NewSloppyArguments as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    379usize as *const (),
    c"NewStrictArguments".as_ptr() as *const (),
    rt::word(Runtime_NewStrictArguments as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    380usize as *const (),
    c"PushBlockContext".as_ptr() as *const (),
    rt::word(Runtime_PushBlockContext as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    381usize as *const (),
    c"PushCatchContext".as_ptr() as *const (),
    rt::word(Runtime_PushCatchContext as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    382usize as *const (),
    c"PushWithContext".as_ptr() as *const (),
    rt::word(Runtime_PushWithContext as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    383usize as *const (),
    c"StoreGlobalNoHoleCheckForReplLetOrConst".as_ptr() as *const (),
    rt::word(Runtime_StoreGlobalNoHoleCheckForReplLetOrConst as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    384usize as *const (),
    c"StoreLookupSlot_Sloppy".as_ptr() as *const (),
    rt::word(Runtime_StoreLookupSlot_Sloppy as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    385usize as *const (),
    c"StoreLookupSlot_SloppyHoisting".as_ptr() as *const (),
    rt::word(Runtime_StoreLookupSlot_SloppyHoisting as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    386usize as *const (),
    c"StoreLookupSlot_Strict".as_ptr() as *const (),
    rt::word(Runtime_StoreLookupSlot_Strict as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    387usize as *const (),
    c"ShadowRealmWrappedFunctionCreate".as_ptr() as *const (),
    rt::word(Runtime_ShadowRealmWrappedFunctionCreate as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    388usize as *const (),
    c"ShadowRealmImportValue".as_ptr() as *const (),
    rt::word(Runtime_ShadowRealmImportValue as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    389usize as *const (),
    c"ShadowRealmThrow".as_ptr() as *const (),
    rt::word(Runtime_ShadowRealmThrow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    390usize as *const (),
    c"FlattenString".as_ptr() as *const (),
    rt::word(Runtime_FlattenString as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    391usize as *const (),
    c"GetSubstitution".as_ptr() as *const (),
    rt::word(Runtime_GetSubstitution as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    261usize as *const (),
    392usize as *const (),
    c"InternalizeString".as_ptr() as *const (),
    rt::word(Runtime_InternalizeString as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    393usize as *const (),
    c"StringAdd".as_ptr() as *const (),
    rt::word(Runtime_StringAdd as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    394usize as *const (),
    c"StringAdd_LhsIsStringConstant_Internalize".as_ptr() as *const (),
    rt::word(Runtime_StringAdd_LhsIsStringConstant_Internalize as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    395usize as *const (),
    c"StringAdd_RhsIsStringConstant_Internalize".as_ptr() as *const (),
    rt::word(Runtime_StringAdd_RhsIsStringConstant_Internalize as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    396usize as *const (),
    c"StringBuilderConcat".as_ptr() as *const (),
    rt::word(Runtime_StringBuilderConcat as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    397usize as *const (),
    c"StringCharCodeAt".as_ptr() as *const (),
    rt::word(Runtime_StringCharCodeAt as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    398usize as *const (),
    c"StringCodePointAt".as_ptr() as *const (),
    rt::word(Runtime_StringCodePointAt as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    399usize as *const (),
    c"StringCompare".as_ptr() as *const (),
    rt::word(Runtime_StringCompare as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    400usize as *const (),
    c"StringEqual".as_ptr() as *const (),
    rt::word(Runtime_StringEqual as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    401usize as *const (),
    c"StringEscapeQuotes".as_ptr() as *const (),
    rt::word(Runtime_StringEscapeQuotes as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    402usize as *const (),
    c"StringGreaterThan".as_ptr() as *const (),
    rt::word(Runtime_StringGreaterThan as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    403usize as *const (),
    c"StringGreaterThanOrEqual".as_ptr() as *const (),
    rt::word(Runtime_StringGreaterThanOrEqual as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    404usize as *const (),
    c"StringIsWellFormed".as_ptr() as *const (),
    rt::word(Runtime_StringIsWellFormed as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    405usize as *const (),
    c"StringLastIndexOf".as_ptr() as *const (),
    rt::word(Runtime_StringLastIndexOf as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    406usize as *const (),
    c"StringLessThan".as_ptr() as *const (),
    rt::word(Runtime_StringLessThan as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    407usize as *const (),
    c"StringLessThanOrEqual".as_ptr() as *const (),
    rt::word(Runtime_StringLessThanOrEqual as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    408usize as *const (),
    c"StringMaxLength".as_ptr() as *const (),
    rt::word(Runtime_StringMaxLength as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    409usize as *const (),
    c"StringReplaceOneCharWithString".as_ptr() as *const (),
    rt::word(Runtime_StringReplaceOneCharWithString as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    410usize as *const (),
    c"StringSubstring".as_ptr() as *const (),
    rt::word(Runtime_StringSubstring as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    411usize as *const (),
    c"StringToArray".as_ptr() as *const (),
    rt::word(Runtime_StringToArray as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    412usize as *const (),
    c"StringToWellFormed".as_ptr() as *const (),
    rt::word(Runtime_StringToWellFormed as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    413usize as *const (),
    c"CreatePrivateNameSymbol".as_ptr() as *const (),
    rt::word(Runtime_CreatePrivateNameSymbol as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    414usize as *const (),
    c"CreatePrivateBrandSymbol".as_ptr() as *const (),
    rt::word(Runtime_CreatePrivateBrandSymbol as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    415usize as *const (),
    c"CreatePrivateSymbol".as_ptr() as *const (),
    rt::word(Runtime_CreatePrivateSymbol as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    416usize as *const (),
    c"SymbolDescriptiveString".as_ptr() as *const (),
    rt::word(Runtime_SymbolDescriptiveString as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    417usize as *const (),
    c"SymbolIsPrivate".as_ptr() as *const (),
    rt::word(Runtime_SymbolIsPrivate as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    418usize as *const (),
    c"Abort".as_ptr() as *const (),
    rt::word(Runtime_Abort as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    419usize as *const (),
    c"AbortCSADcheck".as_ptr() as *const (),
    rt::word(Runtime_AbortCSADcheck as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    420usize as *const (),
    c"AbortJS".as_ptr() as *const (),
    rt::word(Runtime_AbortJS as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    421usize as *const (),
    c"ActiveTierIsIgnition".as_ptr() as *const (),
    rt::word(Runtime_ActiveTierIsIgnition as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    422usize as *const (),
    c"ActiveTierIsSparkplug".as_ptr() as *const (),
    rt::word(Runtime_ActiveTierIsSparkplug as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    423usize as *const (),
    c"ActiveTierIsMaglev".as_ptr() as *const (),
    rt::word(Runtime_ActiveTierIsMaglev as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    424usize as *const (),
    c"ActiveTierIsTurbofan".as_ptr() as *const (),
    rt::word(Runtime_ActiveTierIsTurbofan as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    425usize as *const (),
    c"AllocateHeapNumberWithValue".as_ptr() as *const (),
    rt::word(Runtime_AllocateHeapNumberWithValue as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    426usize as *const (),
    c"ArrayBufferDetachForceWasm".as_ptr() as *const (),
    rt::word(Runtime_ArrayBufferDetachForceWasm as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    427usize as *const (),
    c"ArrayIteratorProtector".as_ptr() as *const (),
    rt::word(Runtime_ArrayIteratorProtector as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    428usize as *const (),
    c"ArraySpeciesProtector".as_ptr() as *const (),
    rt::word(Runtime_ArraySpeciesProtector as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    429usize as *const (),
    c"AssertNotPeeled".as_ptr() as *const (),
    rt::word(Runtime_AssertNotPeeled as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    430usize as *const (),
    c"AssertPeeled".as_ptr() as *const (),
    rt::word(Runtime_AssertPeeled as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    431usize as *const (),
    c"BaselineOsr".as_ptr() as *const (),
    rt::word(Runtime_BaselineOsr as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    432usize as *const (),
    c"BenchMaglev".as_ptr() as *const (),
    rt::word(Runtime_BenchMaglev as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    433usize as *const (),
    c"BenchTurbofan".as_ptr() as *const (),
    rt::word(Runtime_BenchTurbofan as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    434usize as *const (),
    c"BigIntMaxBits".as_ptr() as *const (),
    rt::word(Runtime_BigIntMaxBits as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    435usize as *const (),
    c"BlockAt".as_ptr() as *const (),
    rt::word(Runtime_BlockAt as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    436usize as *const (),
    c"VerifyGetJSBuiltinState".as_ptr() as *const (),
    rt::word(Runtime_VerifyGetJSBuiltinState as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    437usize as *const (),
    c"ClearFunctionFeedback".as_ptr() as *const (),
    rt::word(Runtime_ClearFunctionFeedback as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    438usize as *const (),
    c"ClearMegamorphicStubCache".as_ptr() as *const (),
    rt::word(Runtime_ClearMegamorphicStubCache as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    439usize as *const (),
    c"CompileBaseline".as_ptr() as *const (),
    rt::word(Runtime_CompileBaseline as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    440usize as *const (),
    c"CompleteInobjectSlackTracking".as_ptr() as *const (),
    rt::word(Runtime_CompleteInobjectSlackTracking as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    441usize as *const (),
    c"ConstructConsString".as_ptr() as *const (),
    rt::word(Runtime_ConstructConsString as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    442usize as *const (),
    c"ConstructDouble".as_ptr() as *const (),
    rt::word(Runtime_ConstructDouble as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    443usize as *const (),
    c"ConstructInternalizedString".as_ptr() as *const (),
    rt::word(Runtime_ConstructInternalizedString as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    444usize as *const (),
    c"ConstructSlicedString".as_ptr() as *const (),
    rt::word(Runtime_ConstructSlicedString as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    445usize as *const (),
    c"ConstructThinString".as_ptr() as *const (),
    rt::word(Runtime_ConstructThinString as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    446usize as *const (),
    c"ConsumeCodeCache".as_ptr() as *const (),
    rt::word(Runtime_ConsumeCodeCache as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    447usize as *const (),
    c"CurrentFrameIsTurbofan".as_ptr() as *const (),
    rt::word(Runtime_CurrentFrameIsTurbofan as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    448usize as *const (),
    c"DebugPrint".as_ptr() as *const (),
    rt::word(Runtime_DebugPrint as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    449usize as *const (),
    c"DebugPrintCppHeapPointerTable".as_ptr() as *const (),
    rt::word(Runtime_DebugPrintCppHeapPointerTable as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    450usize as *const (),
    c"DebugPrintCppHeapPointerTableFilterTag".as_ptr() as *const (),
    rt::word(Runtime_DebugPrintCppHeapPointerTableFilterTag as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    451usize as *const (),
    c"DebugPrintExternalPointerTable".as_ptr() as *const (),
    rt::word(Runtime_DebugPrintExternalPointerTable as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    452usize as *const (),
    c"DebugPrintExternalPointerTableFilterTag".as_ptr() as *const (),
    rt::word(Runtime_DebugPrintExternalPointerTableFilterTag as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    453usize as *const (),
    c"DebugPrintGeneric".as_ptr() as *const (),
    rt::word(Runtime_DebugPrintGeneric as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    454usize as *const (),
    c"DebugPrintFloat".as_ptr() as *const (),
    rt::word(Runtime_DebugPrintFloat as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    261usize as *const (),
    455usize as *const (),
    c"DebugPrintPtr".as_ptr() as *const (),
    rt::word(Runtime_DebugPrintPtr as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    456usize as *const (),
    c"DebugPrintWord".as_ptr() as *const (),
    rt::word(Runtime_DebugPrintWord as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    261usize as *const (),
    457usize as *const (),
    c"DebugTrace".as_ptr() as *const (),
    rt::word(Runtime_DebugTrace as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    458usize as *const (),
    c"DebugTraceMinimal".as_ptr() as *const (),
    rt::word(Runtime_DebugTraceMinimal as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    459usize as *const (),
    c"DeoptimizeFunction".as_ptr() as *const (),
    rt::word(Runtime_DeoptimizeFunction as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    460usize as *const (),
    c"DisableEagerInlining".as_ptr() as *const (),
    rt::word(Runtime_DisableEagerInlining as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    461usize as *const (),
    c"DisableOptimizationFinalization".as_ptr() as *const (),
    rt::word(Runtime_DisableOptimizationFinalization as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    462usize as *const (),
    c"DisallowCodegenFromStrings".as_ptr() as *const (),
    rt::word(Runtime_DisallowCodegenFromStrings as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    463usize as *const (),
    c"DisassembleFunction".as_ptr() as *const (),
    rt::word(Runtime_DisassembleFunction as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    464usize as *const (),
    c"EnableCodeLoggingForTesting".as_ptr() as *const (),
    rt::word(Runtime_EnableCodeLoggingForTesting as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    465usize as *const (),
    c"EnsureFeedbackVectorForFunction".as_ptr() as *const (),
    rt::word(Runtime_EnsureFeedbackVectorForFunction as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    466usize as *const (),
    c"FinalizeOptimization".as_ptr() as *const (),
    rt::word(Runtime_FinalizeOptimization as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    467usize as *const (),
    c"ForceFlush".as_ptr() as *const (),
    rt::word(Runtime_ForceFlush as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    468usize as *const (),
    c"MajorGCForCompilerTesting".as_ptr() as *const (),
    rt::word(Runtime_MajorGCForCompilerTesting as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    469usize as *const (),
    c"GetAbstractModuleSource".as_ptr() as *const (),
    rt::word(Runtime_GetAbstractModuleSource as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    470usize as *const (),
    c"GetBytecode".as_ptr() as *const (),
    rt::word(Runtime_GetBytecode as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    471usize as *const (),
    c"ExhaustInterruptBudget".as_ptr() as *const (),
    rt::word(Runtime_ExhaustInterruptBudget as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    472usize as *const (),
    c"GetCallable".as_ptr() as *const (),
    rt::word(Runtime_GetCallable as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    473usize as *const (),
    c"GetCodeCache".as_ptr() as *const (),
    rt::word(Runtime_GetCodeCache as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    474usize as *const (),
    c"GetFeedback".as_ptr() as *const (),
    rt::word(Runtime_GetFeedback as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    475usize as *const (),
    c"GetFunctionForCurrentFrame".as_ptr() as *const (),
    rt::word(Runtime_GetFunctionForCurrentFrame as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    476usize as *const (),
    c"GetInitializerFunction".as_ptr() as *const (),
    rt::word(Runtime_GetInitializerFunction as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    477usize as *const (),
    c"GetOptimizationStatus".as_ptr() as *const (),
    rt::word(Runtime_GetOptimizationStatus as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    478usize as *const (),
    c"GetUndetectable".as_ptr() as *const (),
    rt::word(Runtime_GetUndetectable as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    479usize as *const (),
    c"GetWeakCollectionSize".as_ptr() as *const (),
    rt::word(Runtime_GetWeakCollectionSize as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    480usize as *const (),
    c"GlobalPrint".as_ptr() as *const (),
    rt::word(Runtime_GlobalPrint as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    481usize as *const (),
    c"HasCowElements".as_ptr() as *const (),
    rt::word(Runtime_HasCowElements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    482usize as *const (),
    c"HasDictionaryElements".as_ptr() as *const (),
    rt::word(Runtime_HasDictionaryElements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    483usize as *const (),
    c"HasDoubleElements".as_ptr() as *const (),
    rt::word(Runtime_HasDoubleElements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    484usize as *const (),
    c"HasElementsInALargeObjectSpace".as_ptr() as *const (),
    rt::word(Runtime_HasElementsInALargeObjectSpace as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    485usize as *const (),
    c"HasFastElements".as_ptr() as *const (),
    rt::word(Runtime_HasFastElements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    486usize as *const (),
    c"HasFastProperties".as_ptr() as *const (),
    rt::word(Runtime_HasFastProperties as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    487usize as *const (),
    c"HasFixedBigInt64Elements".as_ptr() as *const (),
    rt::word(Runtime_HasFixedBigInt64Elements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    488usize as *const (),
    c"HasFixedBigUint64Elements".as_ptr() as *const (),
    rt::word(Runtime_HasFixedBigUint64Elements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    489usize as *const (),
    c"HasFixedFloat16Elements".as_ptr() as *const (),
    rt::word(Runtime_HasFixedFloat16Elements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    490usize as *const (),
    c"HasFixedFloat32Elements".as_ptr() as *const (),
    rt::word(Runtime_HasFixedFloat32Elements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    491usize as *const (),
    c"HasFixedFloat64Elements".as_ptr() as *const (),
    rt::word(Runtime_HasFixedFloat64Elements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    492usize as *const (),
    c"HasFixedInt16Elements".as_ptr() as *const (),
    rt::word(Runtime_HasFixedInt16Elements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    493usize as *const (),
    c"HasFixedInt32Elements".as_ptr() as *const (),
    rt::word(Runtime_HasFixedInt32Elements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    494usize as *const (),
    c"HasFixedInt8Elements".as_ptr() as *const (),
    rt::word(Runtime_HasFixedInt8Elements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    495usize as *const (),
    c"HasFixedUint16Elements".as_ptr() as *const (),
    rt::word(Runtime_HasFixedUint16Elements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    496usize as *const (),
    c"HasFixedUint32Elements".as_ptr() as *const (),
    rt::word(Runtime_HasFixedUint32Elements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    497usize as *const (),
    c"HasFixedUint8ClampedElements".as_ptr() as *const (),
    rt::word(Runtime_HasFixedUint8ClampedElements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    498usize as *const (),
    c"HasFixedUint8Elements".as_ptr() as *const (),
    rt::word(Runtime_HasFixedUint8Elements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    499usize as *const (),
    c"HasHoleyElements".as_ptr() as *const (),
    rt::word(Runtime_HasHoleyElements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    500usize as *const (),
    c"HasObjectElements".as_ptr() as *const (),
    rt::word(Runtime_HasObjectElements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    501usize as *const (),
    c"HasPackedElements".as_ptr() as *const (),
    rt::word(Runtime_HasPackedElements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    502usize as *const (),
    c"HasSloppyArgumentsElements".as_ptr() as *const (),
    rt::word(Runtime_HasSloppyArgumentsElements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    503usize as *const (),
    c"HasSmiElements".as_ptr() as *const (),
    rt::word(Runtime_HasSmiElements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    504usize as *const (),
    c"HasSmiOrObjectElements".as_ptr() as *const (),
    rt::word(Runtime_HasSmiOrObjectElements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    505usize as *const (),
    c"HaveSameMap".as_ptr() as *const (),
    rt::word(Runtime_HaveSameMap as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    506usize as *const (),
    c"HeapObjectVerify".as_ptr() as *const (),
    rt::word(Runtime_HeapObjectVerify as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    507usize as *const (),
    c"ICsAreEnabled".as_ptr() as *const (),
    rt::word(Runtime_ICsAreEnabled as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    508usize as *const (),
    c"InLargeObjectSpace".as_ptr() as *const (),
    rt::word(Runtime_InLargeObjectSpace as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    509usize as *const (),
    c"InstallBytecode".as_ptr() as *const (),
    rt::word(Runtime_InstallBytecode as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    510usize as *const (),
    c"InYoungGeneration".as_ptr() as *const (),
    rt::word(Runtime_InYoungGeneration as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    511usize as *const (),
    c"Is64Bit".as_ptr() as *const (),
    rt::word(Runtime_Is64Bit as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    512usize as *const (),
    c"IsAtomicsWaitAllowed".as_ptr() as *const (),
    rt::word(Runtime_IsAtomicsWaitAllowed as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    513usize as *const (),
    c"IsBeingInterpreted".as_ptr() as *const (),
    rt::word(Runtime_IsBeingInterpreted as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    514usize as *const (),
    c"IsConcatSpreadableProtector".as_ptr() as *const (),
    rt::word(Runtime_IsConcatSpreadableProtector as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    515usize as *const (),
    c"IsConcurrentRecompilationSupported".as_ptr() as *const (),
    rt::word(Runtime_IsConcurrentRecompilationSupported as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    516usize as *const (),
    c"IsDictPropertyConstTrackingEnabled".as_ptr() as *const (),
    rt::word(Runtime_IsDictPropertyConstTrackingEnabled as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    517usize as *const (),
    c"IsEfficiencyModeEnabled".as_ptr() as *const (),
    rt::word(Runtime_IsEfficiencyModeEnabled as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    518usize as *const (),
    c"IsInPlaceInternalizableString".as_ptr() as *const (),
    rt::word(Runtime_IsInPlaceInternalizableString as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    519usize as *const (),
    c"IsInternalizedString".as_ptr() as *const (),
    rt::word(Runtime_IsInternalizedString as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    520usize as *const (),
    c"StringToCString".as_ptr() as *const (),
    rt::word(Runtime_StringToCString as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    521usize as *const (),
    c"StringUtf8Value".as_ptr() as *const (),
    rt::word(Runtime_StringUtf8Value as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    522usize as *const (),
    c"IsUndefinedDoubleEnabled".as_ptr() as *const (),
    rt::word(Runtime_IsUndefinedDoubleEnabled as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    523usize as *const (),
    c"IsMaglevEnabled".as_ptr() as *const (),
    rt::word(Runtime_IsMaglevEnabled as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    524usize as *const (),
    c"IsSameHeapObject".as_ptr() as *const (),
    rt::word(Runtime_IsSameHeapObject as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    525usize as *const (),
    c"IsSharedString".as_ptr() as *const (),
    rt::word(Runtime_IsSharedString as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    526usize as *const (),
    c"IsInWritableSharedSpace".as_ptr() as *const (),
    rt::word(Runtime_IsInWritableSharedSpace as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    527usize as *const (),
    c"IsSparkplugEnabled".as_ptr() as *const (),
    rt::word(Runtime_IsSparkplugEnabled as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    528usize as *const (),
    c"IsTurbofanEnabled".as_ptr() as *const (),
    rt::word(Runtime_IsTurbofanEnabled as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    529usize as *const (),
    c"IsWasmTieringPredictable".as_ptr() as *const (),
    rt::word(Runtime_IsWasmTieringPredictable as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    530usize as *const (),
    c"MapIteratorProtector".as_ptr() as *const (),
    rt::word(Runtime_MapIteratorProtector as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    531usize as *const (),
    c"NeverOptimizeFunction".as_ptr() as *const (),
    rt::word(Runtime_NeverOptimizeFunction as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    532usize as *const (),
    c"NewRegExpWithBacktrackLimit".as_ptr() as *const (),
    rt::word(Runtime_NewRegExpWithBacktrackLimit as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    533usize as *const (),
    c"NoElementsProtector".as_ptr() as *const (),
    rt::word(Runtime_NoElementsProtector as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    534usize as *const (),
    c"NotifyContextDisposed".as_ptr() as *const (),
    rt::word(Runtime_NotifyContextDisposed as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    535usize as *const (),
    c"SetPriorityBestEffort".as_ptr() as *const (),
    rt::word(Runtime_SetPriorityBestEffort as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    536usize as *const (),
    c"SetPriorityUserVisible".as_ptr() as *const (),
    rt::word(Runtime_SetPriorityUserVisible as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    537usize as *const (),
    c"SetPriorityUserBlocking".as_ptr() as *const (),
    rt::word(Runtime_SetPriorityUserBlocking as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    538usize as *const (),
    c"OptimizeMaglevOnNextCall".as_ptr() as *const (),
    rt::word(Runtime_OptimizeMaglevOnNextCall as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    539usize as *const (),
    c"OptimizeFunctionOnNextCall".as_ptr() as *const (),
    rt::word(Runtime_OptimizeFunctionOnNextCall as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    540usize as *const (),
    c"OptimizeOsr".as_ptr() as *const (),
    rt::word(Runtime_OptimizeOsr as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    541usize as *const (),
    c"PrepareFunctionForOptimization".as_ptr() as *const (),
    rt::word(Runtime_PrepareFunctionForOptimization as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    542usize as *const (),
    c"PrintWithNameForAssert".as_ptr() as *const (),
    rt::word(Runtime_PrintWithNameForAssert as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    543usize as *const (),
    c"PromiseSpeciesProtector".as_ptr() as *const (),
    rt::word(Runtime_PromiseSpeciesProtector as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    544usize as *const (),
    c"RegExpSpeciesProtector".as_ptr() as *const (),
    rt::word(Runtime_RegExpSpeciesProtector as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    545usize as *const (),
    c"RegexpHasBytecode".as_ptr() as *const (),
    rt::word(Runtime_RegexpHasBytecode as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    546usize as *const (),
    c"RegexpHasNativeCode".as_ptr() as *const (),
    rt::word(Runtime_RegexpHasNativeCode as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    547usize as *const (),
    c"RegexpIsUnmodified".as_ptr() as *const (),
    rt::word(Runtime_RegexpIsUnmodified as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    548usize as *const (),
    c"RegexpQuickCheckRejects".as_ptr() as *const (),
    rt::word(Runtime_RegexpQuickCheckRejects as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    549usize as *const (),
    c"RegexpTypeTag".as_ptr() as *const (),
    rt::word(Runtime_RegexpTypeTag as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    550usize as *const (),
    c"Resume".as_ptr() as *const (),
    rt::word(Runtime_Resume as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    551usize as *const (),
    c"RunningInSimulator".as_ptr() as *const (),
    rt::word(Runtime_RunningInSimulator as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    552usize as *const (),
    c"RuntimeEvaluateREPL".as_ptr() as *const (),
    rt::word(Runtime_RuntimeEvaluateREPL as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    553usize as *const (),
    c"ScheduleGCInStackCheck".as_ptr() as *const (),
    rt::word(Runtime_ScheduleGCInStackCheck as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    554usize as *const (),
    c"SerializeDeserializeNow".as_ptr() as *const (),
    rt::word(Runtime_SerializeDeserializeNow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    555usize as *const (),
    c"SetAllocationTimeout".as_ptr() as *const (),
    rt::word(Runtime_SetAllocationTimeout as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    556usize as *const (),
    c"SetDispatchTableGCInterval".as_ptr() as *const (),
    rt::word(Runtime_SetDispatchTableGCInterval as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    557usize as *const (),
    c"SetBatterySaverMode".as_ptr() as *const (),
    rt::word(Runtime_SetBatterySaverMode as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    558usize as *const (),
    c"SetForceSlowPath".as_ptr() as *const (),
    rt::word(Runtime_SetForceSlowPath as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    559usize as *const (),
    c"SetIteratorProtector".as_ptr() as *const (),
    rt::word(Runtime_SetIteratorProtector as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    560usize as *const (),
    c"SharedGC".as_ptr() as *const (),
    rt::word(Runtime_SharedGC as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    561usize as *const (),
    c"ShareObject".as_ptr() as *const (),
    rt::word(Runtime_ShareObject as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    562usize as *const (),
    c"SimulateNewspaceFull".as_ptr() as *const (),
    rt::word(Runtime_SimulateNewspaceFull as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    563usize as *const (),
    c"StringIsFlat".as_ptr() as *const (),
    rt::word(Runtime_StringIsFlat as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    564usize as *const (),
    c"StringIsOneByteRepresentation".as_ptr() as *const (),
    rt::word(Runtime_StringIsOneByteRepresentation as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    565usize as *const (),
    c"StringIteratorProtector".as_ptr() as *const (),
    rt::word(Runtime_StringIteratorProtector as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    566usize as *const (),
    c"StringWrapperToPrimitiveProtector".as_ptr() as *const (),
    rt::word(Runtime_StringWrapperToPrimitiveProtector as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    567usize as *const (),
    c"SystemBreak".as_ptr() as *const (),
    rt::word(Runtime_SystemBreak as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    568usize as *const (),
    c"TakeHeapSnapshot".as_ptr() as *const (),
    rt::word(Runtime_TakeHeapSnapshot as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    569usize as *const (),
    c"TraceEnter".as_ptr() as *const (),
    rt::word(Runtime_TraceEnter as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    570usize as *const (),
    c"TraceExit".as_ptr() as *const (),
    rt::word(Runtime_TraceExit as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    571usize as *const (),
    c"TurbofanStaticAssert".as_ptr() as *const (),
    rt::word(Runtime_TurbofanStaticAssert as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    572usize as *const (),
    c"AssertEscapeAnalysisElided".as_ptr() as *const (),
    rt::word(Runtime_AssertEscapeAnalysisElided as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    573usize as *const (),
    c"TypedArraySpeciesProtector".as_ptr() as *const (),
    rt::word(Runtime_TypedArraySpeciesProtector as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    574usize as *const (),
    c"WaitForBackgroundOptimization".as_ptr() as *const (),
    rt::word(Runtime_WaitForBackgroundOptimization as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    575usize as *const (),
    c"WaitUntilBlocked".as_ptr() as *const (),
    rt::word(Runtime_WaitUntilBlocked as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    576usize as *const (),
    c"DeoptimizeNow".as_ptr() as *const (),
    rt::word(Runtime_DeoptimizeNow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    577usize as *const (),
    c"LeakHole".as_ptr() as *const (),
    rt::word(Runtime_LeakHole as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    578usize as *const (),
    c"GetHoleNaNLower".as_ptr() as *const (),
    rt::word(Runtime_GetHoleNaNLower as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    579usize as *const (),
    c"GetHoleNaNUpper".as_ptr() as *const (),
    rt::word(Runtime_GetHoleNaNUpper as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    580usize as *const (),
    c"GetHoleNaN".as_ptr() as *const (),
    rt::word(Runtime_GetHoleNaN as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    581usize as *const (),
    c"GetUndefinedNaN".as_ptr() as *const (),
    rt::word(Runtime_GetUndefinedNaN as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    582usize as *const (),
    c"ArrayBufferDetach".as_ptr() as *const (),
    rt::word(Runtime_ArrayBufferDetach as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    583usize as *const (),
    c"ArrayBufferSetDetachKey".as_ptr() as *const (),
    rt::word(Runtime_ArrayBufferSetDetachKey as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    584usize as *const (),
    c"GrowableSharedArrayBufferByteLength".as_ptr() as *const (),
    rt::word(Runtime_GrowableSharedArrayBufferByteLength as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    585usize as *const (),
    c"TypedArrayCopyElements".as_ptr() as *const (),
    rt::word(Runtime_TypedArrayCopyElements as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    586usize as *const (),
    c"TypedArrayGetBuffer".as_ptr() as *const (),
    rt::word(Runtime_TypedArrayGetBuffer as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    587usize as *const (),
    c"TypedArraySet".as_ptr() as *const (),
    rt::word(Runtime_TypedArraySet as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    588usize as *const (),
    c"TypedArraySortFast".as_ptr() as *const (),
    rt::word(Runtime_TypedArraySortFast as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    589usize as *const (),
    c"ThrowWasmJSPISuspendError".as_ptr() as *const (),
    rt::word(Runtime_ThrowWasmJSPISuspendError as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    590usize as *const (),
    c"ThrowWasmFXSuspendError".as_ptr() as *const (),
    rt::word(Runtime_ThrowWasmFXSuspendError as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    591usize as *const (),
    c"ThrowWasmError".as_ptr() as *const (),
    rt::word(Runtime_ThrowWasmError as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    592usize as *const (),
    c"ThrowWasmStackOverflow".as_ptr() as *const (),
    rt::word(Runtime_ThrowWasmStackOverflow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    593usize as *const (),
    c"WasmI32AtomicWait".as_ptr() as *const (),
    rt::word(Runtime_WasmI32AtomicWait as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    594usize as *const (),
    c"WasmI64AtomicWait".as_ptr() as *const (),
    rt::word(Runtime_WasmI64AtomicWait as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    261usize as *const (),
    595usize as *const (),
    c"WasmManagedObjectWait32".as_ptr() as *const (),
    rt::word(Runtime_WasmManagedObjectWait32 as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    261usize as *const (),
    596usize as *const (),
    c"WasmManagedObjectWait64".as_ptr() as *const (),
    rt::word(Runtime_WasmManagedObjectWait64 as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    261usize as *const (),
    597usize as *const (),
    c"WasmManagedObjectWaitRef".as_ptr() as *const (),
    rt::word(Runtime_WasmManagedObjectWaitRef as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    261usize as *const (),
    598usize as *const (),
    c"WasmWaitqueueNew".as_ptr() as *const (),
    rt::word(Runtime_WasmWaitqueueNew as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    599usize as *const (),
    c"WasmMemoryGrow".as_ptr() as *const (),
    rt::word(Runtime_WasmMemoryGrow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    600usize as *const (),
    c"WasmStackGuard".as_ptr() as *const (),
    rt::word(Runtime_WasmStackGuard as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    601usize as *const (),
    c"WasmStackGuardLoop".as_ptr() as *const (),
    rt::word(Runtime_WasmStackGuardLoop as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    602usize as *const (),
    c"WasmThrow".as_ptr() as *const (),
    rt::word(Runtime_WasmThrow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    603usize as *const (),
    c"WasmReThrow".as_ptr() as *const (),
    rt::word(Runtime_WasmReThrow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    604usize as *const (),
    c"WasmThrowJSTypeError".as_ptr() as *const (),
    rt::word(Runtime_WasmThrowJSTypeError as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    605usize as *const (),
    c"WasmThrowTypeError".as_ptr() as *const (),
    rt::word(Runtime_WasmThrowTypeError as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    606usize as *const (),
    c"WasmThrowRangeError".as_ptr() as *const (),
    rt::word(Runtime_WasmThrowRangeError as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    607usize as *const (),
    c"WasmThrowDataViewTypeError".as_ptr() as *const (),
    rt::word(Runtime_WasmThrowDataViewTypeError as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    608usize as *const (),
    c"WasmThrowDataViewDetachedError".as_ptr() as *const (),
    rt::word(Runtime_WasmThrowDataViewDetachedError as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    609usize as *const (),
    c"WasmRefFunc".as_ptr() as *const (),
    rt::word(Runtime_WasmRefFunc as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    610usize as *const (),
    c"WasmInternalFunctionCreateExternal".as_ptr() as *const (),
    rt::word(Runtime_WasmInternalFunctionCreateExternal as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    611usize as *const (),
    c"WasmFunctionTableGet".as_ptr() as *const (),
    rt::word(Runtime_WasmFunctionTableGet as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    612usize as *const (),
    c"WasmFunctionTableSet".as_ptr() as *const (),
    rt::word(Runtime_WasmFunctionTableSet as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    613usize as *const (),
    c"WasmTableInit".as_ptr() as *const (),
    rt::word(Runtime_WasmTableInit as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    262usize as *const (),
    614usize as *const (),
    c"WasmTableCopy".as_ptr() as *const (),
    rt::word(Runtime_WasmTableCopy as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    262usize as *const (),
    615usize as *const (),
    c"WasmTableGrow".as_ptr() as *const (),
    rt::word(Runtime_WasmTableGrow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    616usize as *const (),
    c"WasmTableFill".as_ptr() as *const (),
    rt::word(Runtime_WasmTableFill as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    261usize as *const (),
    617usize as *const (),
    c"WasmJSToWasmObject".as_ptr() as *const (),
    rt::word(Runtime_WasmJSToWasmObject as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    618usize as *const (),
    c"WasmWasmToJSObject".as_ptr() as *const (),
    rt::word(Runtime_WasmWasmToJSObject as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    619usize as *const (),
    c"WasmExternConvertAny".as_ptr() as *const (),
    rt::word(Runtime_WasmExternConvertAny as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    620usize as *const (),
    c"WasmCompileLazy".as_ptr() as *const (),
    rt::word(Runtime_WasmCompileLazy as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    621usize as *const (),
    c"WasmAllocateFeedbackVector".as_ptr() as *const (),
    rt::word(Runtime_WasmAllocateFeedbackVector as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    622usize as *const (),
    c"WasmLiftoffDeoptFinish".as_ptr() as *const (),
    rt::word(Runtime_WasmLiftoffDeoptFinish as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    623usize as *const (),
    c"TierUpJSToWasmWrapper".as_ptr() as *const (),
    rt::word(Runtime_TierUpJSToWasmWrapper as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    624usize as *const (),
    c"IsWasmExternalFunction".as_ptr() as *const (),
    rt::word(Runtime_IsWasmExternalFunction as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    625usize as *const (),
    c"TierUpWasmToJSWrapper".as_ptr() as *const (),
    rt::word(Runtime_TierUpWasmToJSWrapper as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    626usize as *const (),
    c"WasmTriggerTierUp".as_ptr() as *const (),
    rt::word(Runtime_WasmTriggerTierUp as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    627usize as *const (),
    c"WasmDebugBreak".as_ptr() as *const (),
    rt::word(Runtime_WasmDebugBreak as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    628usize as *const (),
    c"WasmAllocateDescriptorStruct".as_ptr() as *const (),
    rt::word(Runtime_WasmAllocateDescriptorStruct as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    629usize as *const (),
    c"WasmArrayCopy".as_ptr() as *const (),
    rt::word(Runtime_WasmArrayCopy as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    261usize as *const (),
    630usize as *const (),
    c"WasmArrayNewSegment".as_ptr() as *const (),
    rt::word(Runtime_WasmArrayNewSegment as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    262usize as *const (),
    631usize as *const (),
    c"WasmArrayInitSegment".as_ptr() as *const (),
    rt::word(Runtime_WasmArrayInitSegment as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    263usize as *const (),
    632usize as *const (),
    c"WasmAllocateSuspender".as_ptr() as *const (),
    rt::word(Runtime_WasmAllocateSuspender as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    633usize as *const (),
    c"WasmSuspended".as_ptr() as *const (),
    rt::word(Runtime_WasmSuspended as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    634usize as *const (),
    c"WasmAllocateContinuation".as_ptr() as *const (),
    rt::word(Runtime_WasmAllocateContinuation as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    635usize as *const (),
    c"ClearWasmSuspenderResumeField".as_ptr() as *const (),
    rt::word(Runtime_ClearWasmSuspenderResumeField as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    636usize as *const (),
    c"WasmCastToSpecialPrimitiveArray".as_ptr() as *const (),
    rt::word(Runtime_WasmCastToSpecialPrimitiveArray as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    637usize as *const (),
    c"WasmStringAdd_NoMapCheck_Shared".as_ptr() as *const (),
    rt::word(Runtime_WasmStringAdd_NoMapCheck_Shared as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    638usize as *const (),
    c"WasmStringNewSegmentWtf8".as_ptr() as *const (),
    rt::word(Runtime_WasmStringNewSegmentWtf8 as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    261usize as *const (),
    639usize as *const (),
    c"WasmStringNewWtf8".as_ptr() as *const (),
    rt::word(Runtime_WasmStringNewWtf8 as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    261usize as *const (),
    640usize as *const (),
    c"WasmStringNewWtf8Array".as_ptr() as *const (),
    rt::word(Runtime_WasmStringNewWtf8Array as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    641usize as *const (),
    c"WasmStringNewWtf16".as_ptr() as *const (),
    rt::word(Runtime_WasmStringNewWtf16 as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    261usize as *const (),
    642usize as *const (),
    c"WasmStringNewWtf16Array".as_ptr() as *const (),
    rt::word(Runtime_WasmStringNewWtf16Array as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    643usize as *const (),
    c"WasmStringConst".as_ptr() as *const (),
    rt::word(Runtime_WasmStringConst as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    644usize as *const (),
    c"WasmStringMeasureUtf8".as_ptr() as *const (),
    rt::word(Runtime_WasmStringMeasureUtf8 as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    645usize as *const (),
    c"WasmStringMeasureWtf8".as_ptr() as *const (),
    rt::word(Runtime_WasmStringMeasureWtf8 as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    646usize as *const (),
    c"WasmStringEncodeWtf8".as_ptr() as *const (),
    rt::word(Runtime_WasmStringEncodeWtf8 as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    261usize as *const (),
    647usize as *const (),
    c"WasmStringEncodeWtf16".as_ptr() as *const (),
    rt::word(Runtime_WasmStringEncodeWtf16 as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    262usize as *const (),
    648usize as *const (),
    c"WasmStringEncodeWtf8Array".as_ptr() as *const (),
    rt::word(Runtime_WasmStringEncodeWtf8Array as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    649usize as *const (),
    c"WasmStringToUtf8Array".as_ptr() as *const (),
    rt::word(Runtime_WasmStringToUtf8Array as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    650usize as *const (),
    c"WasmStringAsWtf8".as_ptr() as *const (),
    rt::word(Runtime_WasmStringAsWtf8 as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    651usize as *const (),
    c"WasmStringViewWtf8Encode".as_ptr() as *const (),
    rt::word(Runtime_WasmStringViewWtf8Encode as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    263usize as *const (),
    652usize as *const (),
    c"WasmStringViewWtf8Slice".as_ptr() as *const (),
    rt::word(Runtime_WasmStringViewWtf8Slice as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    653usize as *const (),
    c"WasmStringFromCodePoint".as_ptr() as *const (),
    rt::word(Runtime_WasmStringFromCodePoint as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    654usize as *const (),
    c"WasmStringHash".as_ptr() as *const (),
    rt::word(Runtime_WasmStringHash as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    655usize as *const (),
    c"WasmSubstring".as_ptr() as *const (),
    rt::word(Runtime_WasmSubstring as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    656usize as *const (),
    c"WasmSubstringShared".as_ptr() as *const (),
    rt::word(Runtime_WasmSubstringShared as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    657usize as *const (),
    c"WasmConfigureAllPrototypes".as_ptr() as *const (),
    rt::word(Runtime_WasmConfigureAllPrototypes as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    658usize as *const (),
    c"WasmConfigureAllPrototypesOpt".as_ptr() as *const (),
    rt::word(Runtime_WasmConfigureAllPrototypesOpt as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    659usize as *const (),
    c"DebugCollectWasmCoverage".as_ptr() as *const (),
    rt::word(Runtime_DebugCollectWasmCoverage as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    660usize as *const (),
    c"WasmTypeAssertionFailed".as_ptr() as *const (),
    rt::word(Runtime_WasmTypeAssertionFailed as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    661usize as *const (),
    c"BuildRefTypeBitfield".as_ptr() as *const (),
    rt::word(Runtime_BuildRefTypeBitfield as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    662usize as *const (),
    c"CheckIsOnCentralStack".as_ptr() as *const (),
    rt::word(Runtime_CheckIsOnCentralStack as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    663usize as *const (),
    c"CountUnoptimizedWasmToJSWrapper".as_ptr() as *const (),
    rt::word(Runtime_CountUnoptimizedWasmToJSWrapper as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    664usize as *const (),
    c"DisallowWasmCodegen".as_ptr() as *const (),
    rt::word(Runtime_DisallowWasmCodegen as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    665usize as *const (),
    c"EstimateCurrentMemoryConsumption".as_ptr() as *const (),
    rt::word(Runtime_EstimateCurrentMemoryConsumption as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    666usize as *const (),
    c"FlushLiftoffCode".as_ptr() as *const (),
    rt::word(Runtime_FlushLiftoffCode as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    667usize as *const (),
    c"FreezeWasmLazyCompilation".as_ptr() as *const (),
    rt::word(Runtime_FreezeWasmLazyCompilation as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    668usize as *const (),
    c"GenerateWasmCompilationHints".as_ptr() as *const (),
    rt::word(Runtime_GenerateWasmCompilationHints as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    669usize as *const (),
    c"GetWasmExceptionTagId".as_ptr() as *const (),
    rt::word(Runtime_GetWasmExceptionTagId as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    670usize as *const (),
    c"GetWasmExceptionValues".as_ptr() as *const (),
    rt::word(Runtime_GetWasmExceptionValues as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    671usize as *const (),
    c"GetWasmRecoveredTrapCount".as_ptr() as *const (),
    rt::word(Runtime_GetWasmRecoveredTrapCount as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    672usize as *const (),
    c"HasUnoptimizedWasmToJSWrapper".as_ptr() as *const (),
    rt::word(Runtime_HasUnoptimizedWasmToJSWrapper as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    673usize as *const (),
    c"IsLiftoffFunction".as_ptr() as *const (),
    rt::word(Runtime_IsLiftoffFunction as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    674usize as *const (),
    c"IsTurboFanFunction".as_ptr() as *const (),
    rt::word(Runtime_IsTurboFanFunction as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    675usize as *const (),
    c"IsUncompiledWasmFunction".as_ptr() as *const (),
    rt::word(Runtime_IsUncompiledWasmFunction as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    676usize as *const (),
    c"IsWasmCode".as_ptr() as *const (),
    rt::word(Runtime_IsWasmCode as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    677usize as *const (),
    c"IsWasmDebugFunction".as_ptr() as *const (),
    rt::word(Runtime_IsWasmDebugFunction as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    678usize as *const (),
    c"IsWasmPartialOOBWriteNoop".as_ptr() as *const (),
    rt::word(Runtime_IsWasmPartialOOBWriteNoop as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    679usize as *const (),
    c"IsWasmTrapHandlerEnabled".as_ptr() as *const (),
    rt::word(Runtime_IsWasmTrapHandlerEnabled as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    680usize as *const (),
    c"SetWasmCompileControls".as_ptr() as *const (),
    rt::word(Runtime_SetWasmCompileControls as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    681usize as *const (),
    c"SetWasmInstantiateControls".as_ptr() as *const (),
    rt::word(Runtime_SetWasmInstantiateControls as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    682usize as *const (),
    c"WasmArray".as_ptr() as *const (),
    rt::word(Runtime_WasmArray as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    683usize as *const (),
    c"WasmCompiledExportWrappersCount".as_ptr() as *const (),
    rt::word(Runtime_WasmCompiledExportWrappersCount as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    684usize as *const (),
    c"WasmDeoptsExecutedCount".as_ptr() as *const (),
    rt::word(Runtime_WasmDeoptsExecutedCount as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    685usize as *const (),
    c"WasmDeoptsExecutedForFunction".as_ptr() as *const (),
    rt::word(Runtime_WasmDeoptsExecutedForFunction as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    686usize as *const (),
    c"WasmEnterDebugging".as_ptr() as *const (),
    rt::word(Runtime_WasmEnterDebugging as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    687usize as *const (),
    c"WasmGenerateRandomModule".as_ptr() as *const (),
    rt::word(Runtime_WasmGenerateRandomModule as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    511usize as *const (),
    688usize as *const (),
    c"WasmGetNumberOfInstances".as_ptr() as *const (),
    rt::word(Runtime_WasmGetNumberOfInstances as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    689usize as *const (),
    c"WasmLeaveDebugging".as_ptr() as *const (),
    rt::word(Runtime_WasmLeaveDebugging as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    690usize as *const (),
    c"WasmNumCodeSpaces".as_ptr() as *const (),
    rt::word(Runtime_WasmNumCodeSpaces as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    691usize as *const (),
    c"WasmStruct".as_ptr() as *const (),
    rt::word(Runtime_WasmStruct as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    692usize as *const (),
    c"WasmSwitchToTheCentralStackCount".as_ptr() as *const (),
    rt::word(Runtime_WasmSwitchToTheCentralStackCount as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    693usize as *const (),
    c"WasmTierUpFunction".as_ptr() as *const (),
    rt::word(Runtime_WasmTierUpFunction as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    694usize as *const (),
    c"WasmTraceEnter".as_ptr() as *const (),
    rt::word(Runtime_WasmTraceEnter as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    695usize as *const (),
    c"WasmTraceExit".as_ptr() as *const (),
    rt::word(Runtime_WasmTraceExit as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    696usize as *const (),
    c"WasmTraceMemory".as_ptr() as *const (),
    rt::word(Runtime_WasmTraceMemory as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    697usize as *const (),
    c"WasmTriggerCodeGC".as_ptr() as *const (),
    rt::word(Runtime_WasmTriggerCodeGC as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    698usize as *const (),
    c"WasmTraceGlobal".as_ptr() as *const (),
    rt::word(Runtime_WasmTraceGlobal as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    699usize as *const (),
    c"WasmTriggerTierUpForTesting".as_ptr() as *const (),
    rt::word(Runtime_WasmTriggerTierUpForTesting as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    700usize as *const (),
    c"JSFinalizationRegistryRegisterWeakCellWithUnregisterToken".as_ptr() as *const (),
    rt::word(
        Runtime_JSFinalizationRegistryRegisterWeakCellWithUnregisterToken
            as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
    ),
    258usize as *const (),
    701usize as *const (),
    c"JSWeakRefAddToKeptObjects".as_ptr() as *const (),
    rt::word(Runtime_JSWeakRefAddToKeptObjects as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    4294967998usize as *const (),
    c"_IncBlockCounter".as_ptr() as *const (),
    rt::word(Runtime_IncBlockCounter as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    4294967999usize as *const (),
    c"_AsyncFunctionAwait".as_ptr() as *const (),
    rt::word(Runtime_AsyncFunctionAwait as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    4294968000usize as *const (),
    c"_AsyncFunctionEnter".as_ptr() as *const (),
    rt::word(Runtime_AsyncFunctionEnter as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    4294968001usize as *const (),
    c"_AsyncFunctionReject".as_ptr() as *const (),
    rt::word(Runtime_AsyncFunctionReject as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    4294968002usize as *const (),
    c"_AsyncFunctionResolve".as_ptr() as *const (),
    rt::word(Runtime_AsyncFunctionResolve as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    4294968003usize as *const (),
    c"_AsyncGeneratorAwait".as_ptr() as *const (),
    rt::word(Runtime_AsyncGeneratorAwait as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    4294968004usize as *const (),
    c"_AsyncGeneratorReject".as_ptr() as *const (),
    rt::word(Runtime_AsyncGeneratorReject as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    4294968005usize as *const (),
    c"_AsyncGeneratorResolve".as_ptr() as *const (),
    rt::word(Runtime_AsyncGeneratorResolve as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    4294968006usize as *const (),
    c"_AsyncGeneratorYieldWithAwait".as_ptr() as *const (),
    rt::word(Runtime_AsyncGeneratorYieldWithAwait as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    4294968007usize as *const (),
    c"_CreateJSGeneratorObject".as_ptr() as *const (),
    rt::word(Runtime_CreateJSGeneratorObject as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    4294968008usize as *const (),
    c"_GeneratorClose".as_ptr() as *const (),
    rt::word(Runtime_GeneratorClose as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    4294968009usize as *const (),
    c"_GeneratorGetResumeMode".as_ptr() as *const (),
    rt::word(Runtime_GeneratorGetResumeMode as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    4294968010usize as *const (),
    c"_CreateAsyncFromSyncIterator".as_ptr() as *const (),
    rt::word(Runtime_CreateAsyncFromSyncIterator as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    257usize as *const (),
    4294968011usize as *const (),
    c"_AddLhsIsStringConstantInternalize".as_ptr() as *const (),
    rt::word(Runtime_AddLhsIsStringConstantInternalize as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    4294968012usize as *const (),
    c"_AddRhsIsStringConstantInternalize".as_ptr() as *const (),
    rt::word(Runtime_AddRhsIsStringConstantInternalize as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    260usize as *const (),
    4294968013usize as *const (),
    c"_GetImportMetaObject".as_ptr() as *const (),
    rt::word(Runtime_GetImportMetaObject as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
    4294968014usize as *const (),
    c"_CopyDataProperties".as_ptr() as *const (),
    rt::word(Runtime_CopyDataProperties as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    4294968015usize as *const (),
    c"_CopyDataPropertiesWithExcludedPropertiesOnStack".as_ptr() as *const (),
    rt::word(
        Runtime_CopyDataPropertiesWithExcludedPropertiesOnStack as unsafe fn(i32, *mut usize, *mut Isolate) -> usize,
    ),
    511usize as *const (),
    4294968016usize as *const (),
    c"_CreateDataProperty".as_ptr() as *const (),
    rt::word(Runtime_CreateDataProperty as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    259usize as *const (),
    4294968017usize as *const (),
    c"_CreateIterResultObject".as_ptr() as *const (),
    rt::word(Runtime_CreateIterResultObject as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    4294968018usize as *const (),
    c"_GeneratorYieldResult".as_ptr() as *const (),
    rt::word(Runtime_GeneratorYieldResult as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    258usize as *const (),
    4294968019usize as *const (),
    c"_DeoptimizeNow".as_ptr() as *const (),
    rt::word(Runtime_DeoptimizeNow as unsafe fn(i32, *mut usize, *mut Isolate) -> usize),
    256usize as *const (),
]);

pub static initialize_function_name_map_once: rt::Global<__Cr_atomic_d82f7<u8, __Cr___atomic_base_b8bb1<u8>>> =
    rt::Global::zeroed();

pub static kRuntimeFunctionNameMap: rt::Global<
    *const CustomMatcherTemplateHashMapImpl<DefaultAllocationPolicy, TemplateHashMapImpl_void_ptr_97a1_Impl>,
> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrinsicFunctionIdentifier {
    pub data_: *const u8,
    pub length_: i32,
}

impl IntrinsicFunctionIdentifier {
    #[inline]
    pub unsafe fn new(data: *const u8, length: i32) -> Self { Self { data_: data, length_: length } }

    #[inline]
    pub unsafe fn Match(key1: *mut rt::c_void, key2: *mut rt::c_void) -> bool {
        let lhs = key1 as *const Self;
        let rhs = key2 as *const Self;
        if (*lhs).length_ != (*rhs).length_ {
            return false;
        }
        CompareCharsEqual_u8_u8((*lhs).data_, (*rhs).data_, (*rhs).length_ as usize)
    }

    #[inline]
    pub unsafe fn Hash(this: *mut Self) -> u32 {
        StringHasher::HashSequentialString_u8(
            (*this).data_,
            (*this).length_ as u32,
            HashSeed::Default_(),
            std::ptr::null_mut::<__Cr_optional_15d95<bool>>(),
        )
    }
}

pub unsafe fn InitializeIntrinsicFunctionNames() {
    let function_name_map = rt::operator_new(size_of::<
        CustomMatcherTemplateHashMapImpl<DefaultAllocationPolicy, TemplateHashMapImpl_void_ptr_97a1_Impl>,
    >())
        as *mut CustomMatcherTemplateHashMapImpl<DefaultAllocationPolicy, TemplateHashMapImpl_void_ptr_97a1_Impl>;
    CustomMatcherTemplateHashMapImpl::<DefaultAllocationPolicy, TemplateHashMapImpl_void_ptr_97a1_Impl>::ctor_DefaultAllocationPolicy(function_name_map, Some(IntrinsicFunctionIdentifier::Match), kDefaultHashMapCapacity, rt::zeroed!(DefaultAllocationPolicy));
    let mut i: usize = 0;
    while i < rt::len(kIntrinsicFunctions.p()) {
        let function = (kIntrinsicFunctions.p() as *const Runtime_Function).add(i);
        let identifier = rt::new_at(
            rt::operator_new(size_of::<IntrinsicFunctionIdentifier>()) as *mut IntrinsicFunctionIdentifier,
            IntrinsicFunctionIdentifier::new((*function).name as *const u8, rt::strlen((*function).name) as i32),
        );
        let entry = TemplateHashMapImpl_void_ptr_97a1::InsertNew_void_ptr_ref(
            function_name_map as *mut TemplateHashMapImpl_void_ptr_97a1,
            &(identifier as *mut rt::c_void),
            IntrinsicFunctionIdentifier::Hash(identifier),
        );
        (*entry).value = function as *mut rt::c_void;
        i = i.wrapping_add(1);
    }
    *kRuntimeFunctionNameMap.p() = function_name_map;
}

impl Runtime {
    /// Checks whether the runtime function with the given {id} depends on the
    /// "current context", i.e. because it does scoped lookups, or whether it's
    /// fine to just pass any context within the same "native context".
    pub unsafe fn NeedsExactContext(id: Runtime_FunctionId) -> bool {
        match id {
            Self::kInlineAsyncFunctionReject | Self::kInlineAsyncFunctionResolve => {
                // For %_AsyncFunctionReject and %_AsyncFunctionResolve we don't
                // really need the current context, which in particular allows
                // us to usually eliminate the catch context for the implicit
                // try-catch in async function.
                false
            }
            Self::kCreatePrivateAccessors
            | Self::kCopyDataProperties
            | Self::kCreateDataProperty
            | Self::kCreatePrivateNameSymbol
            | Self::kCreatePrivateBrandSymbol
            | Self::kLoadPrivateGetter
            | Self::kLoadPrivateSetter
            | Self::kReThrow
            | Self::kReThrowWithMessage
            | Self::kThrow
            | Self::kThrowTargetNonFunction
            | Self::kThrowCalledNonCallable
            | Self::kThrowConstAssignError
            | Self::kThrowConstructorNonCallableError
            | Self::kThrowConstructedNonConstructable
            | Self::kThrowConstructorReturnedNonObject
            | Self::kThrowInvalidStringLength
            | Self::kThrowInvalidTypedArrayAlignment
            | Self::kThrowIteratorError
            | Self::kThrowIteratorResultNotAnObject
            | Self::kThrowNotConstructor
            | Self::kThrowRangeError
            | Self::kThrowReferenceError
            | Self::kThrowAccessedUninitializedVariable
            | Self::kThrowStackOverflow
            | Self::kThrowStaticPrototypeError
            | Self::kThrowSuperAlreadyCalledError
            | Self::kThrowSuperNotCalled
            | Self::kThrowSymbolAsyncIteratorInvalid
            | Self::kThrowSymbolIteratorInvalid
            | Self::kThrowThrowMethodMissing
            | Self::kThrowTypeError
            | Self::kThrowUnsupportedSuperError
            | Self::kTerminateExecution
            | Self::kThrowWasmError
            | Self::kThrowWasmStackOverflow => false,
            _ => true,
        }
    }

    /// Checks whether the runtime function with the given {id} never returns
    /// to its caller normally, i.e. whether it'll always raise an exception.
    /// More specifically: The C++ implementation returns the Heap::exception
    /// sentinel, always.
    pub unsafe fn IsNonReturning(id: Runtime_FunctionId) -> bool {
        match id {
            Self::kThrowUnsupportedSuperError
            | Self::kThrowConstructorNonCallableError
            | Self::kThrowStaticPrototypeError
            | Self::kThrowSuperAlreadyCalledError
            | Self::kThrowSuperNotCalled
            | Self::kReThrow
            | Self::kReThrowWithMessage
            | Self::kThrow
            | Self::kThrowTargetNonFunction
            | Self::kThrowCalledNonCallable
            | Self::kThrowConstructedNonConstructable
            | Self::kThrowConstructorReturnedNonObject
            | Self::kThrowInvalidStringLength
            | Self::kThrowInvalidTypedArrayAlignment
            | Self::kThrowIteratorError
            | Self::kThrowIteratorResultNotAnObject
            | Self::kThrowThrowMethodMissing
            | Self::kThrowSymbolIteratorInvalid
            | Self::kThrowNotConstructor
            | Self::kThrowRangeError
            | Self::kThrowReferenceError
            | Self::kThrowAccessedUninitializedVariable
            | Self::kThrowStackOverflow
            | Self::kThrowSymbolAsyncIteratorInvalid
            | Self::kThrowTypeError
            | Self::kThrowConstAssignError
            | Self::kTerminateExecution
            | Self::kThrowWasmError
            | Self::kThrowWasmStackOverflow
            | Self::kThrowWasmJSPISuspendError
            | Self::kThrowWasmFXSuspendError => true,
            _ => false,
        }
    }

    /// Check if a runtime function with the given {id} may trigger a heap
    /// allocation.
    pub unsafe fn MayAllocate(id: Runtime_FunctionId) -> bool {
        match id {
            Self::kCompleteInobjectSlackTracking | Self::kCompleteInobjectSlackTrackingForMap | Self::kGlobalPrint => {
                false
            }
            _ => true,
        }
    }

    /// Check if a runtime function with the given {id} is enabled for fuzzing.
    pub unsafe fn IsEnabledForFuzzing(id: Runtime_FunctionId) -> bool {
        rt::check!((*v8_flags.p()).fuzzing.to_bool(), V8_Fatal, c"v8_flags.fuzzing");
        // In general, all runtime functions meant for testing should also be exposed
        // to the fuzzers. That way, the fuzzers are able to import and mutate
        // regression tests that use those functions. Internal runtime functions
        // (which are e.g. only called from other builtins, etc.) should not directly
        // be exposed as they are not meant to be called directly from JavaScript.
        // However, exceptions exist: some test functions cannot be used for certain
        // types of fuzzing (e.g. differential fuzzing), or would cause false
        // positive crashes and therefore should not be exposed to fuzzers at all.

        // For differential fuzzing, only a handful of functions are allowed,
        // everything else is disabled. Many runtime functions are unsuited for
        // differential fuzzing as they for example expose internal engine state
        // (e.g. functions such as %HasFastProperties). To avoid having to maintain a
        // large denylist of such functions, we instead use an allowlist for
        // differential fuzzing.
        let is_differential_fuzzing = (*v8_flags.p()).allow_natives_for_differential_fuzzing.to_bool();
        if is_differential_fuzzing {
            match id {
                Self::kArrayBufferDetach
                | Self::kDeoptimizeFunction
                | Self::kDeoptimizeNow
                | Self::kInlineDeoptimizeNow
                | Self::kDisableEagerInlining
                | Self::kDisableOptimizationFinalization
                | Self::kEnableCodeLoggingForTesting
                | Self::kFinalizeOptimization
                | Self::kGetUndetectable
                | Self::kNeverOptimizeFunction
                | Self::kOptimizeFunctionOnNextCall
                | Self::kOptimizeMaglevOnNextCall
                | Self::kOptimizeOsr
                | Self::kPrepareFunctionForOptimization
                | Self::kSetAllocationTimeout
                | Self::kSetDispatchTableGCInterval
                | Self::kSetForceSlowPath
                | Self::kSimulateNewspaceFull
                | Self::kWaitForBackgroundOptimization
                | Self::kSetBatterySaverMode
                | Self::kSetPriorityBestEffort
                | Self::kSetPriorityUserVisible
                | Self::kSetPriorityUserBlocking
                | Self::kIsEfficiencyModeEnabled
                | Self::kBaselineOsr
                | Self::kCompileBaseline
                | Self::kWasmGenerateRandomModule
                | Self::kWasmArray
                | Self::kWasmStruct
                | Self::kWasmTierUpFunction
                | Self::kWasmTriggerTierUpForTesting => return true,
                _ => return false,
            }
        }
        // Runtime functions disabled for all/most types of fuzzing.
        // These are mainly functions that are not fuzzing-safe and therefore would
        // cause false-positive crashes (e.g. %AbortJS).
        match id {
            // TODO(353685107): investigate whether these should be exposed to fuzzers.
            // TODO(353971258): investigate whether this should be exposed to fuzzers.
            // TODO(353928347): investigate whether this should be exposed to fuzzers.
            // TODO(354310130): investigate whether this should be exposed to fuzzers.
            Self::kAbort
            | Self::kAbortCSADcheck
            | Self::kAbortJS
            | Self::kSystemBreak
            | Self::kBenchMaglev
            | Self::kBenchTurbofan
            | Self::kDebugPrintPtr
            | Self::kDisassembleFunction
            | Self::kGetFunctionForCurrentFrame
            | Self::kGetCallable
            | Self::kGetAbstractModuleSource
            | Self::kAssertNotPeeled
            | Self::kAssertPeeled
            | Self::kTurbofanStaticAssert
            | Self::kAssertEscapeAnalysisElided
            | Self::kClearFunctionFeedback
            | Self::kStringIsFlat
            | Self::kGetInitializerFunction
            | Self::kArrayBufferDetachForceWasm
            | Self::kWasmTraceEnter
            | Self::kWasmTraceExit
            | Self::kWasmTraceMemory
            | Self::kWasmTraceGlobal
            | Self::kCheckIsOnCentralStack
            | Self::kSetWasmInstantiateControls
            | Self::kFreezeWasmLazyCompilation
            | Self::kConstructDouble
            | Self::kSerializeDeserializeNow
            | Self::kCompleteInobjectSlackTracking
            | Self::kForceFlush => return false,
            Self::kLeakHole => return (*v8_flags.p()).hole_fuzzing.to_bool(),
            Self::kGetBytecode => {
                // %GetBytecode is designed for sandbox fuzzing. It is not safe to be
                // used during regular fuzzing as it exposes the objects in the
                // BytecodeArray's constant pool (which may be internal objects such
                // as ScopeInfo) to the caller.
                return (*v8_flags.p()).sandbox_testing.to_bool() || FlagValues::sandbox_fuzzing.to_bool();
            }
            Self::kInstallBytecode => {
                // %InstallBytecode exposes a threat model more powerful than the sandbox
                // one, this leads to fuzzers reporting bytecode corruptions that would
                // never be emitted by the bytecode compiler.
                return false;
            }
            Self::kGetCodeCache | Self::kConsumeCodeCache => {
                // These consume code caches with a replaced untrusted section, which
                // only makes sense with the sandbox crash filter.
                return ((*v8_flags.p()).sandbox_testing.to_bool() || FlagValues::sandbox_fuzzing.to_bool())
                    && FlagValues::code_cache_fuzzing.to_bool();
            }
            Self::kIsSmi => {
                // Enabled when not performing differential fuzzing.
                return true;
            }
            _ => {}
        }
        // The default case: test functions are exposed, everything else is not.
        match id {
            // Functions used in testing and outside
            Self::kArrayBufferDetach
            | Self::kArrayBufferSetDetachKey
            | Self::kAbort
            | Self::kAbortCSADcheck
            | Self::kAbortJS
            | Self::kActiveTierIsIgnition
            | Self::kActiveTierIsSparkplug
            | Self::kActiveTierIsMaglev
            | Self::kActiveTierIsTurbofan
            | Self::kAllocateHeapNumberWithValue
            | Self::kArrayBufferDetachForceWasm
            | Self::kArrayIteratorProtector
            | Self::kArraySpeciesProtector
            | Self::kAssertNotPeeled
            | Self::kAssertPeeled
            | Self::kBaselineOsr
            | Self::kBenchMaglev
            | Self::kBenchTurbofan
            | Self::kBigIntMaxBits
            | Self::kBlockAt
            | Self::kVerifyGetJSBuiltinState
            | Self::kClearFunctionFeedback
            | Self::kClearMegamorphicStubCache
            | Self::kCompileBaseline
            | Self::kCompleteInobjectSlackTracking
            | Self::kConstructConsString
            | Self::kConstructDouble
            | Self::kConstructInternalizedString
            | Self::kConstructSlicedString
            | Self::kConstructThinString
            | Self::kConsumeCodeCache
            | Self::kCurrentFrameIsTurbofan
            | Self::kDebugPrint
            | Self::kDebugPrintCppHeapPointerTable
            | Self::kDebugPrintCppHeapPointerTableFilterTag
            | Self::kDebugPrintExternalPointerTable
            | Self::kDebugPrintExternalPointerTableFilterTag
            | Self::kDebugPrintGeneric
            | Self::kDebugPrintFloat
            | Self::kDebugPrintPtr
            | Self::kDebugPrintWord
            | Self::kDebugTrace
            | Self::kDebugTraceMinimal
            | Self::kDeoptimizeFunction
            | Self::kDisableEagerInlining
            | Self::kDisableOptimizationFinalization
            | Self::kDisallowCodegenFromStrings
            | Self::kDisassembleFunction
            | Self::kEnableCodeLoggingForTesting
            | Self::kEnsureFeedbackVectorForFunction
            | Self::kFinalizeOptimization
            | Self::kForceFlush
            | Self::kMajorGCForCompilerTesting
            | Self::kGetAbstractModuleSource
            | Self::kGetBytecode
            | Self::kExhaustInterruptBudget
            | Self::kGetCallable
            | Self::kGetCodeCache
            | Self::kGetFeedback
            | Self::kGetFunctionForCurrentFrame
            | Self::kGetInitializerFunction
            | Self::kGetOptimizationStatus
            | Self::kGetUndetectable
            | Self::kGetWeakCollectionSize
            | Self::kGlobalPrint
            | Self::kHasCowElements
            | Self::kHasDictionaryElements
            | Self::kHasDoubleElements
            | Self::kHasElementsInALargeObjectSpace
            | Self::kHasFastElements
            | Self::kHasFastProperties
            | Self::kHasFixedBigInt64Elements
            | Self::kHasFixedBigUint64Elements
            | Self::kHasFixedFloat16Elements
            | Self::kHasFixedFloat32Elements
            | Self::kHasFixedFloat64Elements
            | Self::kHasFixedInt16Elements
            | Self::kHasFixedInt32Elements
            | Self::kHasFixedInt8Elements
            | Self::kHasFixedUint16Elements
            | Self::kHasFixedUint32Elements
            | Self::kHasFixedUint8ClampedElements
            | Self::kHasFixedUint8Elements
            | Self::kHasHoleyElements
            | Self::kHasObjectElements
            | Self::kHasPackedElements
            | Self::kHasSloppyArgumentsElements
            | Self::kHasSmiElements
            | Self::kHasSmiOrObjectElements
            | Self::kHaveSameMap
            | Self::kHeapObjectVerify
            | Self::kICsAreEnabled
            | Self::kInLargeObjectSpace
            | Self::kInstallBytecode
            | Self::kInYoungGeneration
            | Self::kIs64Bit
            | Self::kIsAtomicsWaitAllowed
            | Self::kIsBeingInterpreted
            | Self::kIsConcatSpreadableProtector
            | Self::kIsConcurrentRecompilationSupported
            | Self::kIsDictPropertyConstTrackingEnabled
            | Self::kIsEfficiencyModeEnabled
            | Self::kIsInPlaceInternalizableString
            | Self::kIsInternalizedString
            | Self::kStringToCString
            | Self::kStringUtf8Value
            | Self::kIsUndefinedDoubleEnabled
            | Self::kIsMaglevEnabled
            | Self::kIsSameHeapObject
            | Self::kIsSharedString
            | Self::kIsInWritableSharedSpace
            | Self::kIsSparkplugEnabled
            | Self::kIsTurbofanEnabled
            | Self::kIsWasmTieringPredictable
            | Self::kMapIteratorProtector
            | Self::kNeverOptimizeFunction
            | Self::kNewRegExpWithBacktrackLimit
            | Self::kNoElementsProtector
            | Self::kNotifyContextDisposed
            | Self::kSetPriorityBestEffort
            | Self::kSetPriorityUserVisible
            | Self::kSetPriorityUserBlocking
            | Self::kOptimizeMaglevOnNextCall
            | Self::kOptimizeFunctionOnNextCall
            | Self::kOptimizeOsr
            | Self::kPrepareFunctionForOptimization
            | Self::kPrintWithNameForAssert
            | Self::kPromiseSpeciesProtector
            | Self::kRegExpSpeciesProtector
            | Self::kRegexpHasBytecode
            | Self::kRegexpHasNativeCode
            | Self::kRegexpIsUnmodified
            | Self::kRegexpQuickCheckRejects
            | Self::kRegexpTypeTag
            | Self::kResume
            | Self::kRunningInSimulator
            | Self::kRuntimeEvaluateREPL
            | Self::kScheduleGCInStackCheck
            | Self::kSerializeDeserializeNow
            | Self::kSetAllocationTimeout
            | Self::kSetDispatchTableGCInterval
            | Self::kSetBatterySaverMode
            | Self::kSetForceSlowPath
            | Self::kSetIteratorProtector
            | Self::kSharedGC
            | Self::kShareObject
            | Self::kSimulateNewspaceFull
            | Self::kStringIsFlat
            | Self::kStringIsOneByteRepresentation
            | Self::kStringIteratorProtector
            | Self::kStringWrapperToPrimitiveProtector
            | Self::kSystemBreak
            | Self::kTakeHeapSnapshot
            | Self::kTraceEnter
            | Self::kTraceExit
            | Self::kTurbofanStaticAssert
            | Self::kAssertEscapeAnalysisElided
            | Self::kTypedArraySpeciesProtector
            | Self::kWaitForBackgroundOptimization
            | Self::kWaitUntilBlocked
            | Self::kDeoptimizeNow
            | Self::kInlineDeoptimizeNow
            | Self::kLeakHole
            | Self::kGetHoleNaNLower
            | Self::kGetHoleNaNUpper
            | Self::kGetHoleNaN
            | Self::kGetUndefinedNaN
            | Self::kBuildRefTypeBitfield
            | Self::kCheckIsOnCentralStack
            | Self::kCountUnoptimizedWasmToJSWrapper
            | Self::kDisallowWasmCodegen
            | Self::kEstimateCurrentMemoryConsumption
            | Self::kFlushLiftoffCode
            | Self::kFreezeWasmLazyCompilation
            | Self::kGenerateWasmCompilationHints
            | Self::kGetWasmExceptionTagId
            | Self::kGetWasmExceptionValues
            | Self::kGetWasmRecoveredTrapCount
            | Self::kHasUnoptimizedWasmToJSWrapper
            | Self::kIsLiftoffFunction
            | Self::kIsTurboFanFunction
            | Self::kIsUncompiledWasmFunction
            | Self::kIsWasmCode
            | Self::kIsWasmDebugFunction
            | Self::kIsWasmPartialOOBWriteNoop
            | Self::kIsWasmTrapHandlerEnabled
            | Self::kSetWasmCompileControls
            | Self::kSetWasmInstantiateControls
            | Self::kWasmArray
            | Self::kWasmCompiledExportWrappersCount
            | Self::kWasmDeoptsExecutedCount
            | Self::kWasmDeoptsExecutedForFunction
            | Self::kWasmEnterDebugging
            | Self::kWasmGenerateRandomModule
            | Self::kWasmGetNumberOfInstances
            | Self::kWasmLeaveDebugging
            | Self::kWasmNumCodeSpaces
            | Self::kWasmStruct
            | Self::kWasmSwitchToTheCentralStackCount
            | Self::kWasmTierUpFunction
            | Self::kWasmTraceEnter
            | Self::kWasmTraceExit
            | Self::kWasmTraceMemory
            | Self::kWasmTriggerCodeGC
            | Self::kWasmTraceGlobal
            | Self::kWasmTriggerTierUpForTesting => true,
            _ => false,
        }
    }

    /// Get the intrinsic function with the given name.
    pub unsafe fn FunctionForName(name: *const u8, length: i32) -> *const Runtime_Function {
        CallOnce(initialize_function_name_map_once.p(), Some(InitializeIntrinsicFunctionNames));
        let mut identifier = IntrinsicFunctionIdentifier::new(name, length);
        let entry = TemplateHashMapImpl_void_ptr_97a1::base_Lookup_void_ptr_ref_u32_const_a0613(
            *kRuntimeFunctionNameMap.p() as *const TemplateHashMapImpl_void_ptr_97a1,
            &(&raw mut identifier as *mut rt::c_void),
            IntrinsicFunctionIdentifier::Hash(&raw mut identifier),
        );
        if !entry.is_null() {
            return (*entry).value as *const Runtime_Function;
        }
        std::ptr::null::<Runtime_Function>()
    }

    /// Get the intrinsic function with the given function entry address.
    pub unsafe fn FunctionForEntry(entry: usize) -> *const Runtime_Function {
        for i in 0..rt::len(kIntrinsicFunctions.p()) {
            if entry == (*(kIntrinsicFunctions.p() as *const Runtime_Function).add(i)).entry {
                return (kIntrinsicFunctions.p() as *const Runtime_Function).add(i);
            }
        }
        std::ptr::null::<Runtime_Function>()
    }

    pub unsafe fn FunctionForId(id: Runtime_FunctionId) -> *const Runtime_Function {
        (kIntrinsicFunctions.p() as *const Runtime_Function).offset(id as isize)
    }

    /// Get the runtime intrinsic function table.
    pub unsafe fn RuntimeFunctionTable(isolate: *mut Isolate) -> *const Runtime_Function {
        // Where generated code calls C++ functions at other addresses, as on a
        // simulator, we need to provide a table which has redirected runtime entry
        // addresses.

        if RuntimeState::redirected_intrinsic_functions(Isolate::runtime_state(isolate)).is_null() {
            let function_count: usize = rt::len(kIntrinsicFunctions.p());
            let redirected_functions =
                rt::operator_new(rt::array_size::<Runtime_Function>(function_count, 0)) as *mut Runtime_Function;
            rt::memcpy_inline(
                redirected_functions as *mut rt::c_void,
                kIntrinsicFunctions.p() as *const rt::c_void,
                size_of::<[Runtime_Function; 724]>(),
            );
            for i in 0..function_count {
                let redirected_entry = ExternalReference::Create(i as Runtime_FunctionId);
                (*redirected_functions.add(i)).entry = ExternalReference::address(&raw const redirected_entry);
            }
            RuntimeState::set_redirected_intrinsic_functions(Isolate::runtime_state(isolate), redirected_functions);
        }
        RuntimeState::redirected_intrinsic_functions(Isolate::runtime_state(isolate))
    }
}

pub unsafe fn op_shl(os: *mut ostream, id: Runtime_FunctionId) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, (*Runtime::FunctionForId(id)).name)
}

pub static g_num_isolates_for_testing: rt::Global<i32> = rt::Global::new(1);

// ---------------------------------------------------------------------------
// Runtime provides access to all C++ runtime functions.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Runtime {
    pub _empty: u8,
}

pub type Runtime_FunctionId = i32;
impl Runtime {
    pub const kDebugBreakOnBytecode: Runtime_FunctionId = 0;
    pub const kLoadLookupSlotForCall: Runtime_FunctionId = 1;
    pub const kArrayIncludes_Slow: Runtime_FunctionId = 2;
    pub const kArrayIndexOf: Runtime_FunctionId = 3;
    pub const kArrayIsArray: Runtime_FunctionId = 4;
    pub const kArraySpeciesConstructor: Runtime_FunctionId = 5;
    pub const kGrowArrayElements: Runtime_FunctionId = 6;
    pub const kIsArray: Runtime_FunctionId = 7;
    pub const kNewArray: Runtime_FunctionId = 8;
    pub const kNormalizeElements: Runtime_FunctionId = 9;
    pub const kTransitionElementsKind: Runtime_FunctionId = 10;
    pub const kTransitionElementsKindWithKind: Runtime_FunctionId = 11;
    pub const kAtomicsLoad64: Runtime_FunctionId = 12;
    pub const kAtomicsStore64: Runtime_FunctionId = 13;
    pub const kAtomicsAdd: Runtime_FunctionId = 14;
    pub const kAtomicsAnd: Runtime_FunctionId = 15;
    pub const kAtomicsCompareExchange: Runtime_FunctionId = 16;
    pub const kAtomicsExchange: Runtime_FunctionId = 17;
    pub const kAtomicsNumWaitersForTesting: Runtime_FunctionId = 18;
    pub const kAtomicsNumUnresolvedAsyncPromisesForTesting: Runtime_FunctionId = 19;
    pub const kAtomicsOr: Runtime_FunctionId = 20;
    pub const kAtomicsSub: Runtime_FunctionId = 21;
    pub const kAtomicsXor: Runtime_FunctionId = 22;
    pub const kSetAllowAtomicsWait: Runtime_FunctionId = 23;
    pub const kBigIntCompareToNumber: Runtime_FunctionId = 24;
    pub const kBigIntCompareToString: Runtime_FunctionId = 25;
    pub const kBigIntEqualToBigInt: Runtime_FunctionId = 26;
    pub const kBigIntEqualToNumber: Runtime_FunctionId = 27;
    pub const kBigIntEqualToString: Runtime_FunctionId = 28;
    pub const kBigIntExponentiate: Runtime_FunctionId = 29;
    pub const kBigIntToNumber: Runtime_FunctionId = 30;
    pub const kBigIntUnaryOp: Runtime_FunctionId = 31;
    pub const kToBigInt: Runtime_FunctionId = 32;
    pub const kToBigIntConvertNumber: Runtime_FunctionId = 33;
    pub const kThrowConstructorNonCallableError: Runtime_FunctionId = 34;
    pub const kThrowNotSuperConstructor: Runtime_FunctionId = 35;
    pub const kThrowStaticPrototypeError: Runtime_FunctionId = 36;
    pub const kThrowSuperAlreadyCalledError: Runtime_FunctionId = 37;
    pub const kThrowSuperNotCalled: Runtime_FunctionId = 38;
    pub const kThrowUnsupportedSuperError: Runtime_FunctionId = 39;
    pub const kDefineClass: Runtime_FunctionId = 40;
    pub const kLoadFromSuper: Runtime_FunctionId = 41;
    pub const kLoadKeyedFromSuper: Runtime_FunctionId = 42;
    pub const kStoreKeyedToSuper: Runtime_FunctionId = 43;
    pub const kStoreToSuper: Runtime_FunctionId = 44;
    pub const kMapGrow: Runtime_FunctionId = 45;
    pub const kMapShrink: Runtime_FunctionId = 46;
    pub const kOrderedHashSetGrow: Runtime_FunctionId = 47;
    pub const kSetGrow: Runtime_FunctionId = 48;
    pub const kSetShrink: Runtime_FunctionId = 49;
    pub const kOrderedHashSetShrink: Runtime_FunctionId = 50;
    pub const kTheHole: Runtime_FunctionId = 51;
    pub const kWeakCollectionDelete: Runtime_FunctionId = 52;
    pub const kWeakCollectionSet: Runtime_FunctionId = 53;
    pub const kOrderedHashMapGrow: Runtime_FunctionId = 54;
    pub const kCompileOptimizedOSR: Runtime_FunctionId = 55;
    pub const kCompileOptimizedOSRFromMaglev: Runtime_FunctionId = 56;
    pub const kCompileOptimizedOSRFromMaglevInlined: Runtime_FunctionId = 57;
    pub const kLogOrTraceOptimizedOSREntry: Runtime_FunctionId = 58;
    pub const kCompileLazy: Runtime_FunctionId = 59;
    pub const kInstallBaselineCode: Runtime_FunctionId = 60;
    pub const kInstallSFICode: Runtime_FunctionId = 61;
    pub const kNotifyDeoptimized: Runtime_FunctionId = 62;
    pub const kObserveNode: Runtime_FunctionId = 63;
    pub const kResolvePossiblyDirectEval: Runtime_FunctionId = 64;
    pub const kVerifyType: Runtime_FunctionId = 65;
    pub const kCheckTurboshaftTypeOf: Runtime_FunctionId = 66;
    pub const kPatchCompareOpBaselineCode: Runtime_FunctionId = 67;
    pub const kPatchCompareOpBaselineCodeAndThrow: Runtime_FunctionId = 68;
    pub const kPatchBinopBaselineCode: Runtime_FunctionId = 69;
    pub const kPatchBinopBaselineCodeAndThrow: Runtime_FunctionId = 70;
    pub const kPatchUnaryOpBaselineCode: Runtime_FunctionId = 71;
    pub const kPatchUnaryOpBaselineCodeAndThrow: Runtime_FunctionId = 72;
    pub const kFunctionLogNextExecution: Runtime_FunctionId = 73;
    pub const kOptimizeMaglevEager: Runtime_FunctionId = 74;
    pub const kStartMaglevOptimizeJob: Runtime_FunctionId = 75;
    pub const kOptimizeTurbofanEager: Runtime_FunctionId = 76;
    pub const kStartTurbofanOptimizeJob: Runtime_FunctionId = 77;
    pub const kMarkLazyDeoptimizedOrFlushed: Runtime_FunctionId = 78;
    pub const kDateCurrentTime: Runtime_FunctionId = 79;
    pub const kClearStepping: Runtime_FunctionId = 80;
    pub const kCollectGarbage: Runtime_FunctionId = 81;
    pub const kDebugAsyncFunctionSuspended: Runtime_FunctionId = 82;
    pub const kDebugBreakAtEntry: Runtime_FunctionId = 83;
    pub const kDebugCollectCoverage: Runtime_FunctionId = 84;
    pub const kDebugGetLoadedScriptIds: Runtime_FunctionId = 85;
    pub const kDebugOnFunctionCall: Runtime_FunctionId = 86;
    pub const kDebugPrepareStepInSuspendedGenerator: Runtime_FunctionId = 87;
    pub const kDebugPromiseThen: Runtime_FunctionId = 88;
    pub const kDebugToggleBlockCoverage: Runtime_FunctionId = 89;
    pub const kDebugTogglePreciseCoverage: Runtime_FunctionId = 90;
    pub const kFunctionGetInferredName: Runtime_FunctionId = 91;
    pub const kGetBreakLocations: Runtime_FunctionId = 92;
    pub const kGetGeneratorScopeCount: Runtime_FunctionId = 93;
    pub const kGetGeneratorScopeDetails: Runtime_FunctionId = 94;
    pub const kHandleDebuggerStatement: Runtime_FunctionId = 95;
    pub const kIsBreakOnException: Runtime_FunctionId = 96;
    pub const kIterableForEach: Runtime_FunctionId = 97;
    pub const kProfileCreateSnapshotDataBlob: Runtime_FunctionId = 98;
    pub const kScheduleBreak: Runtime_FunctionId = 99;
    pub const kScriptLocationFromLine2: Runtime_FunctionId = 100;
    pub const kSetGeneratorScopeVariableValue: Runtime_FunctionId = 101;
    pub const kIncBlockCounter: Runtime_FunctionId = 102;
    pub const kForInEnumerate: Runtime_FunctionId = 103;
    pub const kForInHasProperty: Runtime_FunctionId = 104;
    pub const kCall: Runtime_FunctionId = 105;
    pub const kFunctionGetScriptSource: Runtime_FunctionId = 106;
    pub const kFunctionGetScriptId: Runtime_FunctionId = 107;
    pub const kFunctionGetScriptSourcePosition: Runtime_FunctionId = 108;
    pub const kFunctionGetSourceCode: Runtime_FunctionId = 109;
    pub const kFunctionIsAPIFunction: Runtime_FunctionId = 110;
    pub const kAsyncFunctionAwait: Runtime_FunctionId = 111;
    pub const kAsyncFunctionEnter: Runtime_FunctionId = 112;
    pub const kAsyncFunctionReject: Runtime_FunctionId = 113;
    pub const kAsyncFunctionResolve: Runtime_FunctionId = 114;
    pub const kAsyncGeneratorAwait: Runtime_FunctionId = 115;
    pub const kAsyncGeneratorReject: Runtime_FunctionId = 116;
    pub const kAsyncGeneratorResolve: Runtime_FunctionId = 117;
    pub const kAsyncGeneratorYieldWithAwait: Runtime_FunctionId = 118;
    pub const kCreateJSGeneratorObject: Runtime_FunctionId = 119;
    pub const kGeneratorClose: Runtime_FunctionId = 120;
    pub const kGeneratorGetFunction: Runtime_FunctionId = 121;
    pub const kGeneratorGetResumeMode: Runtime_FunctionId = 122;
    pub const kElementsTransitionAndStoreIC_Miss: Runtime_FunctionId = 123;
    pub const kKeyedLoadIC_Miss: Runtime_FunctionId = 124;
    pub const kKeyedStoreIC_Miss: Runtime_FunctionId = 125;
    pub const kDefineKeyedOwnIC_Miss: Runtime_FunctionId = 126;
    pub const kStoreInArrayLiteralIC_Miss: Runtime_FunctionId = 127;
    pub const kDefineNamedOwnIC_Slow: Runtime_FunctionId = 128;
    pub const kKeyedStoreIC_Slow: Runtime_FunctionId = 129;
    pub const kDefineKeyedOwnIC_Slow: Runtime_FunctionId = 130;
    pub const kLoadElementWithInterceptor: Runtime_FunctionId = 131;
    pub const kLoadGlobalIC_Miss: Runtime_FunctionId = 132;
    pub const kLoadGlobalIC_Slow: Runtime_FunctionId = 133;
    pub const kLoadIC_Miss: Runtime_FunctionId = 134;
    pub const kLoadIC_Miss_FromBaseline: Runtime_FunctionId = 135;
    pub const kPatchLoadICUninitializedBaseline: Runtime_FunctionId = 136;
    pub const kGetStringLengthAndUpdateFeedback: Runtime_FunctionId = 137;
    pub const kLoadNoFeedbackIC_Miss: Runtime_FunctionId = 138;
    pub const kLoadWithReceiverIC_Miss: Runtime_FunctionId = 139;
    pub const kLoadWithReceiverNoFeedbackIC_Miss: Runtime_FunctionId = 140;
    pub const kLoadPropertyPastInterceptor: Runtime_FunctionId = 141;
    pub const kStoreCallbackProperty: Runtime_FunctionId = 142;
    pub const kStoreGlobalIC_Miss: Runtime_FunctionId = 143;
    pub const kStoreGlobalICNoFeedback_Miss: Runtime_FunctionId = 144;
    pub const kStoreGlobalIC_Slow: Runtime_FunctionId = 145;
    pub const kStoreIC_Miss: Runtime_FunctionId = 146;
    pub const kDefineNamedOwnIC_Miss: Runtime_FunctionId = 147;
    pub const kStoreInArrayLiteralIC_Slow: Runtime_FunctionId = 148;
    pub const kStorePropertyPastInterceptor: Runtime_FunctionId = 149;
    pub const kCloneObjectIC_Slow: Runtime_FunctionId = 150;
    pub const kCloneObjectIC_Miss: Runtime_FunctionId = 151;
    pub const kKeyedHasIC_Miss: Runtime_FunctionId = 152;
    pub const kHasElementWithInterceptor: Runtime_FunctionId = 153;
    pub const kObjectAssignTryFastcase: Runtime_FunctionId = 154;
    pub const kThrow: Runtime_FunctionId = 155;
    pub const kThrowTargetNonFunction: Runtime_FunctionId = 156;
    pub const kThrowCalledNonCallable: Runtime_FunctionId = 157;
    pub const kThrowConstructedNonConstructable: Runtime_FunctionId = 158;
    pub const kThrowConstructorReturnedNonObject: Runtime_FunctionId = 159;
    pub const kThrowInvalidStringLength: Runtime_FunctionId = 160;
    pub const kThrowInvalidTypedArrayAlignment: Runtime_FunctionId = 161;
    pub const kThrowIteratorError: Runtime_FunctionId = 162;
    pub const kThrowSpreadArgError: Runtime_FunctionId = 163;
    pub const kThrowIteratorResultNotAnObject: Runtime_FunctionId = 164;
    pub const kThrowNoAccess: Runtime_FunctionId = 165;
    pub const kThrowNotConstructor: Runtime_FunctionId = 166;
    pub const kThrowPatternAssignmentNonCoercible: Runtime_FunctionId = 167;
    pub const kThrowRangeError: Runtime_FunctionId = 168;
    pub const kThrowReferenceError: Runtime_FunctionId = 169;
    pub const kThrowAccessedUninitializedVariable: Runtime_FunctionId = 170;
    pub const kVarargStackOverflow: Runtime_FunctionId = 171;
    pub const kThrowStackOverflow: Runtime_FunctionId = 172;
    pub const kThrowSymbolAsyncIteratorInvalid: Runtime_FunctionId = 173;
    pub const kThrowSymbolIteratorInvalid: Runtime_FunctionId = 174;
    pub const kThrowThrowMethodMissing: Runtime_FunctionId = 175;
    pub const kThrowTypeError: Runtime_FunctionId = 176;
    pub const kThrowTypeErrorIfStrict: Runtime_FunctionId = 177;
    pub const kReThrow: Runtime_FunctionId = 178;
    pub const kReThrowWithMessage: Runtime_FunctionId = 179;
    pub const kAccessCheck: Runtime_FunctionId = 180;
    pub const kAllocateByteArray: Runtime_FunctionId = 181;
    pub const kAllocateInYoungGeneration: Runtime_FunctionId = 182;
    pub const kAllocateInOldGeneration: Runtime_FunctionId = 183;
    pub const kAllocateInSharedHeap: Runtime_FunctionId = 184;
    pub const kAllowDynamicFunction: Runtime_FunctionId = 185;
    pub const kCreateAsyncFromSyncIterator: Runtime_FunctionId = 186;
    pub const kCreateListFromArrayLike: Runtime_FunctionId = 187;
    pub const kDoubleToStringWithRadix: Runtime_FunctionId = 188;
    pub const kFatalProcessOutOfMemoryInAllocateRaw: Runtime_FunctionId = 189;
    pub const kFatalProcessOutOfMemoryInvalidArrayLength: Runtime_FunctionId = 190;
    pub const kFatalInvalidSize: Runtime_FunctionId = 191;
    pub const kGetAndResetRuntimeCallStats: Runtime_FunctionId = 192;
    pub const kGetAndResetTurboProfilingData: Runtime_FunctionId = 193;
    pub const kGetTemplateObject: Runtime_FunctionId = 194;
    pub const kIncrementUseCounter: Runtime_FunctionId = 195;
    pub const kInvalidateStringWrapperToPrimitiveProtector: Runtime_FunctionId = 196;
    pub const kBytecodeBudgetInterrupt_Ignition: Runtime_FunctionId = 197;
    pub const kBytecodeBudgetInterruptWithStackCheck_Ignition: Runtime_FunctionId = 198;
    pub const kBytecodeBudgetInterrupt_Sparkplug: Runtime_FunctionId = 199;
    pub const kBytecodeBudgetInterruptWithStackCheck_Sparkplug: Runtime_FunctionId = 200;
    pub const kBytecodeBudgetInterrupt_Maglev: Runtime_FunctionId = 201;
    pub const kBytecodeBudgetLoopInterrupt_Maglev: Runtime_FunctionId = 202;
    pub const kNotifyContextCellStateWillChange: Runtime_FunctionId = 203;
    pub const kNewError: Runtime_FunctionId = 204;
    pub const kNewReferenceError: Runtime_FunctionId = 205;
    pub const kNewTypeError: Runtime_FunctionId = 206;
    pub const kOrdinaryHasInstance: Runtime_FunctionId = 207;
    pub const kPropagateException: Runtime_FunctionId = 208;
    pub const kReportMessageFromMicrotask: Runtime_FunctionId = 209;
    pub const kRunMicrotaskCallback: Runtime_FunctionId = 210;
    pub const kPerformMicrotaskCheckpoint: Runtime_FunctionId = 211;
    pub const kStackGuard: Runtime_FunctionId = 212;
    pub const kHandleNoHeapWritesInterrupts: Runtime_FunctionId = 213;
    pub const kStackGuardWithGap: Runtime_FunctionId = 214;
    pub const kTerminateExecution: Runtime_FunctionId = 215;
    pub const kTypeof: Runtime_FunctionId = 216;
    pub const kUnwindAndFindExceptionHandler: Runtime_FunctionId = 217;
    pub const kAddLhsIsStringConstantInternalize: Runtime_FunctionId = 218;
    pub const kAddRhsIsStringConstantInternalize: Runtime_FunctionId = 219;
    pub const kFormatList: Runtime_FunctionId = 220;
    pub const kFormatListToParts: Runtime_FunctionId = 221;
    pub const kStringToLowerCaseIntl: Runtime_FunctionId = 222;
    pub const kStringToLocaleLowerCase: Runtime_FunctionId = 223;
    pub const kStringToUpperCaseIntl: Runtime_FunctionId = 224;
    pub const kCreateArrayLiteral: Runtime_FunctionId = 225;
    pub const kCreateObjectLiteral: Runtime_FunctionId = 226;
    pub const kSetPrototypeProperties: Runtime_FunctionId = 227;
    pub const kCreateRegExpLiteral: Runtime_FunctionId = 228;
    pub const kDynamicImportCall: Runtime_FunctionId = 229;
    pub const kGetImportMetaObject: Runtime_FunctionId = 230;
    pub const kGetModuleNamespace: Runtime_FunctionId = 231;
    pub const kGetModuleNamespaceExport: Runtime_FunctionId = 232;
    pub const kArrayBufferMaxByteLength: Runtime_FunctionId = 233;
    pub const kIsSmi: Runtime_FunctionId = 234;
    pub const kMaxSmi: Runtime_FunctionId = 235;
    pub const kNumberToStringSlow: Runtime_FunctionId = 236;
    pub const kFloat64ToStringSlow: Runtime_FunctionId = 237;
    pub const kStringParseFloat: Runtime_FunctionId = 238;
    pub const kStringParseInt: Runtime_FunctionId = 239;
    pub const kStringToNumber: Runtime_FunctionId = 240;
    pub const kAddAsyncDisposableValue: Runtime_FunctionId = 241;
    pub const kAddDictionaryProperty: Runtime_FunctionId = 242;
    pub const kAddDisposableValue: Runtime_FunctionId = 243;
    pub const kAddPrivateBrand: Runtime_FunctionId = 244;
    pub const kAllocateHeapNumber: Runtime_FunctionId = 245;
    pub const kCompleteInobjectSlackTrackingForMap: Runtime_FunctionId = 246;
    pub const kCopyDataProperties: Runtime_FunctionId = 247;
    pub const kCopyDataPropertiesWithExcludedPropertiesOnStack: Runtime_FunctionId = 248;
    pub const kCreateDataProperty: Runtime_FunctionId = 249;
    pub const kCreateIterResultObject: Runtime_FunctionId = 250;
    pub const kIterableToListWithInterceptor: Runtime_FunctionId = 251;
    pub const kCheckFastIterableToListPrototype: Runtime_FunctionId = 252;
    pub const kCreatePrivateAccessors: Runtime_FunctionId = 253;
    pub const kDefineAccessorPropertyUnchecked: Runtime_FunctionId = 254;
    pub const kDefineKeyedOwnPropertyInLiteral: Runtime_FunctionId = 255;
    pub const kDefineGetterPropertyUnchecked: Runtime_FunctionId = 256;
    pub const kDefineSetterPropertyUnchecked: Runtime_FunctionId = 257;
    pub const kDeleteProperty: Runtime_FunctionId = 258;
    pub const kDisposeDisposableStack: Runtime_FunctionId = 259;
    pub const kGeneratorYieldResult: Runtime_FunctionId = 260;
    pub const kGetDerivedMap: Runtime_FunctionId = 261;
    pub const kGetFunctionName: Runtime_FunctionId = 262;
    pub const kGetOwnPropertyDescriptorObject: Runtime_FunctionId = 263;
    pub const kGetOwnPropertyKeys: Runtime_FunctionId = 264;
    pub const kGetPrivateMember: Runtime_FunctionId = 265;
    pub const kGetProperty: Runtime_FunctionId = 266;
    pub const kHandleExceptionsInDisposeDisposableStack: Runtime_FunctionId = 267;
    pub const kHasFastPackedElements: Runtime_FunctionId = 268;
    pub const kHasInPrototypeChain: Runtime_FunctionId = 269;
    pub const kHasPrivateMember: Runtime_FunctionId = 270;
    pub const kHasProperty: Runtime_FunctionId = 271;
    pub const kInitializeDisposableStack: Runtime_FunctionId = 272;
    pub const kInternalSetPrototype: Runtime_FunctionId = 273;
    pub const kIsJSReceiver: Runtime_FunctionId = 274;
    pub const kJSReceiverPreventExtensionsDontThrow: Runtime_FunctionId = 275;
    pub const kJSReceiverPreventExtensionsThrow: Runtime_FunctionId = 276;
    pub const kJSReceiverGetPrototypeOf: Runtime_FunctionId = 277;
    pub const kJSReceiverSetPrototypeOfDontThrow: Runtime_FunctionId = 278;
    pub const kJSReceiverSetPrototypeOfThrow: Runtime_FunctionId = 279;
    pub const kLoadPrivateGetter: Runtime_FunctionId = 280;
    pub const kLoadPrivateSetter: Runtime_FunctionId = 281;
    pub const kNewObject: Runtime_FunctionId = 282;
    pub const kObjectCreate: Runtime_FunctionId = 283;
    pub const kObjectEntries: Runtime_FunctionId = 284;
    pub const kObjectEntriesSkipFastPath: Runtime_FunctionId = 285;
    pub const kObjectGetOwnPropertyNames: Runtime_FunctionId = 286;
    pub const kObjectGetOwnPropertyNamesTryFast: Runtime_FunctionId = 287;
    pub const kObjectHasOwnProperty: Runtime_FunctionId = 288;
    pub const kHasOwnConstDataProperty: Runtime_FunctionId = 289;
    pub const kObjectIsExtensible: Runtime_FunctionId = 290;
    pub const kObjectKeys: Runtime_FunctionId = 291;
    pub const kObjectValues: Runtime_FunctionId = 292;
    pub const kObjectValuesSkipFastPath: Runtime_FunctionId = 293;
    pub const kOptimizeObjectForAddingMultipleProperties: Runtime_FunctionId = 294;
    pub const kSetDataProperties: Runtime_FunctionId = 295;
    pub const kSetFunctionName: Runtime_FunctionId = 296;
    pub const kSetKeyedProperty: Runtime_FunctionId = 297;
    pub const kDefineObjectOwnProperty: Runtime_FunctionId = 298;
    pub const kSetNamedProperty: Runtime_FunctionId = 299;
    pub const kSetOwnPropertyIgnoreAttributes: Runtime_FunctionId = 300;
    pub const kShrinkNameDictionary: Runtime_FunctionId = 301;
    pub const kShrinkSwissNameDictionary: Runtime_FunctionId = 302;
    pub const kToFastProperties: Runtime_FunctionId = 303;
    pub const kToLength: Runtime_FunctionId = 304;
    pub const kToName: Runtime_FunctionId = 305;
    pub const kToNumber: Runtime_FunctionId = 306;
    pub const kToNumeric: Runtime_FunctionId = 307;
    pub const kToObject: Runtime_FunctionId = 308;
    pub const kToString: Runtime_FunctionId = 309;
    pub const kTryMigrateInstance: Runtime_FunctionId = 310;
    pub const kTryMigrateInstanceAndMarkMapAsMigrationTarget: Runtime_FunctionId = 311;
    pub const kSetPrivateMember: Runtime_FunctionId = 312;
    pub const kSwissTableAdd: Runtime_FunctionId = 313;
    pub const kSwissTableAllocate: Runtime_FunctionId = 314;
    pub const kSwissTableDelete: Runtime_FunctionId = 315;
    pub const kSwissTableDetailsAt: Runtime_FunctionId = 316;
    pub const kSwissTableElementsCount: Runtime_FunctionId = 317;
    pub const kSwissTableEquals: Runtime_FunctionId = 318;
    pub const kSwissTableFindEntry: Runtime_FunctionId = 319;
    pub const kSwissTableUpdate: Runtime_FunctionId = 320;
    pub const kSwissTableValueAt: Runtime_FunctionId = 321;
    pub const kSwissTableKeyAt: Runtime_FunctionId = 322;
    pub const kAdd: Runtime_FunctionId = 323;
    pub const kEqual: Runtime_FunctionId = 324;
    pub const kGreaterThan: Runtime_FunctionId = 325;
    pub const kGreaterThanOrEqual: Runtime_FunctionId = 326;
    pub const kLessThan: Runtime_FunctionId = 327;
    pub const kLessThanOrEqual: Runtime_FunctionId = 328;
    pub const kNotEqual: Runtime_FunctionId = 329;
    pub const kStrictEqual: Runtime_FunctionId = 330;
    pub const kStrictNotEqual: Runtime_FunctionId = 331;
    pub const kReferenceEqual: Runtime_FunctionId = 332;
    pub const kEnqueueMicrotask: Runtime_FunctionId = 333;
    pub const kPromiseHookAfter: Runtime_FunctionId = 334;
    pub const kPromiseHookBefore: Runtime_FunctionId = 335;
    pub const kPromiseHookInit: Runtime_FunctionId = 336;
    pub const kPromiseRejectEventFromStack: Runtime_FunctionId = 337;
    pub const kPromiseRevokeReject: Runtime_FunctionId = 338;
    pub const kRejectPromise: Runtime_FunctionId = 339;
    pub const kResolvePromise: Runtime_FunctionId = 340;
    pub const kConstructSuppressedError: Runtime_FunctionId = 341;
    pub const kConstructAggregateErrorHelper: Runtime_FunctionId = 342;
    pub const kConstructInternalAggregateErrorHelper: Runtime_FunctionId = 343;
    pub const kCheckProxyGetSetTrapResult: Runtime_FunctionId = 344;
    pub const kCheckProxyHasTrapResult: Runtime_FunctionId = 345;
    pub const kCheckProxyDeleteTrapResult: Runtime_FunctionId = 346;
    pub const kGetPropertyWithReceiver: Runtime_FunctionId = 347;
    pub const kIsJSProxy: Runtime_FunctionId = 348;
    pub const kJSProxyGetHandler: Runtime_FunctionId = 349;
    pub const kJSProxyGetTarget: Runtime_FunctionId = 350;
    pub const kSetPropertyWithReceiver: Runtime_FunctionId = 351;
    pub const kRegExpBuildIndices: Runtime_FunctionId = 352;
    pub const kRegExpGrowRegExpMatchInfo: Runtime_FunctionId = 353;
    pub const kRegExpExecMultiple: Runtime_FunctionId = 354;
    pub const kRegExpInitializeAndCompile: Runtime_FunctionId = 355;
    pub const kRegExpMatchGlobalAtom: Runtime_FunctionId = 356;
    pub const kRegExpReplaceRT: Runtime_FunctionId = 357;
    pub const kRegExpSplit: Runtime_FunctionId = 358;
    pub const kRegExpStringFromFlags: Runtime_FunctionId = 359;
    pub const kStringReplaceNonGlobalRegExpWithFunction: Runtime_FunctionId = 360;
    pub const kStringSplit: Runtime_FunctionId = 361;
    pub const kRegExpExec: Runtime_FunctionId = 362;
    pub const kRegExpExperimentalOneshotExec: Runtime_FunctionId = 363;
    pub const kThrowConstAssignError: Runtime_FunctionId = 364;
    pub const kThrowUsingAssignError: Runtime_FunctionId = 365;
    pub const kThrowAwaitUsingAssignError: Runtime_FunctionId = 366;
    pub const kDeclareEvalFunction: Runtime_FunctionId = 367;
    pub const kDeclareEvalVar: Runtime_FunctionId = 368;
    pub const kDeclareGlobals: Runtime_FunctionId = 369;
    pub const kDeclareModuleExports: Runtime_FunctionId = 370;
    pub const kDeleteLookupSlot: Runtime_FunctionId = 371;
    pub const kLoadLookupSlot: Runtime_FunctionId = 372;
    pub const kLoadLookupSlotInsideTypeof: Runtime_FunctionId = 373;
    pub const kLoadLookupSlotForCall_Baseline: Runtime_FunctionId = 374;
    pub const kNewClosure: Runtime_FunctionId = 375;
    pub const kNewFunctionContext: Runtime_FunctionId = 376;
    pub const kNewRestParameter: Runtime_FunctionId = 377;
    pub const kNewSloppyArguments: Runtime_FunctionId = 378;
    pub const kNewStrictArguments: Runtime_FunctionId = 379;
    pub const kPushBlockContext: Runtime_FunctionId = 380;
    pub const kPushCatchContext: Runtime_FunctionId = 381;
    pub const kPushWithContext: Runtime_FunctionId = 382;
    pub const kStoreGlobalNoHoleCheckForReplLetOrConst: Runtime_FunctionId = 383;
    pub const kStoreLookupSlot_Sloppy: Runtime_FunctionId = 384;
    pub const kStoreLookupSlot_SloppyHoisting: Runtime_FunctionId = 385;
    pub const kStoreLookupSlot_Strict: Runtime_FunctionId = 386;
    pub const kShadowRealmWrappedFunctionCreate: Runtime_FunctionId = 387;
    pub const kShadowRealmImportValue: Runtime_FunctionId = 388;
    pub const kShadowRealmThrow: Runtime_FunctionId = 389;
    pub const kFlattenString: Runtime_FunctionId = 390;
    pub const kGetSubstitution: Runtime_FunctionId = 391;
    pub const kInternalizeString: Runtime_FunctionId = 392;
    pub const kStringAdd: Runtime_FunctionId = 393;
    pub const kStringAdd_LhsIsStringConstant_Internalize: Runtime_FunctionId = 394;
    pub const kStringAdd_RhsIsStringConstant_Internalize: Runtime_FunctionId = 395;
    pub const kStringBuilderConcat: Runtime_FunctionId = 396;
    pub const kStringCharCodeAt: Runtime_FunctionId = 397;
    pub const kStringCodePointAt: Runtime_FunctionId = 398;
    pub const kStringCompare: Runtime_FunctionId = 399;
    pub const kStringEqual: Runtime_FunctionId = 400;
    pub const kStringEscapeQuotes: Runtime_FunctionId = 401;
    pub const kStringGreaterThan: Runtime_FunctionId = 402;
    pub const kStringGreaterThanOrEqual: Runtime_FunctionId = 403;
    pub const kStringIsWellFormed: Runtime_FunctionId = 404;
    pub const kStringLastIndexOf: Runtime_FunctionId = 405;
    pub const kStringLessThan: Runtime_FunctionId = 406;
    pub const kStringLessThanOrEqual: Runtime_FunctionId = 407;
    pub const kStringMaxLength: Runtime_FunctionId = 408;
    pub const kStringReplaceOneCharWithString: Runtime_FunctionId = 409;
    pub const kStringSubstring: Runtime_FunctionId = 410;
    pub const kStringToArray: Runtime_FunctionId = 411;
    pub const kStringToWellFormed: Runtime_FunctionId = 412;
    pub const kCreatePrivateNameSymbol: Runtime_FunctionId = 413;
    pub const kCreatePrivateBrandSymbol: Runtime_FunctionId = 414;
    pub const kCreatePrivateSymbol: Runtime_FunctionId = 415;
    pub const kSymbolDescriptiveString: Runtime_FunctionId = 416;
    pub const kSymbolIsPrivate: Runtime_FunctionId = 417;
    pub const kAbort: Runtime_FunctionId = 418;
    pub const kAbortCSADcheck: Runtime_FunctionId = 419;
    pub const kAbortJS: Runtime_FunctionId = 420;
    pub const kActiveTierIsIgnition: Runtime_FunctionId = 421;
    pub const kActiveTierIsSparkplug: Runtime_FunctionId = 422;
    pub const kActiveTierIsMaglev: Runtime_FunctionId = 423;
    pub const kActiveTierIsTurbofan: Runtime_FunctionId = 424;
    pub const kAllocateHeapNumberWithValue: Runtime_FunctionId = 425;
    pub const kArrayBufferDetachForceWasm: Runtime_FunctionId = 426;
    pub const kArrayIteratorProtector: Runtime_FunctionId = 427;
    pub const kArraySpeciesProtector: Runtime_FunctionId = 428;
    pub const kAssertNotPeeled: Runtime_FunctionId = 429;
    pub const kAssertPeeled: Runtime_FunctionId = 430;
    pub const kBaselineOsr: Runtime_FunctionId = 431;
    pub const kBenchMaglev: Runtime_FunctionId = 432;
    pub const kBenchTurbofan: Runtime_FunctionId = 433;
    pub const kBigIntMaxBits: Runtime_FunctionId = 434;
    pub const kBlockAt: Runtime_FunctionId = 435;
    pub const kVerifyGetJSBuiltinState: Runtime_FunctionId = 436;
    pub const kClearFunctionFeedback: Runtime_FunctionId = 437;
    pub const kClearMegamorphicStubCache: Runtime_FunctionId = 438;
    pub const kCompileBaseline: Runtime_FunctionId = 439;
    pub const kCompleteInobjectSlackTracking: Runtime_FunctionId = 440;
    pub const kConstructConsString: Runtime_FunctionId = 441;
    pub const kConstructDouble: Runtime_FunctionId = 442;
    pub const kConstructInternalizedString: Runtime_FunctionId = 443;
    pub const kConstructSlicedString: Runtime_FunctionId = 444;
    pub const kConstructThinString: Runtime_FunctionId = 445;
    pub const kConsumeCodeCache: Runtime_FunctionId = 446;
    pub const kCurrentFrameIsTurbofan: Runtime_FunctionId = 447;
    pub const kDebugPrint: Runtime_FunctionId = 448;
    pub const kDebugPrintCppHeapPointerTable: Runtime_FunctionId = 449;
    pub const kDebugPrintCppHeapPointerTableFilterTag: Runtime_FunctionId = 450;
    pub const kDebugPrintExternalPointerTable: Runtime_FunctionId = 451;
    pub const kDebugPrintExternalPointerTableFilterTag: Runtime_FunctionId = 452;
    pub const kDebugPrintGeneric: Runtime_FunctionId = 453;
    pub const kDebugPrintFloat: Runtime_FunctionId = 454;
    pub const kDebugPrintPtr: Runtime_FunctionId = 455;
    pub const kDebugPrintWord: Runtime_FunctionId = 456;
    pub const kDebugTrace: Runtime_FunctionId = 457;
    pub const kDebugTraceMinimal: Runtime_FunctionId = 458;
    pub const kDeoptimizeFunction: Runtime_FunctionId = 459;
    pub const kDisableEagerInlining: Runtime_FunctionId = 460;
    pub const kDisableOptimizationFinalization: Runtime_FunctionId = 461;
    pub const kDisallowCodegenFromStrings: Runtime_FunctionId = 462;
    pub const kDisassembleFunction: Runtime_FunctionId = 463;
    pub const kEnableCodeLoggingForTesting: Runtime_FunctionId = 464;
    pub const kEnsureFeedbackVectorForFunction: Runtime_FunctionId = 465;
    pub const kFinalizeOptimization: Runtime_FunctionId = 466;
    pub const kForceFlush: Runtime_FunctionId = 467;
    pub const kMajorGCForCompilerTesting: Runtime_FunctionId = 468;
    pub const kGetAbstractModuleSource: Runtime_FunctionId = 469;
    pub const kGetBytecode: Runtime_FunctionId = 470;
    pub const kExhaustInterruptBudget: Runtime_FunctionId = 471;
    pub const kGetCallable: Runtime_FunctionId = 472;
    pub const kGetCodeCache: Runtime_FunctionId = 473;
    pub const kGetFeedback: Runtime_FunctionId = 474;
    pub const kGetFunctionForCurrentFrame: Runtime_FunctionId = 475;
    pub const kGetInitializerFunction: Runtime_FunctionId = 476;
    pub const kGetOptimizationStatus: Runtime_FunctionId = 477;
    pub const kGetUndetectable: Runtime_FunctionId = 478;
    pub const kGetWeakCollectionSize: Runtime_FunctionId = 479;
    pub const kGlobalPrint: Runtime_FunctionId = 480;
    pub const kHasCowElements: Runtime_FunctionId = 481;
    pub const kHasDictionaryElements: Runtime_FunctionId = 482;
    pub const kHasDoubleElements: Runtime_FunctionId = 483;
    pub const kHasElementsInALargeObjectSpace: Runtime_FunctionId = 484;
    pub const kHasFastElements: Runtime_FunctionId = 485;
    pub const kHasFastProperties: Runtime_FunctionId = 486;
    pub const kHasFixedBigInt64Elements: Runtime_FunctionId = 487;
    pub const kHasFixedBigUint64Elements: Runtime_FunctionId = 488;
    pub const kHasFixedFloat16Elements: Runtime_FunctionId = 489;
    pub const kHasFixedFloat32Elements: Runtime_FunctionId = 490;
    pub const kHasFixedFloat64Elements: Runtime_FunctionId = 491;
    pub const kHasFixedInt16Elements: Runtime_FunctionId = 492;
    pub const kHasFixedInt32Elements: Runtime_FunctionId = 493;
    pub const kHasFixedInt8Elements: Runtime_FunctionId = 494;
    pub const kHasFixedUint16Elements: Runtime_FunctionId = 495;
    pub const kHasFixedUint32Elements: Runtime_FunctionId = 496;
    pub const kHasFixedUint8ClampedElements: Runtime_FunctionId = 497;
    pub const kHasFixedUint8Elements: Runtime_FunctionId = 498;
    pub const kHasHoleyElements: Runtime_FunctionId = 499;
    pub const kHasObjectElements: Runtime_FunctionId = 500;
    pub const kHasPackedElements: Runtime_FunctionId = 501;
    pub const kHasSloppyArgumentsElements: Runtime_FunctionId = 502;
    pub const kHasSmiElements: Runtime_FunctionId = 503;
    pub const kHasSmiOrObjectElements: Runtime_FunctionId = 504;
    pub const kHaveSameMap: Runtime_FunctionId = 505;
    pub const kHeapObjectVerify: Runtime_FunctionId = 506;
    pub const kICsAreEnabled: Runtime_FunctionId = 507;
    pub const kInLargeObjectSpace: Runtime_FunctionId = 508;
    pub const kInstallBytecode: Runtime_FunctionId = 509;
    pub const kInYoungGeneration: Runtime_FunctionId = 510;
    pub const kIs64Bit: Runtime_FunctionId = 511;
    pub const kIsAtomicsWaitAllowed: Runtime_FunctionId = 512;
    pub const kIsBeingInterpreted: Runtime_FunctionId = 513;
    pub const kIsConcatSpreadableProtector: Runtime_FunctionId = 514;
    pub const kIsConcurrentRecompilationSupported: Runtime_FunctionId = 515;
    pub const kIsDictPropertyConstTrackingEnabled: Runtime_FunctionId = 516;
    pub const kIsEfficiencyModeEnabled: Runtime_FunctionId = 517;
    pub const kIsInPlaceInternalizableString: Runtime_FunctionId = 518;
    pub const kIsInternalizedString: Runtime_FunctionId = 519;
    pub const kStringToCString: Runtime_FunctionId = 520;
    pub const kStringUtf8Value: Runtime_FunctionId = 521;
    pub const kIsUndefinedDoubleEnabled: Runtime_FunctionId = 522;
    pub const kIsMaglevEnabled: Runtime_FunctionId = 523;
    pub const kIsSameHeapObject: Runtime_FunctionId = 524;
    pub const kIsSharedString: Runtime_FunctionId = 525;
    pub const kIsInWritableSharedSpace: Runtime_FunctionId = 526;
    pub const kIsSparkplugEnabled: Runtime_FunctionId = 527;
    pub const kIsTurbofanEnabled: Runtime_FunctionId = 528;
    pub const kIsWasmTieringPredictable: Runtime_FunctionId = 529;
    pub const kMapIteratorProtector: Runtime_FunctionId = 530;
    pub const kNeverOptimizeFunction: Runtime_FunctionId = 531;
    pub const kNewRegExpWithBacktrackLimit: Runtime_FunctionId = 532;
    pub const kNoElementsProtector: Runtime_FunctionId = 533;
    pub const kNotifyContextDisposed: Runtime_FunctionId = 534;
    pub const kSetPriorityBestEffort: Runtime_FunctionId = 535;
    pub const kSetPriorityUserVisible: Runtime_FunctionId = 536;
    pub const kSetPriorityUserBlocking: Runtime_FunctionId = 537;
    pub const kOptimizeMaglevOnNextCall: Runtime_FunctionId = 538;
    pub const kOptimizeFunctionOnNextCall: Runtime_FunctionId = 539;
    pub const kOptimizeOsr: Runtime_FunctionId = 540;
    pub const kPrepareFunctionForOptimization: Runtime_FunctionId = 541;
    pub const kPrintWithNameForAssert: Runtime_FunctionId = 542;
    pub const kPromiseSpeciesProtector: Runtime_FunctionId = 543;
    pub const kRegExpSpeciesProtector: Runtime_FunctionId = 544;
    pub const kRegexpHasBytecode: Runtime_FunctionId = 545;
    pub const kRegexpHasNativeCode: Runtime_FunctionId = 546;
    pub const kRegexpIsUnmodified: Runtime_FunctionId = 547;
    pub const kRegexpQuickCheckRejects: Runtime_FunctionId = 548;
    pub const kRegexpTypeTag: Runtime_FunctionId = 549;
    pub const kResume: Runtime_FunctionId = 550;
    pub const kRunningInSimulator: Runtime_FunctionId = 551;
    pub const kRuntimeEvaluateREPL: Runtime_FunctionId = 552;
    pub const kScheduleGCInStackCheck: Runtime_FunctionId = 553;
    pub const kSerializeDeserializeNow: Runtime_FunctionId = 554;
    pub const kSetAllocationTimeout: Runtime_FunctionId = 555;
    pub const kSetDispatchTableGCInterval: Runtime_FunctionId = 556;
    pub const kSetBatterySaverMode: Runtime_FunctionId = 557;
    pub const kSetForceSlowPath: Runtime_FunctionId = 558;
    pub const kSetIteratorProtector: Runtime_FunctionId = 559;
    pub const kSharedGC: Runtime_FunctionId = 560;
    pub const kShareObject: Runtime_FunctionId = 561;
    pub const kSimulateNewspaceFull: Runtime_FunctionId = 562;
    pub const kStringIsFlat: Runtime_FunctionId = 563;
    pub const kStringIsOneByteRepresentation: Runtime_FunctionId = 564;
    pub const kStringIteratorProtector: Runtime_FunctionId = 565;
    pub const kStringWrapperToPrimitiveProtector: Runtime_FunctionId = 566;
    pub const kSystemBreak: Runtime_FunctionId = 567;
    pub const kTakeHeapSnapshot: Runtime_FunctionId = 568;
    pub const kTraceEnter: Runtime_FunctionId = 569;
    pub const kTraceExit: Runtime_FunctionId = 570;
    pub const kTurbofanStaticAssert: Runtime_FunctionId = 571;
    pub const kAssertEscapeAnalysisElided: Runtime_FunctionId = 572;
    pub const kTypedArraySpeciesProtector: Runtime_FunctionId = 573;
    pub const kWaitForBackgroundOptimization: Runtime_FunctionId = 574;
    pub const kWaitUntilBlocked: Runtime_FunctionId = 575;
    pub const kDeoptimizeNow: Runtime_FunctionId = 576;
    pub const kLeakHole: Runtime_FunctionId = 577;
    pub const kGetHoleNaNLower: Runtime_FunctionId = 578;
    pub const kGetHoleNaNUpper: Runtime_FunctionId = 579;
    pub const kGetHoleNaN: Runtime_FunctionId = 580;
    pub const kGetUndefinedNaN: Runtime_FunctionId = 581;
    pub const kArrayBufferDetach: Runtime_FunctionId = 582;
    pub const kArrayBufferSetDetachKey: Runtime_FunctionId = 583;
    pub const kGrowableSharedArrayBufferByteLength: Runtime_FunctionId = 584;
    pub const kTypedArrayCopyElements: Runtime_FunctionId = 585;
    pub const kTypedArrayGetBuffer: Runtime_FunctionId = 586;
    pub const kTypedArraySet: Runtime_FunctionId = 587;
    pub const kTypedArraySortFast: Runtime_FunctionId = 588;
    pub const kThrowWasmJSPISuspendError: Runtime_FunctionId = 589;
    pub const kThrowWasmFXSuspendError: Runtime_FunctionId = 590;
    pub const kThrowWasmError: Runtime_FunctionId = 591;
    pub const kThrowWasmStackOverflow: Runtime_FunctionId = 592;
    pub const kWasmI32AtomicWait: Runtime_FunctionId = 593;
    pub const kWasmI64AtomicWait: Runtime_FunctionId = 594;
    pub const kWasmManagedObjectWait32: Runtime_FunctionId = 595;
    pub const kWasmManagedObjectWait64: Runtime_FunctionId = 596;
    pub const kWasmManagedObjectWaitRef: Runtime_FunctionId = 597;
    pub const kWasmWaitqueueNew: Runtime_FunctionId = 598;
    pub const kWasmMemoryGrow: Runtime_FunctionId = 599;
    pub const kWasmStackGuard: Runtime_FunctionId = 600;
    pub const kWasmStackGuardLoop: Runtime_FunctionId = 601;
    pub const kWasmThrow: Runtime_FunctionId = 602;
    pub const kWasmReThrow: Runtime_FunctionId = 603;
    pub const kWasmThrowJSTypeError: Runtime_FunctionId = 604;
    pub const kWasmThrowTypeError: Runtime_FunctionId = 605;
    pub const kWasmThrowRangeError: Runtime_FunctionId = 606;
    pub const kWasmThrowDataViewTypeError: Runtime_FunctionId = 607;
    pub const kWasmThrowDataViewDetachedError: Runtime_FunctionId = 608;
    pub const kWasmRefFunc: Runtime_FunctionId = 609;
    pub const kWasmInternalFunctionCreateExternal: Runtime_FunctionId = 610;
    pub const kWasmFunctionTableGet: Runtime_FunctionId = 611;
    pub const kWasmFunctionTableSet: Runtime_FunctionId = 612;
    pub const kWasmTableInit: Runtime_FunctionId = 613;
    pub const kWasmTableCopy: Runtime_FunctionId = 614;
    pub const kWasmTableGrow: Runtime_FunctionId = 615;
    pub const kWasmTableFill: Runtime_FunctionId = 616;
    pub const kWasmJSToWasmObject: Runtime_FunctionId = 617;
    pub const kWasmWasmToJSObject: Runtime_FunctionId = 618;
    pub const kWasmExternConvertAny: Runtime_FunctionId = 619;
    pub const kWasmCompileLazy: Runtime_FunctionId = 620;
    pub const kWasmAllocateFeedbackVector: Runtime_FunctionId = 621;
    pub const kWasmLiftoffDeoptFinish: Runtime_FunctionId = 622;
    pub const kTierUpJSToWasmWrapper: Runtime_FunctionId = 623;
    pub const kIsWasmExternalFunction: Runtime_FunctionId = 624;
    pub const kTierUpWasmToJSWrapper: Runtime_FunctionId = 625;
    pub const kWasmTriggerTierUp: Runtime_FunctionId = 626;
    pub const kWasmDebugBreak: Runtime_FunctionId = 627;
    pub const kWasmAllocateDescriptorStruct: Runtime_FunctionId = 628;
    pub const kWasmArrayCopy: Runtime_FunctionId = 629;
    pub const kWasmArrayNewSegment: Runtime_FunctionId = 630;
    pub const kWasmArrayInitSegment: Runtime_FunctionId = 631;
    pub const kWasmAllocateSuspender: Runtime_FunctionId = 632;
    pub const kWasmSuspended: Runtime_FunctionId = 633;
    pub const kWasmAllocateContinuation: Runtime_FunctionId = 634;
    pub const kClearWasmSuspenderResumeField: Runtime_FunctionId = 635;
    pub const kWasmCastToSpecialPrimitiveArray: Runtime_FunctionId = 636;
    pub const kWasmStringAdd_NoMapCheck_Shared: Runtime_FunctionId = 637;
    pub const kWasmStringNewSegmentWtf8: Runtime_FunctionId = 638;
    pub const kWasmStringNewWtf8: Runtime_FunctionId = 639;
    pub const kWasmStringNewWtf8Array: Runtime_FunctionId = 640;
    pub const kWasmStringNewWtf16: Runtime_FunctionId = 641;
    pub const kWasmStringNewWtf16Array: Runtime_FunctionId = 642;
    pub const kWasmStringConst: Runtime_FunctionId = 643;
    pub const kWasmStringMeasureUtf8: Runtime_FunctionId = 644;
    pub const kWasmStringMeasureWtf8: Runtime_FunctionId = 645;
    pub const kWasmStringEncodeWtf8: Runtime_FunctionId = 646;
    pub const kWasmStringEncodeWtf16: Runtime_FunctionId = 647;
    pub const kWasmStringEncodeWtf8Array: Runtime_FunctionId = 648;
    pub const kWasmStringToUtf8Array: Runtime_FunctionId = 649;
    pub const kWasmStringAsWtf8: Runtime_FunctionId = 650;
    pub const kWasmStringViewWtf8Encode: Runtime_FunctionId = 651;
    pub const kWasmStringViewWtf8Slice: Runtime_FunctionId = 652;
    pub const kWasmStringFromCodePoint: Runtime_FunctionId = 653;
    pub const kWasmStringHash: Runtime_FunctionId = 654;
    pub const kWasmSubstring: Runtime_FunctionId = 655;
    pub const kWasmSubstringShared: Runtime_FunctionId = 656;
    pub const kWasmConfigureAllPrototypes: Runtime_FunctionId = 657;
    pub const kWasmConfigureAllPrototypesOpt: Runtime_FunctionId = 658;
    pub const kDebugCollectWasmCoverage: Runtime_FunctionId = 659;
    pub const kWasmTypeAssertionFailed: Runtime_FunctionId = 660;
    pub const kBuildRefTypeBitfield: Runtime_FunctionId = 661;
    pub const kCheckIsOnCentralStack: Runtime_FunctionId = 662;
    pub const kCountUnoptimizedWasmToJSWrapper: Runtime_FunctionId = 663;
    pub const kDisallowWasmCodegen: Runtime_FunctionId = 664;
    pub const kEstimateCurrentMemoryConsumption: Runtime_FunctionId = 665;
    pub const kFlushLiftoffCode: Runtime_FunctionId = 666;
    pub const kFreezeWasmLazyCompilation: Runtime_FunctionId = 667;
    pub const kGenerateWasmCompilationHints: Runtime_FunctionId = 668;
    pub const kGetWasmExceptionTagId: Runtime_FunctionId = 669;
    pub const kGetWasmExceptionValues: Runtime_FunctionId = 670;
    pub const kGetWasmRecoveredTrapCount: Runtime_FunctionId = 671;
    pub const kHasUnoptimizedWasmToJSWrapper: Runtime_FunctionId = 672;
    pub const kIsLiftoffFunction: Runtime_FunctionId = 673;
    pub const kIsTurboFanFunction: Runtime_FunctionId = 674;
    pub const kIsUncompiledWasmFunction: Runtime_FunctionId = 675;
    pub const kIsWasmCode: Runtime_FunctionId = 676;
    pub const kIsWasmDebugFunction: Runtime_FunctionId = 677;
    pub const kIsWasmPartialOOBWriteNoop: Runtime_FunctionId = 678;
    pub const kIsWasmTrapHandlerEnabled: Runtime_FunctionId = 679;
    pub const kSetWasmCompileControls: Runtime_FunctionId = 680;
    pub const kSetWasmInstantiateControls: Runtime_FunctionId = 681;
    pub const kWasmArray: Runtime_FunctionId = 682;
    pub const kWasmCompiledExportWrappersCount: Runtime_FunctionId = 683;
    pub const kWasmDeoptsExecutedCount: Runtime_FunctionId = 684;
    pub const kWasmDeoptsExecutedForFunction: Runtime_FunctionId = 685;
    pub const kWasmEnterDebugging: Runtime_FunctionId = 686;
    pub const kWasmGenerateRandomModule: Runtime_FunctionId = 687;
    pub const kWasmGetNumberOfInstances: Runtime_FunctionId = 688;
    pub const kWasmLeaveDebugging: Runtime_FunctionId = 689;
    pub const kWasmNumCodeSpaces: Runtime_FunctionId = 690;
    pub const kWasmStruct: Runtime_FunctionId = 691;
    pub const kWasmSwitchToTheCentralStackCount: Runtime_FunctionId = 692;
    pub const kWasmTierUpFunction: Runtime_FunctionId = 693;
    pub const kWasmTraceEnter: Runtime_FunctionId = 694;
    pub const kWasmTraceExit: Runtime_FunctionId = 695;
    pub const kWasmTraceMemory: Runtime_FunctionId = 696;
    pub const kWasmTriggerCodeGC: Runtime_FunctionId = 697;
    pub const kWasmTraceGlobal: Runtime_FunctionId = 698;
    pub const kWasmTriggerTierUpForTesting: Runtime_FunctionId = 699;
    pub const kJSFinalizationRegistryRegisterWeakCellWithUnregisterToken: Runtime_FunctionId = 700;
    pub const kJSWeakRefAddToKeptObjects: Runtime_FunctionId = 701;
    pub const kInlineIncBlockCounter: Runtime_FunctionId = 702;
    pub const kInlineAsyncFunctionAwait: Runtime_FunctionId = 703;
    pub const kInlineAsyncFunctionEnter: Runtime_FunctionId = 704;
    pub const kInlineAsyncFunctionReject: Runtime_FunctionId = 705;
    pub const kInlineAsyncFunctionResolve: Runtime_FunctionId = 706;
    pub const kInlineAsyncGeneratorAwait: Runtime_FunctionId = 707;
    pub const kInlineAsyncGeneratorReject: Runtime_FunctionId = 708;
    pub const kInlineAsyncGeneratorResolve: Runtime_FunctionId = 709;
    pub const kInlineAsyncGeneratorYieldWithAwait: Runtime_FunctionId = 710;
    pub const kInlineCreateJSGeneratorObject: Runtime_FunctionId = 711;
    pub const kInlineGeneratorClose: Runtime_FunctionId = 712;
    pub const kInlineGeneratorGetResumeMode: Runtime_FunctionId = 713;
    pub const kInlineCreateAsyncFromSyncIterator: Runtime_FunctionId = 714;
    pub const kInlineAddLhsIsStringConstantInternalize: Runtime_FunctionId = 715;
    pub const kInlineAddRhsIsStringConstantInternalize: Runtime_FunctionId = 716;
    pub const kInlineGetImportMetaObject: Runtime_FunctionId = 717;
    pub const kInlineCopyDataProperties: Runtime_FunctionId = 718;
    pub const kInlineCopyDataPropertiesWithExcludedPropertiesOnStack: Runtime_FunctionId = 719;
    pub const kInlineCreateDataProperty: Runtime_FunctionId = 720;
    pub const kInlineCreateIterResultObject: Runtime_FunctionId = 721;
    pub const kInlineGeneratorYieldResult: Runtime_FunctionId = 722;
    pub const kInlineDeoptimizeNow: Runtime_FunctionId = 723;
    pub const kNumFunctions: Runtime_FunctionId = 724;

    pub const kNumInlineFunctions: i32 = 22;
}

pub type Runtime_IntrinsicType = u32;
impl Runtime {
    pub const RUNTIME: Runtime_IntrinsicType = 0;
    pub const INLINE: Runtime_IntrinsicType = 1;
}

/// Intrinsic function descriptor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Runtime_Function {
    pub function_id: Runtime_FunctionId,
    pub intrinsic_type: Runtime_IntrinsicType,
    /// The JS name of the function.
    pub name: *const i8,
    /// For RUNTIME functions, this is the C++ entry point.
    /// For INLINE functions this is the C++ entry point of the fall back.
    pub entry: usize,
    /// The number of arguments expected. nargs is -1 if the function takes
    /// a variable number of arguments.
    pub nargs: i8,
    /// Size of result.  Most functions return a single pointer, size 1.
    pub result_size: i8,
}

/// We don't put `can_trigger_gc` in Function, because we need to have static
/// access to this information in the RUNTIME_FUNCTION macro.
pub static Runtime_kCanTriggerGC: rt::Const<[bool; 724]> = rt::Const::new([
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, false, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, false, true, true, true, true, true,
    true, true, true, true, true, true, true, false, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, false, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, false, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, false, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, false, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, false, true, true, true, true, true, false, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true,
    true, true,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeState {
    pub redirected_intrinsic_functions_: unique_ptr_Function_array,
}

impl RuntimeState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_Function_array::__Cr_dtor_1d923(&raw mut (*this).redirected_intrinsic_functions_);
    }

    #[inline]
    pub unsafe fn redirected_intrinsic_functions(this: *mut Self) -> *mut Runtime_Function {
        (*this).redirected_intrinsic_functions_.get()
    }

    #[inline]
    pub unsafe fn set_redirected_intrinsic_functions(
        this: *mut Self,
        redirected_intrinsic_functions: *mut Runtime_Function,
    ) {
        unique_ptr_Function_array::__Cr_reset_T_558_78df3(
            &raw mut (*this).redirected_intrinsic_functions_,
            redirected_intrinsic_functions,
        );
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { redirected_intrinsic_functions_: unique_ptr_Function_array::__Cr_new_435_2f58f() }
    }
}

// ---------------------------------------------------------------------------
// Constants used by interface to runtime functions.

/// A set of bits returned by Runtime_GetOptimizationStatus.
/// These bits must be in sync with bits defined in test/mjsunit/mjsunit.js
pub type OptimizationStatus = i32;
pub mod optimization_status {
    pub const kIsFunction: i32 = 1 << 0;
    pub const kNeverOptimize: i32 = 1 << 1;
    pub const kMaybeDeopted: i32 = 1 << 2;
    pub const kOptimized: i32 = 1 << 3;
    pub const kMaglevved: i32 = 1 << 4;
    pub const kTurboFanned: i32 = 1 << 5;
    pub const kInterpreted: i32 = 1 << 6;
    pub const kMarkedForOptimization: i32 = 1 << 7;
    pub const kMarkedForConcurrentOptimization: i32 = 1 << 8;
    pub const kOptimizingConcurrently: i32 = 1 << 9;
    pub const kIsExecuting: i32 = 1 << 10;
    pub const kTopmostFrameIsTurboFanned: i32 = 1 << 11;
    pub const kLiteMode: i32 = 1 << 12;
    pub const kMarkedForDeoptimization: i32 = 1 << 13;
    pub const kBaseline: i32 = 1 << 14;
    pub const kTopmostFrameIsInterpreted: i32 = 1 << 15;
    pub const kTopmostFrameIsBaseline: i32 = 1 << 16;
    pub const kIsLazy: i32 = 1 << 17;
    pub const kTopmostFrameIsMaglev: i32 = 1 << 18;
    pub const kOptimizeOnNextCallOptimizesToMaglev: i32 = 1 << 19;
    pub const kOptimizeMaglevOptimizesToTurbofan: i32 = 1 << 20;
    pub const kMarkedForMaglevOptimization: i32 = 1 << 21;
    pub const kMarkedForConcurrentMaglevOptimization: i32 = 1 << 22;
}

pub type DebugPrintValueType = u16;
pub mod debug_print_value_type {
    pub const kWord32: u16 = 0;
    pub const kWord64: u16 = 1;
    pub const kFloat32: u16 = 2;
    pub const kFloat64: u16 = 3;
    pub const kTagged: u16 = 4;
}
