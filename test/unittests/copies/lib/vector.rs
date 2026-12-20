//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/comparison.h, third_party/libc++/src/include/__vector/layout.h, third_party/libc++/src/include/__vector/vector.h, third_party/libc++/src/include/__vector/vector_bool.h

use crate::imports::{__libcpp_verbose_abort, assign_move_value};
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::member::BasicMemberGCedConstUntracedMemberTag;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_internal::StrongRootAllocator;
use crate::include::v8_isolate::{Isolate, UseCounterFeature};
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_traced_handle::TracedReference;
use crate::lib::iterator;
use crate::lib::absl::strings::internal::str_split_internal::raw_view;
use crate::lib::algorithm::{
    UnwrapIterImplBoolVectorBitIterator, __copy, __copy_2, copy_n_ptr, equal_str, fill_n, move_ptr_3,
};
use crate::lib::bit_reference::{BitIteratorBool, SpecializedAlgorithmBool, __bit_iterator};
use crate::lib::compare::{CmpUnspecifiedParam, le_2};
use crate::lib::filesystem::path;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{
    WrapIterStringDictionaryEntryPtr, WrapIterStringDictionaryEntryPtr_2, WrapIterStringView, WrapIterStringView_2,
    __wrap_iter, cmp, distance_2, distance_4, eq_wrap_iter_wrap_iter, next, sub_wrap_iter, sub_wrap_iter_ptr_wrap_iter,
};
use crate::lib::json::value::Value;
use crate::lib::list::{ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator, ListVariant};
use crate::lib::map::{MapI32I32PairAllocator, MapValueString};
use crate::lib::memory::{
    AllocatorDestroyRangeReverseElementOfImplCorpusTypeVariantU16,
    AllocatorDestroyRangeReverseElementOfImplCorpusTypeVariantU8, AllocatorDestroyRangeReverseStringDictionaryEntry,
    AllocatorElementOfImplCorpusTypeTupleCopyableAny, AllocatorEphemeronKey, AllocatorStringTuple,
    AllocatorTraitsI32PersistentMap, AllocatorTraitsModuleVectorTuple, AllocatorTraitsObjectTracedReference,
    AllocatorTraitsTupleVariantTupleVariantTupleListTuple, AllocatorTraitsU8TupleListTupleListTupleTuple,
    AllocatorTuple, TempValueStringView, UniquePtrCompactableCustomSpace, UniquePtrCompactableCustomSpaceForSampler,
    UniquePtrCompactableCustomSpace_2, UniquePtrCompactableCustomSpace_3, UniquePtrCustomSpace1, UniquePtrCustomSpace2,
    UniquePtrCustomSpaceBase, UniquePtrCustomSpaceForTest, UniquePtrDefaultCompactableCustomSpace,
    UniquePtrNotCompactableCustomSpace, __allocate_at_least_ref, __temp_value, __uninitialized_allocator_copy,
    allocator, allocator_traits,
};
use crate::lib::span::span;
use crate::lib::split_buffer::{
    SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny, SplitBufferEphemeronKey, SplitBufferList,
    SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny, SplitBufferSizeLayoutCustomSpaceBase,
    SplitBufferSizeLayoutDebugSideTableEntry,
    SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny,
    SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType,
    SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny,
    SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny, SplitBufferSizeLayoutEphemeronKey,
    SplitBufferSizeLayoutGCedBasicMemberAllocator, SplitBufferSizeLayoutI32MapAllocator,
    SplitBufferSizeLayoutI32PersistentMapAllocator, SplitBufferSizeLayoutIRObject, SplitBufferSizeLayoutList,
    SplitBufferSizeLayoutObjectTracedReferenceAllocator, SplitBufferSizeLayoutStringMatcherAllocator,
    SplitBufferSizeLayoutStringTupleAllocatorStringTuple, SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator,
    SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator, SplitBufferSizeLayoutValueAllocator,
    SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator,
    SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator, SplitBufferStringDictionaryEntryAllocator,
    SplitBufferStringTupleAllocator, SplitBufferStringView, __split_buffer,
};
use crate::lib::stdexcept::__throw_length_error_2;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::TreeNodeI32I32;
use crate::lib::tuple::{
    TupleBoolElementOfImplCorpusType, TupleCopyableAnyCopyableAnyTupleCopyableAny,
    TupleCopyableAnyElementOfImplCorpusType_2, TupleCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeCopyableAny_2, TupleElementOfImplCorpusTypeListU8, TupleI32U8U8, TupleI32U8U8Allocator,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, tuple, tuple_2,
};
use crate::lib::utility::{
    PairStringBasicStringConstValue, PairU8SpanTestObject, __exception_guard_noexceptions, __exchange_ptr,
    __exchange_usize, __make_exception_guard, pair,
};
use crate::lib::variant::{VariantI8U16, VariantI8U8, VariantTupleListTupleVariantTupleListTuple};
use crate::lib::vector::{
    VectorASTNodeAllocator, VectorASTNodeOptionalAllocator, VectorAddressType, VectorAllocatedOperand, VectorArrayType,
    VectorBasicBlockPtrMatcherAllocator, VectorBlockAllocator, VectorBlockPtrAllocator, VectorBoolVectorAllocator,
    VectorCachedData, VectorCompileType, VectorCompiledWasmModule, VectorConcurrentAllocationThread,
    VectorConstantOperand, VectorConstructTransactionASTNodeAllocator, VectorConstructTransactionASTNodeTupleAllocator,
    VectorConstructTransactionAddOrSub128, VectorConstructTransactionAddressType,
    VectorConstructTransactionAllocatedOperand, VectorConstructTransactionArchShuffle,
    VectorConstructTransactionBinaryOperation, VectorConstructTransactionBoolTupleAllocator,
    VectorConstructTransactionBoolVectorAllocator, VectorConstructTransactionBoundedLoop,
    VectorConstructTransactionBoundedPartialLoop, VectorConstructTransactionBreakPoint,
    VectorConstructTransactionBreakpointValues, VectorConstructTransactionCompileType,
    VectorConstructTransactionConstantOperand, VectorConstructTransactionCopyableAnyAllocator,
    VectorConstructTransactionCopyableAnyListAllocator, VectorConstructTransactionCopyableAnyListTupleAllocator,
    VectorConstructTransactionCopyableAnyTupleAllocator,
    VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyCopyableAny,
    VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyCopyableAnyTuple,
    VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyTuple,
    VectorConstructTransactionCopyableAnyTupleTupleAllocatorCopyableAny,
    VectorConstructTransactionCopyableAnyTupleTupleAllocatorCopyableAnyTupleTuple,
    VectorConstructTransactionCopyableAnyVariantAllocatorCopyableAny,
    VectorConstructTransactionCopyableAnyVariantAllocatorCopyableAnyListTuple,
    VectorConstructTransactionCustomSpaceIndex, VectorConstructTransactionDebugSideTableEntry,
    VectorConstructTransactionDefaultExportKind, VectorConstructTransactionDriverActionKind,
    VectorConstructTransactionDriverActionSpec, VectorConstructTransactionEdgeKind, VectorConstructTransactionEdgeSpec,
    VectorConstructTransactionElementAccess, VectorConstructTransactionElementOfImplCorpusTypeListAllocator,
    VectorConstructTransactionElementOfImplCorpusTypeTupleAllocator,
    VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorBool,
    VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorCopyableAny,
    VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorCopyableAnyTuple,
    VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny,
    VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeElementOfImplCorpusType,
    VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny,
    VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleElementOfImplCorpusType,
    VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeU8,
    VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorU8ElementOfImplCorpusType,
    VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorU8U8,
    VectorConstructTransactionElementOfImplCorpusTypeTupleListAllocatorElementOfImplCorpusType,
    VectorConstructTransactionElementOfImplCorpusTypeTupleListAllocatorU8,
    VectorConstructTransactionElementOfImplCorpusTypeTupleTupleAllocator,
    VectorConstructTransactionElementOfImplCorpusTypeTupleVariantAllocator,
    VectorConstructTransactionElementOfImplCorpusTypeTupleVariantTupleAllocator,
    VectorConstructTransactionElementOfImplCorpusTypeTupleVariantTupleListAllocator,
    VectorConstructTransactionElementOfImplCorpusTypeTupleVariantTupleListTupleAllocator,
    VectorConstructTransactionElementOfImplCorpusTypeTupleVariantTupleVariantAllocator,
    VectorConstructTransactionElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
    VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorElementOfImplCorpusType,
    VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorI32,
    VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorU32,
    VectorConstructTransactionElementOfImplCorpusTypeVariantTupleAllocator,
    VectorConstructTransactionF32ArrayAllocator16, VectorConstructTransactionF32ArrayAllocator8,
    VectorConstructTransactionF64ArrayAllocator, VectorConstructTransactionF64PairAllocator,
    VectorConstructTransactionF64TupleAllocator, VectorConstructTransactionFieldType,
    VectorConstructTransactionFixedArrayHandleAllocator, VectorConstructTransactionFixedArrayLocalUncheckedAllocator,
    VectorConstructTransactionFlagAndName, VectorConstructTransactionFlagVariantAllocator,
    VectorConstructTransactionFlagVariantTupleAllocator, VectorConstructTransactionFlexibleExternalSourceStreamChunk,
    VectorConstructTransactionFloat32Type, VectorConstructTransactionFloat64Type, VectorConstructTransactionFunction,
    VectorConstructTransactionFunctionId, VectorConstructTransactionFuzzBinopOp,
    VectorConstructTransactionFuzzExtMulPairwiseTree,
    VectorConstructTransactionGCedBasicCrossThreadPersistentAllocatorStrongCrossThreadPersistentPolicy,
    VectorConstructTransactionGCedBasicCrossThreadPersistentAllocatorWeakCrossThreadPersistentPolicy,
    VectorConstructTransactionGCedBasicPersistentAllocator131072,
    VectorConstructTransactionGCedBasicPersistentAllocator8,
    VectorConstructTransactionGCedBasicPersistentAllocatorGCedStrongPersistentPolicy,
    VectorConstructTransactionGCedBasicPersistentAllocatorGCedWeakPersistentPolicy,
    VectorConstructTransactionGenerationLimit, VectorConstructTransactionHeapEntry,
    VectorConstructTransactionI16ArrayAllocator, VectorConstructTransactionI32Allocator,
    VectorConstructTransactionI32ArrayAllocator, VectorConstructTransactionI32ArrayTupleAllocator,
    VectorConstructTransactionI32ListAllocator, VectorConstructTransactionI32ListTupleAllocator,
    VectorConstructTransactionI32MapAllocator, VectorConstructTransactionI32OptionalAllocator,
    VectorConstructTransactionI32RecyclingZoneAllocator, VectorConstructTransactionI32TupleAllocator,
    VectorConstructTransactionI32TupleAllocatorI32, VectorConstructTransactionI32TupleAllocatorI32Tuple,
    VectorConstructTransactionI32TupleAllocatorU8, VectorConstructTransactionI32VectorAllocator,
    VectorConstructTransactionI32VectorDictionaryEntryAllocator, VectorConstructTransactionI32VectorPairAllocator,
    VectorConstructTransactionI32VectorTupleAllocator, VectorConstructTransactionI8Allocator,
    VectorConstructTransactionI8ArrayAllocator, VectorConstructTransactionI8PtrAllocator,
    VectorConstructTransactionI8TupleAllocator, VectorConstructTransactionI8TupleListAllocator,
    VectorConstructTransactionI8VariantAllocator, VectorConstructTransactionI8VariantTupleAllocator,
    VectorConstructTransactionI8VariantTupleListAllocator, VectorConstructTransactionIRObject,
    VectorConstructTransactionInstructionOperand, VectorConstructTransactionJSArray,
    VectorConstructTransactionLastEdgeAndCounterAllocator, VectorConstructTransactionLastEdgeAndCounterVectorAllocator,
    VectorConstructTransactionList, VectorConstructTransactionLoadWithToInt64Extension,
    VectorConstructTransactionMachInst2, VectorConstructTransactionMachineType, VectorConstructTransactionMemoryAccess,
    VectorConstructTransactionMemoryRange, VectorConstructTransactionMicrotaskQueueTestConfig,
    VectorConstructTransactionModuleAllocator, VectorConstructTransactionMutexTestThread,
    VectorConstructTransactionNodePtrAllocator_3, VectorConstructTransactionNodePtrMatcherAllocator,
    VectorConstructTransactionNullability, VectorConstructTransactionNumberFormatSpan,
    VectorConstructTransactionObjectRequest, VectorConstructTransactionObjectTaggedAllocator,
    VectorConstructTransactionObjectTracedReferenceAllocator, VectorConstructTransactionOldLimit,
    VectorConstructTransactionOpKind, VectorConstructTransactionOverflowBinopOp,
    VectorConstructTransactionParameterType, VectorConstructTransactionPositionTableEntry,
    VectorConstructTransactionPrefilter, VectorConstructTransactionPrefilterTreeEntry,
    VectorConstructTransactionPropertyDetails, VectorConstructTransactionPureOperator,
    VectorConstructTransactionRecursionGroup, VectorConstructTransactionRegexp,
    VectorConstructTransactionRegexpDFAEdgeAllocator, VectorConstructTransactionRegexpDFAEdgeVectorAllocator,
    VectorConstructTransactionRegexpDFAState, VectorConstructTransactionScopeType,
    VectorConstructTransactionSharedFlag, VectorConstructTransactionSharedOperator,
    VectorConstructTransactionSharedOperator_2, VectorConstructTransactionShuffleWithZeroInput,
    VectorConstructTransactionSnapshotScopeId, VectorConstructTransactionSourceModuleSpec,
    VectorConstructTransactionStateTransition, VectorConstructTransactionStmtSpec,
    VectorConstructTransactionStrPairAllocatorStr, VectorConstructTransactionStrTupleAllocatorI32,
    VectorConstructTransactionStringDictionaryEntryAllocator,
    VectorConstructTransactionStringDirectHandleUncheckedAllocator,
    VectorConstructTransactionStringHasSubstrMatcherPolymorphicMatcherPairAllocator,
    VectorConstructTransactionStringLocalAllocator, VectorConstructTransactionStringPairAllocatorByteSize,
    VectorConstructTransactionStringPairAllocatorUsize, VectorConstructTransactionStringTupleAllocatorCopyableAny,
    VectorConstructTransactionStringTupleAllocatorStringBasicString,
    VectorConstructTransactionStringTupleAllocatorStringTuple, VectorConstructTransactionStringTupleListAllocator,
    VectorConstructTransactionStringTupleListTupleAllocator, VectorConstructTransactionStringVectorAllocator,
    VectorConstructTransactionStringViewAllocator, VectorConstructTransactionSubType,
    VectorConstructTransactionSwizzleConstants, VectorConstructTransactionSyntheticModuleKind,
    VectorConstructTransactionTestBodyWrapped, VectorConstructTransactionTestCase,
    VectorConstructTransactionTestCaseData, VectorConstructTransactionTestCase_2, VectorConstructTransactionTestCase_3,
    VectorConstructTransactionTestCase_4, VectorConstructTransactionTestClass1,
    VectorConstructTransactionThenSettleKind, VectorConstructTransactionThreadId,
    VectorConstructTransactionTrapHandlerStyle, VectorConstructTransactionTupleListTupleListTupleTupleAllocator,
    VectorConstructTransactionTupleListTupleVariantListTupleAllocator,
    VectorConstructTransactionTupleListTupleVariantTupleListAllocator,
    VectorConstructTransactionTupleVariantTupleListTupleVariantAllocatorElementOfImplCorpusType,
    VectorConstructTransactionTupleVariantTupleVariantTupleListAllocator,
    VectorConstructTransactionTupleVariantTupleVariantTupleTupleAllocator, VectorConstructTransactionU16ArrayAllocator,
    VectorConstructTransactionU16VectorDictionaryEntryAllocator, VectorConstructTransactionU32TupleAllocator,
    VectorConstructTransactionU8ArrayAllocator16, VectorConstructTransactionU8ArrayAllocator32,
    VectorConstructTransactionU8TupleAllocator, VectorConstructTransactionU8TupleListAllocator,
    VectorConstructTransactionU8TupleListTupleAllocator, VectorConstructTransactionU8TupleListTupleListAllocator,
    VectorConstructTransactionU8TupleListTupleListTupleAllocator,
    VectorConstructTransactionU8VectorDictionaryEntryAllocator, VectorConstructTransactionUseCounterFeature,
    VectorConstructTransactionUsizeArrayAllocator12, VectorConstructTransactionUsizeArrayAllocator4,
    VectorConstructTransactionUsizeArrayAllocator8, VectorConstructTransactionUsizeStrongRootAllocator,
    VectorConstructTransactionValType, VectorConstructTransactionValueAllocator,
    VectorConstructTransactionVariantTupleListTupleVariantListAllocator,
    VectorConstructTransactionVariantTupleListTupleVariantTupleAllocator,
    VectorConstructTransactionVariantTupleVariantTupleListTupleAllocator, VectorConstructTransactionWasmCodeRange,
    VectorConstructTransactionWasmValueAllocator, VectorConstructTransactionWord32Type,
    VectorConstructTransactionWord64Type, VectorConstructTransactionWrapperKind,
    VectorConstructTransactionWriteBarrierKind, VectorConstructTransactionYoungLimit,
    VectorConstructTransactionZoneIntAllocator, VectorConsumeCodeCacheTask, VectorCopyableAnyAllocator,
    VectorCopyableAnyTupleTupleAllocatorCopyableAny, VectorCustomSpaceBase, VectorDebugSideTableEntry,
    VectorDefaultExportKind, VectorDeserializeThread, VectorDestroyVectorBoolVectorAllocator,
    VectorDestroyVectorCopyableAnyTupleTupleAllocatorCopyableAny,
    VectorDestroyVectorElementOfImplCorpusTypeTupleAllocatorBool,
    VectorDestroyVectorElementOfImplCorpusTypeTupleAllocatorCopyableAny,
    VectorDestroyVectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny,
    VectorDestroyVectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny,
    VectorDestroyVectorI32Allocator, VectorDestroyVectorI32MapAllocator, VectorDestroyVectorI32TupleAllocatorI32Tuple,
    VectorDestroyVectorI32TupleAllocatorU8, VectorDestroyVectorI8Allocator,
    VectorDestroyVectorModuleVectorTupleAllocator, VectorDestroyVectorStringMapAllocator,
    VectorDestroyVectorStringMatcherAllocator, VectorDestroyVectorStringPairAllocatorValue,
    VectorDestroyVectorTestBodyWrapped, VectorDestroyVectorTupleListTupleListTupleTupleAllocator,
    VectorDestroyVectorU8SpanPairAllocatorTestObject, VectorDestroyVectorU8TupleListTupleListTupleAllocator,
    VectorDestroyVectorValueAllocator, VectorDestroyVectorValueVectorAllocator,
    VectorDestroyVectorVariantTupleListTupleVariantTupleAllocator,
    VectorDestroyVectorVariantTupleVariantTupleListTupleAllocator, VectorDestroyVectorWasmOpcodeFuzzBinopOp,
    VectorDestroyVectorZoneIntAllocator, VectorDriverActionKind, VectorDriverActionSpecAllocator,
    VectorDriverActionSpecVectorAllocator, VectorEdgeKind, VectorEdgeSpecAllocator, VectorEdgeSpecVectorAllocator,
    VectorElementOfImplCorpusTypeTupleAllocatorBool, VectorElementOfImplCorpusTypeTupleAllocatorCopyableAny,
    VectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny,
    VectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny,
    VectorElementOfImplCorpusTypeVariantAllocatorI8U16, VectorElementOfImplCorpusTypeVariantAllocatorI8U8,
    VectorEntryValue, VectorEnvelopeEncoder, VectorEphemeronKey, VectorF32ArrayAllocator16, VectorF32ArrayAllocator8,
    VectorF64ArrayAllocator, VectorF64PairAllocator, VectorFieldTypeAllocator, VectorFieldTypeVectorAllocator,
    VectorFilePathAndData, VectorFixedArrayHandleAllocator, VectorFixedArrayTaggedAllocator, VectorFlagAndName,
    VectorFlags, VectorFlexibleExternalSourceStreamChunk, VectorFloat32, VectorFrame, VectorFunction, VectorFunctionId,
    VectorFunctionTypeAllocator, VectorFunctionTypeVariantAllocator, VectorFuzzBinopOpAllocator,
    VectorFuzzBinopOpVectorAllocator, VectorFuzzExtMulPairwiseTree, VectorFuzzTestFuzzerImplInput,
    VectorGCedBasicCrossThreadPersistentAllocatorStrongCrossThreadPersistentPolicy,
    VectorGCedBasicCrossThreadPersistentAllocatorWeakCrossThreadPersistentPolicy, VectorGCedBasicMemberAllocator,
    VectorGCedBasicPersistentAllocator131072, VectorGCedBasicPersistentAllocator240,
    VectorGCedBasicPersistentAllocator8, VectorGCedBasicPersistentAllocatorGCedStrongPersistentPolicy,
    VectorGCedBasicPersistentAllocatorGCedWeakPersistentPolicy, VectorGenerationLimit, VectorGenericKind,
    VectorHeapGraphEdge, VectorHeapNumberHandleAllocator, VectorI16ArrayAllocator, VectorI32Allocator,
    VectorI32ArrayAllocator, VectorI32MapAllocator, VectorI32MatcherAllocator, VectorI32OptionalAllocator,
    VectorI32PersistentMapAllocator, VectorI32RecyclingZoneAllocator, VectorI32SetAllocator,
    VectorI32SetTupleAllocator, VectorI32TupleAllocator, VectorI32TupleAllocatorI32Tuple, VectorI32TupleAllocatorU8,
    VectorI32VectorDictionaryEntryAllocator, VectorI32VectorPairAllocator, VectorI32VectorTupleAllocator,
    VectorI8Allocator, VectorI8ArrayAllocator32, VectorIRObject, VectorIdentityMapOnClientThread,
    VectorInfiniteLooperThread, VectorInstructionOperand, VectorInternalFieldData, VectorIsolate,
    VectorIsolateAllocatingThread, VectorJSArray, VectorLargeObjectConcurrentAllocationThread,
    VectorLastEdgeAndCounterAllocator, VectorLastEdgeAndCounterVectorAllocator, VectorLayoutBoolVectorAllocator,
    VectorLayoutCopyableAnyAllocator, VectorLayoutCopyableAnyTupleTupleAllocatorCopyableAny,
    VectorLayoutCustomSpaceBase, VectorLayoutDebugSideTableEntry,
    VectorLayoutElementOfImplCorpusTypeTupleAllocatorBool,
    VectorLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAny,
    VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny,
    VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny,
    VectorLayoutElementOfImplCorpusTypeVariantAllocatorI8U16, VectorLayoutElementOfImplCorpusTypeVariantAllocatorI8U8,
    VectorLayoutEphemeronKey, VectorLayoutFieldTypeAllocator, VectorLayoutGCedBasicMemberAllocator,
    VectorLayoutI32Allocator, VectorLayoutI32MapAllocator, VectorLayoutI32PersistentMapAllocator,
    VectorLayoutI32TupleAllocatorI32Tuple, VectorLayoutI32TupleAllocatorU8, VectorLayoutI8Allocator,
    VectorLayoutIRObject, VectorLayoutList, VectorLayoutModuleVectorTupleAllocator,
    VectorLayoutObjectTracedReferenceAllocator, VectorLayoutPath, VectorLayoutStringDictionaryEntryAllocator,
    VectorLayoutStringMapAllocator, VectorLayoutStringMatcherAllocator, VectorLayoutStringPairAllocatorValue,
    VectorLayoutStringTupleAllocatorI8Allocator, VectorLayoutStringViewAllocator, VectorLayoutTestBodyWrapped,
    VectorLayoutTestCaseData, VectorLayoutTupleListTupleListTupleTupleAllocator,
    VectorLayoutU8SpanPairAllocatorTestObject, VectorLayoutU8TupleListTupleListTupleAllocator,
    VectorLayoutUseCounterFeaturePairAllocator, VectorLayoutValTypeAllocator, VectorLayoutValueAllocator,
    VectorLayoutValueVectorAllocator, VectorLayoutVariantTupleListTupleVariantTupleAllocator,
    VectorLayoutVariantTupleVariantTupleListTupleAllocator, VectorLayoutWasmOpcodeFuzzBinopOp, VectorLayoutWasmType,
    VectorLayoutZoneIntAllocator, VectorList, VectorLocationAllocator, VectorMapHandleAllocator, VectorMemoryRange,
    VectorMergeThread, VectorMicrotaskQueueTestConfig, VectorModuleAllocator, VectorModuleGlobalAllocator,
    VectorModuleGraphSpecAllocator, VectorModuleGraphSpecTupleAllocator, VectorModuleVectorAllocator,
    VectorModuleVectorTupleAllocator, VectorMutexTestThread, VectorNodePtrAllocator_4, VectorNodePtrMatcherAllocator,
    VectorNodePtrMatcherAllocator_2, VectorNullability, VectorNumTypeAllocator, VectorNumTypeVariantAllocator,
    VectorObjectRequest, VectorObjectTaggedAllocator, VectorObjectTracedReferenceAllocator, VectorOldLimit,
    VectorOpKind, VectorOperator, VectorParkedThread, VectorPath, VectorPositionTableEntry, VectorPrefilter,
    VectorProgInst, VectorPropertyDetails, VectorRecursionGroupAllocator, VectorRecursionGroupVectorAllocator,
    VectorRefType, VectorRefTypeKind, VectorRegexp, VectorRegexpDFAEdgeAllocator, VectorRuneRange, VectorRunningThread,
    VectorScopeType, VectorSegment, VectorSegmentBase, VectorSharedFixedArrayAllocationThread, VectorSharedFlag,
    VectorSharedLargeOldSpaceAllocationThread, VectorSharedMapSpaceAllocationThread,
    VectorSharedOldSpaceAllocationThread, VectorSharedTrustedLargeObjectSpaceAllocationThread,
    VectorSharedTrustedSpaceAllocationThread, VectorSimd128Allocator, VectorSimd128ArrayAllocator2,
    VectorSimd128ArrayAllocator3, VectorSimd128ArrayAllocator4, VectorSimd128ArrayTupleAllocator,
    VectorSnapshotScopeId, VectorSnapshotSourceScopeDataAllocator, VectorSnapshotSourceScopeDataPtrAllocator_2,
    VectorSourceModuleSpecAllocator, VectorSourceModuleSpecVectorAllocator, VectorStmtSpecAllocator,
    VectorStmtSpecVectorAllocator, VectorStrTupleAllocatorI32, VectorStringDictionaryEntryAllocator,
    VectorStringHandleAllocator, VectorStringHasSubstrMatcherPolymorphicMatcherPairAllocator,
    VectorStringLocalAllocator, VectorStringMapAllocator, VectorStringMatcherAllocator,
    VectorStringPairAllocatorByteSize, VectorStringPairAllocatorUsize, VectorStringPairAllocatorValue,
    VectorStringPtrAllocator, VectorStringTupleAllocatorI8Allocator, VectorStringTupleAllocatorString,
    VectorStringTupleAllocatorU16, VectorStringTupleAllocatorU8, VectorStringViewAllocator, VectorStructType,
    VectorSubTypeAllocator, VectorSubTypePtrAllocator, VectorSubTypeVectorAllocator,
    VectorSyntheticModuleKindAllocator, VectorSyntheticModuleKindVectorAllocator, VectorTestBodyWrapped,
    VectorTestCase, VectorTestCaseData, VectorTestCase_2, VectorTestCase_3, VectorTestCase_4, VectorTestClass1,
    VectorTestInfoPtrAllocator, VectorTestingAssemblerBuffer, VectorThenExportSpec, VectorThenSettleKind,
    VectorThreadId, VectorTokenValue, VectorTrapHandlerStyle, VectorTrustedToSharedTrustedPointerOnClient,
    VectorTryAbortResult, VectorTupleListTupleListTupleTupleAllocator, VectorU16ArrayAllocator,
    VectorU16VectorDictionaryEntryAllocator, VectorU32MatcherAllocator, VectorU32UniquePtrAllocator,
    VectorU8ArrayAllocator16, VectorU8ArrayAllocator32, VectorU8ArrayUniquePtrAllocator, VectorU8MatcherAllocator,
    VectorU8SpanPairAllocatorTestObject, VectorU8SpanPairAllocatorU8, VectorU8TupleListTupleListTupleAllocator,
    VectorU8VectorAllocator, VectorU8VectorDictionaryEntryAllocator, VectorUnrecognizedFlag,
    VectorUseCounterFeaturePairAllocator, VectorUsizeArrayAllocator12, VectorUsizeArrayAllocator4,
    VectorUsizeArrayAllocator8, VectorUsizePairAllocatorI32, VectorValTypeAllocator, VectorValTypeVectorAllocator,
    VectorValueAllocator, VectorValueVectorAllocator, VectorVariantTupleListTupleVariantTupleAllocator,
    VectorVariantTupleVariantTupleListTupleAllocator, VectorVoidPtrAllocator, VectorVoidPtrAllocator_2,
    VectorWasmCodePointer, VectorWasmCodeRange, VectorWasmExportedFunction, VectorWasmOpcode, VectorWasmOpcodeFloat32,
    VectorWasmOpcodeFuzzBinopOp, VectorWasmOpcodeI32, VectorWasmOpcodeSimd128, VectorWasmOpcodeU8, VectorWasmType,
    VectorWrapperKind, VectorWriteBarrierKind, VectorYoungLimit, VectorZoneIntAllocator, __vector_layout_2, vector_2,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::persistent_map::PersistentMap_2;
use crate::src::copies::lib::vector::{VectorBoolAllocator, vector_destroy_vector};
use crate::src::heap::heap::StrongRootAllocatorUsize;
use crate::src::utils::sparse_bit_vector::SparseBitVectorIterator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::lib::algorithm::{__copy_n, move_backward};
use crate::test_::unittests::copies::lib::iterator::distance;
use crate::test_::unittests::copies::lib::memory::{
    __allocate_at_least, __uninitialized_allocator_copy_i32, __uninitialized_allocator_copy_i8,
    __uninitialized_allocator_copy_string_view, __uninitialized_allocator_copy_tuple,
    __uninitialized_allocator_copy_value,
};
use crate::test_::unittests::copies::lib::split_buffer::{
    SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList, SplitBufferTuple,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::EphemeronKey;
use crate::test_::unittests::heap::strong_root_allocator_unittest::StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped;
use crate::test_::unittests::interpreter::source_positions_unittest::TestCaseData;
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, ValType};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorU32FlatHashSetPolicyU32, RawHashSetIteratorU8FlatHashSetPolicy,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{Matcher, MatcherString};
use crate::third_party::inspector_protocol::crdtp::find_by_first_test::TestObject;

#[inline]
pub unsafe fn eq(__x: *const VectorWasmType, __y: *const VectorWasmType) -> bool {
    let sz = VectorWasmType::size(__x);
    sz == VectorWasmType::size(__y)
        && equal_str::<u8>(
            VectorWasmType::begin_const(__x),
            VectorWasmType::end_const(__x),
            VectorWasmType::begin_const(__y),
        )
}

/// Defines `std::vector`'s storage layout and any operations that are affected by a change in the
/// layout.
///
/// `std::vector` can be represented in a variety of ways. Each representation strongly influences
/// the codegen when calling vector operations, which can significantly impact runtime performance
/// and memory utilisation. libc++ provides two alternative layouts for `std::vector`, although only
/// one can be active for an entire binary:
///
///   * pointer-based layout (stable ABI default)
///   * size-based layout (unstable ABI alternative)
///
/// We describe these layouts below. All vector representations have a pointer that points to where
/// the memory is allocated (called `__begin_`).
///
/// **Pointer-based layout**
///
/// The pointer-based layout uses two more pointers in addition to `__begin_`. The second pointer
/// (called `__end_`) points past the end of the part of the buffer that holds valid elements.
/// Another pointer (called `__capacity_`) points past the end of the allocated buffer. The original
/// libc++ `std::vector` implementation only provided the pointer-based layout. libc++ continues to
/// use the pointer-based layout, by default, in order to maintain binary compatibility with
/// existing software.
///
/// The `__end_` pointer has three primary use-cases:
///   * to compute the size of the vector; and
///   * to construct the past-the-end iterator; and
///   * to indicate where the next element should be appended.
///
/// The `__capacity_` is used to compute the capacity of the vector, which lets the vector know how
/// many elements can be added to the vector before a reallocation is necessary.
///
///    __begin_ = 0xE4FD0, __end_ = 0xE4FF0, __capacity_ = 0xE5000
///                 0xE4FD0                             0xE4FF0           0xE5000
///                    v                                   v                 v
///    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
///    | ????????????? |   3174 |   5656 |    648 |    489 | ------ | ------ | ??????????????????? |
///    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
///                    ^                                   ^                 ^
///                __begin_                             __end_          __capacity_
///
///    Figure 1: A visual representation of a pointer-based `std::vector<short>`. This vector has
///    four elements, with the capacity to store six. Boxes with numbers are valid elements within
///    the vector, and boxes with `xx` have been allocated, but aren't being used as elements right
///    now.
///
/// This is the default layout for libc++.
///
/// **Size-based layout**
///
/// The size-based layout uses integers to track its size and capacity, and computes pointers to
/// past-the-end of the valid range and the whole buffer only when it's necessary. Programs using
/// the size-based layout have been measured to yield improved compute and memory performance over
/// the pointer-based layout. Despite these promising measurements, the size-based layout is opt-in,
/// to preserve ABI compatibility with prebuilt binaries. Given the improved performance, we
/// recommend preferring the size-based layout in the absence of such ABI constraints.
///
///    __begin_ = 0xE4FD0, __size_ = 4, __capacity_ = 6
///                 0xE4FD0
///                    v
///    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
///    | ????????????? |   3174 |   5656 |    648 |    489 | ------ | ------ | ??????????????????? |
///    +---------------+--------+--------+--------+--------+--------+--------+---------------------+
///                    ^
///                __begin_
///
///    Figure 2: A visual representation of this a size-based layout. Blank boxes are not a part
///    of the vector's allocated buffer.
///
/// **Class design**
///
/// __vector_layout was designed with the following goals:
///    1. to abstractly represent the buffer's boundaries; and
///    2. to limit the number of `#ifdef` blocks that a reader needs to pass through; and
///    3. given (1) and (2), to have no logically identical components in multiple `#ifdef` clauses.
///
/// To facilitate these goals, there is a single `__vector_layout` definition. Users must choose
/// their vector's layout when libc++ is being configured, so there is no need to manage multiple
/// vector layout types (e.g. `__vector_size_layout`, `__vector_pointer_layout`, etc.). In doing so,
/// we reduce a significant portion of duplicate code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorLayoutTupleVariantTupleListTupleVariantAllocatorList {
    pub __begin: *mut VariantTupleListTupleVariantTupleListTuple,
    pub __size: usize,
    pub __capacity: usize,
}

impl VectorLayoutTupleVariantTupleListTupleVariantAllocatorList {
    /// Cannot be defaulted, since `_LIBCPP_COMPRESSED_PAIR` isn't an aggregate before C++14.
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __begin: std::ptr::null_mut::<VariantTupleListTupleVariantTupleListTuple>(), __size: 0, __capacity: 0 }
    }

    #[inline]
    pub unsafe fn with_a(__a: allocator<VariantTupleListTupleVariantTupleListTuple>) -> Self {
        Self { __begin: std::ptr::null_mut::<VariantTupleListTupleVariantTupleListTuple>(), __size: 0, __capacity: 0 }
    }

    /// Returns a reference to the stored allocator.
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator<VariantTupleListTupleVariantTupleListTuple> {
        &raw mut (*this).__begin as *mut allocator<VariantTupleListTupleVariantTupleListTuple>
    }

    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator<VariantTupleListTupleVariantTupleListTuple> {
        &raw const (*this).__begin as *const allocator<VariantTupleListTupleVariantTupleListTuple>
    }

    /// Returns a pointer to the beginning of the buffer.
    ///
    /// `__begin_ptr()` is not called `data()` because `vector::data()` returns `T*`, but `__begin_`
    /// is allowed to be a fancy pointer.
    #[inline]
    pub unsafe fn __begin_ptr(this: *mut Self) -> *mut VariantTupleListTupleVariantTupleListTuple { (*this).__begin }

    #[inline]
    pub unsafe fn __begin_ptr_const(this: *const Self) -> *const VariantTupleListTupleVariantTupleListTuple {
        (*this).__begin
    }

    /// Tells how many elements are there now that weren't, or with a negative number how many are gone.
    #[inline]
    pub unsafe fn __change_size(this: *mut Self, __more: isize) {
        (*this).__size = (*this).__size.wrapping_add(__more as usize);
    }

    #[inline]
    pub unsafe fn new_move(__other: *mut Self) -> Self {
        Self {
            __begin: __exchange_ptr::<VariantTupleListTupleVariantTupleListTuple>(
                &raw mut (*__other).__begin,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            __size: __exchange_usize(&raw mut (*__other).__size, 0),
            __capacity: __exchange_usize(&raw mut (*__other).__capacity, 0),
        }
    }

    /// Sets the member pointing to the first element in the vector to `__new_begin`, the member used
    /// to obtain the vector's bound to the equivalent of `__new_size`, and the member that represents
    /// the vector's capacity to the equivalent to `__new_capacity`.
    #[inline]
    pub unsafe fn __set_layout(
        this: *mut Self,
        __new_begin: *mut VariantTupleListTupleVariantTupleListTuple,
        __new_size: usize,
        __new_capacity: usize,
    ) {
        (*this).__begin = __new_begin;
        (*this).__size = __new_size;
        (*this).__capacity = __new_capacity;
    }

    /// Sets the member used to obtain the vector's bound to the equivalent of `__ptr`.
    #[inline]
    pub unsafe fn __set_bound_using_pointer(this: *mut Self, __ptr: *mut VariantTupleListTupleVariantTupleListTuple) {
        (*this).__size = rt::ptr_diff(__ptr, (*this).__begin) as usize;
    }

    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __buffer: *mut SplitBufferTuple) {
        SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList::__relocate(
            __buffer as *mut SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }

    #[inline]
    pub unsafe fn __size(this: *const Self) -> usize { (*this).__size }

    #[inline]
    pub unsafe fn __capacity(this: *const Self) -> usize { (*this).__capacity }

    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size == 0 }

    #[inline]
    pub unsafe fn __end_ptr(this: *mut Self) -> *mut VariantTupleListTupleVariantTupleListTuple {
        (*this).__begin.add((*this).__size)
    }

    #[inline]
    pub unsafe fn __end_ptr_const(this: *const Self) -> *const VariantTupleListTupleVariantTupleListTuple {
        (*this).__begin.add((*this).__size)
    }
}

impl VectorLayoutI32MapAllocator {
    #[inline]
    pub unsafe fn __relocate_i32(this: *mut Self, __buffer: *mut __split_buffer<MapI32I32PairAllocator>) {
        SplitBufferSizeLayoutI32MapAllocator::__relocate_i32(
            __buffer as *mut SplitBufferSizeLayoutI32MapAllocator,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny {
    #[inline]
    pub unsafe fn __relocate_element_of_impl_corpus_type(
        this: *mut Self,
        __buffer: *mut __split_buffer<TupleCopyableAnyElementOfImplCorpusType_2>,
    ) {
        SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::__relocate_element_of_impl_corpus_type(__buffer as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny, &raw mut (*this).__begin, &raw mut (*this).__size, &raw mut (*this).__capacity);
    }
}

impl VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny {
    #[inline]
    pub unsafe fn __relocate_element_of_impl_corpus_type(
        this: *mut Self,
        __buffer: *mut SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny,
    ) {
        SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny::__relocate_element_of_impl_corpus_type(__buffer as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny, &raw mut (*this).__begin, &raw mut (*this).__size, &raw mut (*this).__capacity);
    }
}

impl VectorLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAny {
    #[inline]
    pub unsafe fn __relocate_element_of_impl_corpus_type(
        this: *mut Self,
        __buffer: *mut __split_buffer<TupleElementOfImplCorpusTypeCopyableAny_2>,
    ) {
        SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType::__relocate_element_of_impl_corpus_type(__buffer as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType, &raw mut (*this).__begin, &raw mut (*this).__size, &raw mut (*this).__capacity);
    }
}

impl VectorLayoutElementOfImplCorpusTypeTupleAllocatorBool {
    #[inline]
    pub unsafe fn __relocate_element_of_impl_corpus_type(
        this: *mut Self,
        __buffer: *mut __split_buffer<TupleCopyableAnyTupleCopyableAny>,
    ) {
        SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny::__relocate_element_of_impl_corpus_type(__buffer as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny, &raw mut (*this).__begin, &raw mut (*this).__size, &raw mut (*this).__capacity);
    }
}

impl VectorLayoutU8TupleListTupleListTupleAllocator {
    #[inline]
    pub unsafe fn __relocate_u8_tuple_list_tuple_list_tuple(
        this: *mut Self,
        __buffer: *mut __split_buffer<TupleElementOfImplCorpusTypeListU8>,
    ) {
        SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator::__relocate_u8(
            __buffer as *mut SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl VectorLayoutList {
    #[inline]
    pub unsafe fn __relocate_tuple_list_tuple_variant_tuple_list_tuple(
        this: *mut Self,
        __buffer: *mut SplitBufferList,
    ) {
        SplitBufferSizeLayoutList::__relocate_list(
            __buffer as *mut SplitBufferSizeLayoutList,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl VectorLayoutVariantTupleVariantTupleListTupleAllocator {
    #[inline]
    pub unsafe fn __relocate_tuple_variant_tuple_variant_tuple_list_tuple(
        this: *mut Self,
        __buffer: *mut __split_buffer<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>>,
    ) {
        SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator::__relocate_variant_tuple_variant_tuple_list_tuple___split_buffer(__buffer as *mut SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator, &raw mut (*this).__begin, &raw mut (*this).__size, &raw mut (*this).__capacity);
    }
}

impl VectorLayoutCopyableAnyTupleTupleAllocatorCopyableAny {
    #[inline]
    pub unsafe fn __relocate_copyable_any(
        this: *mut Self,
        __buffer: *mut __split_buffer<TupleCopyableAnyCopyableAnyTupleCopyableAny>,
    ) {
        SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny::__relocate_copyable_any(
            __buffer as *mut SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl VectorLayoutTupleListTupleListTupleTupleAllocator {
    #[inline]
    pub unsafe fn __relocate_u8_tuple_list_tuple_list_tuple_tuple(
        this: *mut Self,
        __buffer: *mut __split_buffer<tuple<TupleElementOfImplCorpusTypeListU8>>,
    ) {
        SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator::__relocate_tuple(
            __buffer as *mut SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl VectorLayoutVariantTupleListTupleVariantTupleAllocator {
    #[inline]
    pub unsafe fn __relocate_tuple_variant_tuple_list_tuple_variant_tuple(
        this: *mut Self,
        __buffer: *mut __split_buffer<TupleBoolElementOfImplCorpusType>,
    ) {
        SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator::__relocate_variant_tuple_list_tuple_variant_tuple___split_buffer(__buffer as *mut SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator, &raw mut (*this).__begin, &raw mut (*this).__size, &raw mut (*this).__capacity);
    }
}

impl VectorLayoutStringMatcherAllocator {
    #[inline]
    pub unsafe fn __relocate_string_matcher(this: *mut Self, __buffer: *mut __split_buffer<MatcherString>) {
        SplitBufferSizeLayoutStringMatcherAllocator::__relocate_string_matcher_split_buffer(
            __buffer as *mut SplitBufferSizeLayoutStringMatcherAllocator,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl VectorLayoutValueAllocator {
    #[inline]
    pub unsafe fn __relocate_with_pivot_value(
        this: *mut Self,
        __buffer: *mut __split_buffer<Value>,
        __pivot: *mut Value,
    ) -> *mut Value {
        let result = SplitBufferSizeLayoutValueAllocator::__relocate_with_pivot_value(
            __buffer as *mut SplitBufferSizeLayoutValueAllocator,
            __pivot,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTupleVariantTupleListTupleVariantAllocatorList {
    pub __layout: VectorLayoutTupleVariantTupleListTupleVariantAllocatorList,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorDestroyVectorElementOfImplCorpusTypeVariantAllocatorI8U8 {
    pub __vec: *mut VectorElementOfImplCorpusTypeVariantAllocatorI8U8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorDestroyVectorElementOfImplCorpusTypeVariantAllocatorI8U16 {
    pub __vec: *mut VectorElementOfImplCorpusTypeVariantAllocatorI8U16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorDestroyVectorTupleVariantTupleListTupleVariantAllocatorList {
    pub __vec: *mut VectorTupleVariantTupleListTupleVariantAllocatorList,
}

impl VectorDestroyVectorElementOfImplCorpusTypeVariantAllocatorI8U8 {
    #[inline]
    pub unsafe fn new(__vec: *mut VectorElementOfImplCorpusTypeVariantAllocatorI8U8) -> Self { Self { __vec } }

    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !VectorLayoutElementOfImplCorpusTypeVariantAllocatorI8U8::__begin_ptr(&raw mut (*(*this).__vec).__layout)
            .is_null()
        {
            VectorElementOfImplCorpusTypeVariantAllocatorI8U8::clear_2((*this).__vec);
            allocator_traits::<allocator<VariantI8U8>>::deallocate::<VariantI8U8>(
                VectorLayoutElementOfImplCorpusTypeVariantAllocatorI8U8::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutElementOfImplCorpusTypeVariantAllocatorI8U8::__begin_ptr(
                    &raw mut (*(*this).__vec).__layout,
                ),
                VectorElementOfImplCorpusTypeVariantAllocatorI8U8::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorElementOfImplCorpusTypeVariantAllocatorI8U16 {
    #[inline]
    pub unsafe fn new(__vec: *mut VectorElementOfImplCorpusTypeVariantAllocatorI8U16) -> Self { Self { __vec } }

    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !VectorLayoutElementOfImplCorpusTypeVariantAllocatorI8U16::__begin_ptr(&raw mut (*(*this).__vec).__layout)
            .is_null()
        {
            VectorElementOfImplCorpusTypeVariantAllocatorI8U16::clear_2((*this).__vec);
            allocator_traits::<allocator<VariantI8U16>>::deallocate::<VariantI8U16>(
                VectorLayoutElementOfImplCorpusTypeVariantAllocatorI8U16::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutElementOfImplCorpusTypeVariantAllocatorI8U16::__begin_ptr(
                    &raw mut (*(*this).__vec).__layout,
                ),
                VectorElementOfImplCorpusTypeVariantAllocatorI8U16::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorTupleVariantTupleListTupleVariantAllocatorList {
    #[inline]
    pub unsafe fn new(__vec: *mut VectorTupleVariantTupleListTupleVariantAllocatorList) -> Self { Self { __vec } }

    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__begin_ptr(&raw mut (*(*this).__vec).__layout)
            .is_null()
        {
            VectorTupleVariantTupleListTupleVariantAllocatorList::clear((*this).__vec);
            allocator_traits::<allocator<VariantTupleListTupleVariantTupleListTuple>>::deallocate::<
                VariantTupleListTupleVariantTupleListTuple,
            >(
                VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__begin_ptr(
                    &raw mut (*(*this).__vec).__layout,
                ),
                VectorTupleVariantTupleListTupleVariantAllocatorList::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorValueAllocator {
    #[inline]
    pub unsafe fn call_value(this: *mut Self) {
        if !VectorLayoutValueAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorValueAllocator::clear_value((*this).__vec);
            allocator_traits::<allocator<Value>>::deallocate::<Value>(
                VectorLayoutValueAllocator::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutValueAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorValueAllocator::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorTestBodyWrapped {
    #[inline]
    pub unsafe fn call_test_body_wrapped(this: *mut Self) {
        if !VectorLayoutTestBodyWrapped::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorTestBodyWrapped::clear((*this).__vec);
            allocator_traits::<StrongRootAllocator<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped>>::deallocate_strong_root_allocator_ref(VectorLayoutTestBodyWrapped::__alloc(&raw mut (*(*this).__vec).__layout), VectorLayoutTestBodyWrapped::__begin_ptr(&raw mut (*(*this).__vec).__layout), VectorTestBodyWrapped::capacity((*this).__vec));
        }
    }
}

impl VectorDestroyVectorZoneIntAllocator {
    #[inline]
    pub unsafe fn call_i32(this: *mut Self) {
        if !VectorLayoutZoneIntAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorZoneIntAllocator::clear((*this).__vec);
        }
    }
}

impl VectorDestroyVectorI32MapAllocator {
    #[inline]
    pub unsafe fn call_i32_map(this: *mut Self) {
        if !VectorLayoutI32MapAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorI32MapAllocator::clear_i32_map((*this).__vec);
            allocator_traits::<allocator<MapI32I32PairAllocator>>::deallocate::<MapI32I32PairAllocator>(
                VectorLayoutI32MapAllocator::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutI32MapAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorI32MapAllocator::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorStringMapAllocator {
    #[inline]
    pub unsafe fn call_string_map(this: *mut Self) {
        if !VectorLayoutStringMapAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorStringMapAllocator::clear_string_map((*this).__vec);
            allocator_traits::<allocator<MapValueString>>::deallocate::<MapValueString>(
                VectorLayoutStringMapAllocator::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutStringMapAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorStringMapAllocator::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorU8SpanPairAllocatorTestObject {
    #[inline]
    pub unsafe fn call_u8_span_pair(this: *mut Self) {
        if !VectorLayoutU8SpanPairAllocatorTestObject::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorU8SpanPairAllocatorTestObject::clear_u8_span_pair((*this).__vec);
            allocator_traits::<allocator<PairU8SpanTestObject>>::deallocate::<PairU8SpanTestObject>(
                VectorLayoutU8SpanPairAllocatorTestObject::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutU8SpanPairAllocatorTestObject::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorU8SpanPairAllocatorTestObject::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorStringPairAllocatorValue {
    #[inline]
    pub unsafe fn call_string_pair(this: *mut Self) {
        if !VectorLayoutStringPairAllocatorValue::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorStringPairAllocatorValue::clear_string_pair((*this).__vec);
            allocator_traits::<allocator<PairStringBasicStringConstValue>>::deallocate::<PairStringBasicStringConstValue>(
                VectorLayoutStringPairAllocatorValue::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutStringPairAllocatorValue::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorStringPairAllocatorValue::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type(this: *mut Self) {
        if !VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::__begin_ptr(
            &raw mut (*(*this).__vec).__layout,
        )
        .is_null()
        {
            VectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::clear_element_of_impl_corpus_type((*this).__vec);
            allocator_traits::<allocator<TupleCopyableAnyElementOfImplCorpusType_2>>::deallocate::<
                TupleCopyableAnyElementOfImplCorpusType_2,
            >(
                VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::__alloc(
                    &raw mut (*(*this).__vec).__layout,
                ),
                VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::__begin_ptr(
                    &raw mut (*(*this).__vec).__layout,
                ),
                VectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::capacity(
                    (*this).__vec,
                ),
            );
        }
    }
}

impl VectorDestroyVectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type(this: *mut Self) {
        if !VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny::__begin_ptr(
            &raw mut (*(*this).__vec).__layout,
        )
        .is_null()
        {
            VectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny::clear_element_of_impl_corpus_type((*this).__vec);
            allocator_traits::<AllocatorElementOfImplCorpusTypeTupleCopyableAny>::deallocate::<
                tuple_2<ElementOfImplCorpusType, CopyableAny>,
            >(
                VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny::__alloc(
                    &raw mut (*(*this).__vec).__layout,
                ),
                VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny::__begin_ptr(
                    &raw mut (*(*this).__vec).__layout,
                ),
                VectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorElementOfImplCorpusTypeTupleAllocatorCopyableAny {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type(this: *mut Self) {
        if !VectorLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAny::__begin_ptr(
            &raw mut (*(*this).__vec).__layout,
        )
        .is_null()
        {
            VectorElementOfImplCorpusTypeTupleAllocatorCopyableAny::clear_element_of_impl_corpus_type((*this).__vec);
            allocator_traits::<allocator<TupleElementOfImplCorpusTypeCopyableAny_2>>::deallocate::<
                TupleElementOfImplCorpusTypeCopyableAny_2,
            >(
                VectorLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAny::__alloc(
                    &raw mut (*(*this).__vec).__layout,
                ),
                VectorLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAny::__begin_ptr(
                    &raw mut (*(*this).__vec).__layout,
                ),
                VectorElementOfImplCorpusTypeTupleAllocatorCopyableAny::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorElementOfImplCorpusTypeTupleAllocatorBool {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type(this: *mut Self) {
        if !VectorLayoutElementOfImplCorpusTypeTupleAllocatorBool::__begin_ptr(&raw mut (*(*this).__vec).__layout)
            .is_null()
        {
            VectorElementOfImplCorpusTypeTupleAllocatorBool::clear_element_of_impl_corpus_type((*this).__vec);
            allocator_traits::<allocator<TupleCopyableAnyTupleCopyableAny>>::deallocate::<
                TupleCopyableAnyTupleCopyableAny,
            >(
                VectorLayoutElementOfImplCorpusTypeTupleAllocatorBool::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutElementOfImplCorpusTypeTupleAllocatorBool::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorElementOfImplCorpusTypeTupleAllocatorBool::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorI32TupleAllocatorI32Tuple {
    #[inline]
    pub unsafe fn call_i32_tuple(this: *mut Self) {
        if !VectorLayoutI32TupleAllocatorI32Tuple::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorI32TupleAllocatorI32Tuple::clear_i32_tuple((*this).__vec);
            allocator_traits::<allocator<TupleI32U8U8>>::deallocate::<TupleI32U8U8>(
                VectorLayoutI32TupleAllocatorI32Tuple::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutI32TupleAllocatorI32Tuple::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorI32TupleAllocatorI32Tuple::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorI32TupleAllocatorU8 {
    #[inline]
    pub unsafe fn call_i32_tuple(this: *mut Self) {
        if !VectorLayoutI32TupleAllocatorU8::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorI32TupleAllocatorU8::clear_i32_tuple((*this).__vec);
            allocator_traits::<allocator<TupleI32U8U8Allocator>>::deallocate::<TupleI32U8U8Allocator>(
                VectorLayoutI32TupleAllocatorU8::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutI32TupleAllocatorU8::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorI32TupleAllocatorU8::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorU8TupleListTupleListTupleAllocator {
    #[inline]
    pub unsafe fn call_u8_tuple_list_tuple_list_tuple(this: *mut Self) {
        if !VectorLayoutU8TupleListTupleListTupleAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorU8TupleListTupleListTupleAllocator::clear_u8_tuple_list_tuple_list_tuple((*this).__vec);
            allocator_traits::<allocator<TupleElementOfImplCorpusTypeListU8>>::deallocate::<
                TupleElementOfImplCorpusTypeListU8,
            >(
                VectorLayoutU8TupleListTupleListTupleAllocator::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutU8TupleListTupleListTupleAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorU8TupleListTupleListTupleAllocator::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorVariantTupleVariantTupleListTupleAllocator {
    #[inline]
    pub unsafe fn call_tuple_variant_tuple_variant_tuple_list_tuple(this: *mut Self) {
        if !VectorLayoutVariantTupleVariantTupleListTupleAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout)
            .is_null()
        {
            VectorVariantTupleVariantTupleListTupleAllocator::clear_tuple_variant_tuple_variant_tuple_list_tuple(
                (*this).__vec,
            );
            AllocatorTraitsTupleVariantTupleVariantTupleListTuple::deallocate::<
                tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
            >(
                VectorLayoutVariantTupleVariantTupleListTupleAllocator::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutVariantTupleVariantTupleListTupleAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorVariantTupleVariantTupleListTupleAllocator::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorCopyableAnyTupleTupleAllocatorCopyableAny {
    #[inline]
    pub unsafe fn call_copyable_any(this: *mut Self) {
        if !VectorLayoutCopyableAnyTupleTupleAllocatorCopyableAny::__begin_ptr(&raw mut (*(*this).__vec).__layout)
            .is_null()
        {
            VectorCopyableAnyTupleTupleAllocatorCopyableAny::clear_copyable_any((*this).__vec);
            allocator_traits::<allocator<TupleCopyableAnyCopyableAnyTupleCopyableAny>>::deallocate::<
                TupleCopyableAnyCopyableAnyTupleCopyableAny,
            >(
                VectorLayoutCopyableAnyTupleTupleAllocatorCopyableAny::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutCopyableAnyTupleTupleAllocatorCopyableAny::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorCopyableAnyTupleTupleAllocatorCopyableAny::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorTupleListTupleListTupleTupleAllocator {
    #[inline]
    pub unsafe fn call_u8_tuple_list_tuple_list_tuple_tuple(this: *mut Self) {
        if !VectorLayoutTupleListTupleListTupleTupleAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null()
        {
            VectorTupleListTupleListTupleTupleAllocator::clear_u8_tuple_list_tuple_list_tuple_tuple((*this).__vec);
            AllocatorTraitsU8TupleListTupleListTupleTuple::deallocate::<tuple<TupleElementOfImplCorpusTypeListU8>>(
                VectorLayoutTupleListTupleListTupleTupleAllocator::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutTupleListTupleListTupleTupleAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorTupleListTupleListTupleTupleAllocator::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorVariantTupleListTupleVariantTupleAllocator {
    #[inline]
    pub unsafe fn call_tuple_variant_tuple_list_tuple_variant_tuple(this: *mut Self) {
        if !VectorLayoutVariantTupleListTupleVariantTupleAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout)
            .is_null()
        {
            VectorVariantTupleListTupleVariantTupleAllocator::clear_tuple_variant_tuple_list_tuple_variant_tuple(
                (*this).__vec,
            );
            allocator_traits::<allocator<TupleBoolElementOfImplCorpusType>>::deallocate::<
                TupleBoolElementOfImplCorpusType,
            >(
                VectorLayoutVariantTupleListTupleVariantTupleAllocator::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutVariantTupleListTupleVariantTupleAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorVariantTupleListTupleVariantTupleAllocator::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorModuleVectorTupleAllocator {
    #[inline]
    pub unsafe fn call_module(this: *mut Self) {
        if !VectorLayoutModuleVectorTupleAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorModuleVectorTupleAllocator::clear_module((*this).__vec);
            AllocatorTraitsModuleVectorTuple::deallocate::<tuple<VectorModuleAllocator>>(
                VectorLayoutModuleVectorTupleAllocator::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutModuleVectorTupleAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorModuleVectorTupleAllocator::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorWasmOpcodeFuzzBinopOp {
    #[inline]
    pub unsafe fn call_wasm_opcode(this: *mut Self) {
        if !VectorLayoutWasmOpcodeFuzzBinopOp::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorWasmOpcodeFuzzBinopOp::clear_wasm_opcode((*this).__vec);
            allocator_traits::<allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>::deallocate::<
                TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
            >(
                VectorLayoutWasmOpcodeFuzzBinopOp::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutWasmOpcodeFuzzBinopOp::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorWasmOpcodeFuzzBinopOp::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorValueVectorAllocator {
    #[inline]
    pub unsafe fn call_value_vector(this: *mut Self) {
        if !VectorLayoutValueVectorAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorValueVectorAllocator::clear_value_vector((*this).__vec);
            allocator_traits::<allocator<VectorValueAllocator>>::deallocate::<VectorValueAllocator>(
                VectorLayoutValueVectorAllocator::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutValueVectorAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorValueVectorAllocator::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorStringMatcherAllocator {
    #[inline]
    pub unsafe fn call_string_matcher(this: *mut Self) {
        if !VectorLayoutStringMatcherAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorStringMatcherAllocator::clear_string_matcher((*this).__vec);
            allocator_traits::<allocator<MatcherString>>::deallocate::<MatcherString>(
                VectorLayoutStringMatcherAllocator::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutStringMatcherAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorStringMatcherAllocator::capacity((*this).__vec),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorI8U8 {
    pub __v: *mut VectorElementOfImplCorpusTypeVariantAllocatorI8U8,
    pub __pos: *mut VariantI8U8,
    pub __new_end: *const VariantI8U8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorI8U16 {
    pub __v: *mut VectorElementOfImplCorpusTypeVariantAllocatorI8U16,
    pub __pos: *mut VariantI8U16,
    pub __new_end: *const VariantI8U16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorConstructTransactionTupleVariantTupleListTupleVariantAllocatorList {
    pub __v: *mut VectorTupleVariantTupleListTupleVariantAllocatorList,
    pub __pos: *mut VariantTupleListTupleVariantTupleListTuple,
    pub __new_end: *const VariantTupleListTupleVariantTupleListTuple,
}

impl VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorI8U8 {
    #[inline]
    pub unsafe fn new(__v: *mut VectorElementOfImplCorpusTypeVariantAllocatorI8U8, __n: usize) -> Self {
        let mut this = Self {
            __v,
            __pos: VectorLayoutElementOfImplCorpusTypeVariantAllocatorI8U8::__end_ptr(&raw mut (*__v).__layout),
            __new_end: std::ptr::null::<VariantI8U8>(),
        };
        this.__new_end = this.__pos.add(__n);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorLayoutElementOfImplCorpusTypeVariantAllocatorI8U8::__set_bound_using_pointer(
            &raw mut (*(*this).__v).__layout,
            (*this).__pos,
        );
    }
}

impl VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorI8U16 {
    #[inline]
    pub unsafe fn new(__v: *mut VectorElementOfImplCorpusTypeVariantAllocatorI8U16, __n: usize) -> Self {
        let mut this = Self {
            __v,
            __pos: VectorLayoutElementOfImplCorpusTypeVariantAllocatorI8U16::__end_ptr(&raw mut (*__v).__layout),
            __new_end: std::ptr::null::<VariantI8U16>(),
        };
        this.__new_end = this.__pos.add(__n);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorLayoutElementOfImplCorpusTypeVariantAllocatorI8U16::__set_bound_using_pointer(
            &raw mut (*(*this).__v).__layout,
            (*this).__pos,
        );
    }
}

impl VectorConstructTransactionTupleVariantTupleListTupleVariantAllocatorList {
    #[inline]
    pub unsafe fn new(__v: *mut VectorTupleVariantTupleListTupleVariantAllocatorList, __n: usize) -> Self {
        let mut this = Self {
            __v,
            __pos: VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__end_ptr(&raw mut (*__v).__layout),
            __new_end: std::ptr::null::<VariantTupleListTupleVariantTupleListTuple>(),
        };
        this.__new_end = this.__pos.add(__n);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__set_bound_using_pointer(
            &raw mut (*(*this).__v).__layout,
            (*this).__pos,
        );
    }
}

impl rt::Destroy for VectorConstructTransactionGenerationLimit {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionGenerationLimit) {
        VectorConstructTransactionGenerationLimit::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionValueAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionValueAllocator) {
        VectorConstructTransactionValueAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionLastEdgeAndCounterAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionLastEdgeAndCounterAllocator) {
        VectorConstructTransactionLastEdgeAndCounterAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionOldLimit {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionOldLimit) {
        VectorConstructTransactionOldLimit::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTestCase) {
        VectorConstructTransactionTestCase::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTestCase_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTestCase_2) {
        VectorConstructTransactionTestCase_2::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTestCase_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTestCase_3) {
        VectorConstructTransactionTestCase_3::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTestCase_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTestCase_4) {
        VectorConstructTransactionTestCase_4::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTestBodyWrapped {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTestBodyWrapped) {
        VectorConstructTransactionTestBodyWrapped::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionYoungLimit {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionYoungLimit) {
        VectorConstructTransactionYoungLimit::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI8PtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8PtrAllocator) {
        VectorConstructTransactionI8PtrAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCustomSpaceIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCustomSpaceIndex) {
        VectorConstructTransactionCustomSpaceIndex::destroy(this)
    }
}

impl rt::Destroy
    for VectorConstructTransactionGCedBasicCrossThreadPersistentAllocatorStrongCrossThreadPersistentPolicy
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionGCedBasicCrossThreadPersistentAllocatorStrongCrossThreadPersistentPolicy,
    ) {
        VectorConstructTransactionGCedBasicCrossThreadPersistentAllocatorStrongCrossThreadPersistentPolicy::destroy(
            this,
        )
    }
}

impl rt::Destroy for VectorConstructTransactionGCedBasicCrossThreadPersistentAllocatorWeakCrossThreadPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionGCedBasicCrossThreadPersistentAllocatorWeakCrossThreadPersistentPolicy,
    ) {
        VectorConstructTransactionGCedBasicCrossThreadPersistentAllocatorWeakCrossThreadPersistentPolicy::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionGCedBasicPersistentAllocatorGCedStrongPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionGCedBasicPersistentAllocatorGCedStrongPersistentPolicy) {
        VectorConstructTransactionGCedBasicPersistentAllocatorGCedStrongPersistentPolicy::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionGCedBasicPersistentAllocatorGCedWeakPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionGCedBasicPersistentAllocatorGCedWeakPersistentPolicy) {
        VectorConstructTransactionGCedBasicPersistentAllocatorGCedWeakPersistentPolicy::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionGCedBasicPersistentAllocator131072 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionGCedBasicPersistentAllocator131072) {
        VectorConstructTransactionGCedBasicPersistentAllocator131072::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionGCedBasicPersistentAllocator8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionGCedBasicPersistentAllocator8) {
        VectorConstructTransactionGCedBasicPersistentAllocator8::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyAllocator) {
        VectorConstructTransactionCopyableAnyAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringDictionaryEntryAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringDictionaryEntryAllocator) {
        VectorConstructTransactionStringDictionaryEntryAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32VectorDictionaryEntryAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32VectorDictionaryEntryAllocator) {
        VectorConstructTransactionI32VectorDictionaryEntryAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8VectorDictionaryEntryAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8VectorDictionaryEntryAllocator) {
        VectorConstructTransactionU8VectorDictionaryEntryAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU16VectorDictionaryEntryAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU16VectorDictionaryEntryAllocator) {
        VectorConstructTransactionU16VectorDictionaryEntryAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionRegexpDFAEdgeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionRegexpDFAEdgeAllocator) {
        VectorConstructTransactionRegexpDFAEdgeAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionRegexpDFAState {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionRegexpDFAState) {
        VectorConstructTransactionRegexpDFAState::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStateTransition {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStateTransition) {
        VectorConstructTransactionStateTransition::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionASTNodeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionASTNodeAllocator) {
        VectorConstructTransactionASTNodeAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionIRObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionIRObject) {
        VectorConstructTransactionIRObject::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32RecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32RecyclingZoneAllocator) {
        VectorConstructTransactionI32RecyclingZoneAllocator::destroy_2(this)
    }
}

impl rt::Destroy for VectorConstructTransactionZoneIntAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionZoneIntAllocator) {
        VectorConstructTransactionZoneIntAllocator::destroy_2(this)
    }
}

impl rt::Destroy for VectorConstructTransactionPrefilter {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionPrefilter) {
        VectorConstructTransactionPrefilter::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionPrefilterTreeEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionPrefilterTreeEntry) {
        VectorConstructTransactionPrefilterTreeEntry::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionRegexp {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionRegexp) { VectorConstructTransactionRegexp::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionF64ArrayAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionF64ArrayAllocator) {
        VectorConstructTransactionF64ArrayAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionF32ArrayAllocator16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionF32ArrayAllocator16) {
        VectorConstructTransactionF32ArrayAllocator16::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionF32ArrayAllocator8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionF32ArrayAllocator8) {
        VectorConstructTransactionF32ArrayAllocator8::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32ArrayAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32ArrayAllocator) {
        VectorConstructTransactionI32ArrayAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI16ArrayAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI16ArrayAllocator) {
        VectorConstructTransactionI16ArrayAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI8ArrayAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8ArrayAllocator) {
        VectorConstructTransactionI8ArrayAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8ArrayAllocator16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8ArrayAllocator16) {
        VectorConstructTransactionU8ArrayAllocator16::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8ArrayAllocator32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8ArrayAllocator32) {
        VectorConstructTransactionU8ArrayAllocator32::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionUsizeArrayAllocator12 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionUsizeArrayAllocator12) {
        VectorConstructTransactionUsizeArrayAllocator12::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionUsizeArrayAllocator4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionUsizeArrayAllocator4) {
        VectorConstructTransactionUsizeArrayAllocator4::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionUsizeArrayAllocator8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionUsizeArrayAllocator8) {
        VectorConstructTransactionUsizeArrayAllocator8::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU16ArrayAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU16ArrayAllocator) {
        VectorConstructTransactionU16ArrayAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyListAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyListAllocator) {
        VectorConstructTransactionCopyableAnyListAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeListAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeListAllocator) {
        VectorConstructTransactionElementOfImplCorpusTypeListAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32ListAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32ListAllocator) {
        VectorConstructTransactionI32ListAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI8TupleListAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8TupleListAllocator) {
        VectorConstructTransactionI8TupleListAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeTupleListAllocatorElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionElementOfImplCorpusTypeTupleListAllocatorElementOfImplCorpusType,
    ) {
        VectorConstructTransactionElementOfImplCorpusTypeTupleListAllocatorElementOfImplCorpusType::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeTupleListAllocatorU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeTupleListAllocatorU8) {
        VectorConstructTransactionElementOfImplCorpusTypeTupleListAllocatorU8::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8TupleListTupleListAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8TupleListTupleListAllocator) {
        VectorConstructTransactionU8TupleListTupleListAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringTupleListAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringTupleListAllocator) {
        VectorConstructTransactionStringTupleListAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI8VariantTupleListAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8VariantTupleListAllocator) {
        VectorConstructTransactionI8VariantTupleListAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeTupleVariantTupleListAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeTupleVariantTupleListAllocator) {
        VectorConstructTransactionElementOfImplCorpusTypeTupleVariantTupleListAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTupleListTupleVariantTupleListAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTupleListTupleVariantTupleListAllocator) {
        VectorConstructTransactionTupleListTupleVariantTupleListAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTupleVariantTupleVariantTupleListAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTupleVariantTupleVariantTupleListAllocator) {
        VectorConstructTransactionTupleVariantTupleVariantTupleListAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8TupleListAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8TupleListAllocator) {
        VectorConstructTransactionU8TupleListAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionVariantTupleListTupleVariantListAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionVariantTupleListTupleVariantListAllocator) {
        VectorConstructTransactionVariantTupleListTupleVariantListAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32MapAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32MapAllocator) {
        VectorConstructTransactionI32MapAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32OptionalAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32OptionalAllocator) {
        VectorConstructTransactionI32OptionalAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStrPairAllocatorStr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStrPairAllocatorStr) {
        VectorConstructTransactionStrPairAllocatorStr::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionUseCounterFeature {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionUseCounterFeature) {
        VectorConstructTransactionUseCounterFeature::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionF64PairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionF64PairAllocator) {
        VectorConstructTransactionF64PairAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringPairAllocatorUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringPairAllocatorUsize) {
        VectorConstructTransactionStringPairAllocatorUsize::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringPairAllocatorByteSize {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringPairAllocatorByteSize) {
        VectorConstructTransactionStringPairAllocatorByteSize::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32VectorPairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32VectorPairAllocator) {
        VectorConstructTransactionI32VectorPairAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringHasSubstrMatcherPolymorphicMatcherPairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringHasSubstrMatcherPolymorphicMatcherPairAllocator) {
        VectorConstructTransactionStringHasSubstrMatcherPolymorphicMatcherPairAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionBoolTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBoolTupleAllocator) {
        VectorConstructTransactionBoolTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI8TupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8TupleAllocator) {
        VectorConstructTransactionI8TupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStrTupleAllocatorI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStrTupleAllocatorI32) {
        VectorConstructTransactionStrTupleAllocatorI32::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionF64TupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionF64TupleAllocator) {
        VectorConstructTransactionF64TupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyCopyableAny) {
        VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyCopyableAny::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyTuple) {
        VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyTuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyCopyableAnyTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyCopyableAnyTuple) {
        VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyCopyableAnyTuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyTupleAllocator) {
        VectorConstructTransactionCopyableAnyTupleAllocator::destroy(this)
    }
}

impl rt::Destroy
    for VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny,
    ) {
        VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::destroy(
            this,
        )
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny,
    ) {
        VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorCopyableAny) {
        VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorCopyableAny::destroy(this)
    }
}

impl rt::Destroy
    for VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeElementOfImplCorpusType
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeElementOfImplCorpusType,
    ) {
        VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeElementOfImplCorpusType::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorCopyableAnyTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorCopyableAnyTuple) {
        VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorCopyableAnyTuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorU8ElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorU8ElementOfImplCorpusType,
    ) {
        VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorU8ElementOfImplCorpusType::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorU8U8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorU8U8) {
        VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorU8U8::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleElementOfImplCorpusType) {
        VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleElementOfImplCorpusType::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorBool) {
        VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorBool::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeU8 {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeU8,
    ) {
        VectorConstructTransactionElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeU8::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeTupleAllocator) {
        VectorConstructTransactionElementOfImplCorpusTypeTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionASTNodeTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionASTNodeTupleAllocator) {
        VectorConstructTransactionASTNodeTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32TupleAllocatorI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32TupleAllocatorI32) {
        VectorConstructTransactionI32TupleAllocatorI32::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32TupleAllocatorI32Tuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32TupleAllocatorI32Tuple) {
        VectorConstructTransactionI32TupleAllocatorI32Tuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32TupleAllocatorU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32TupleAllocatorU8) {
        VectorConstructTransactionI32TupleAllocatorU8::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32TupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32TupleAllocator) {
        VectorConstructTransactionI32TupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32ArrayTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32ArrayTupleAllocator) {
        VectorConstructTransactionI32ArrayTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyListTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyListTupleAllocator) {
        VectorConstructTransactionCopyableAnyListTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32ListTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32ListTupleAllocator) {
        VectorConstructTransactionI32ListTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8TupleListTupleListTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8TupleListTupleListTupleAllocator) {
        VectorConstructTransactionU8TupleListTupleListTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringTupleListTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringTupleListTupleAllocator) {
        VectorConstructTransactionStringTupleListTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeTupleVariantTupleListTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeTupleVariantTupleListTupleAllocator) {
        VectorConstructTransactionElementOfImplCorpusTypeTupleVariantTupleListTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionList {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionList) { VectorConstructTransactionList::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionVariantTupleVariantTupleListTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionVariantTupleVariantTupleListTupleAllocator) {
        VectorConstructTransactionVariantTupleVariantTupleListTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8TupleListTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8TupleListTupleAllocator) {
        VectorConstructTransactionU8TupleListTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTupleListTupleVariantListTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTupleListTupleVariantListTupleAllocator) {
        VectorConstructTransactionTupleListTupleVariantListTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringTupleAllocatorCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringTupleAllocatorCopyableAny) {
        VectorConstructTransactionStringTupleAllocatorCopyableAny::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringTupleAllocatorStringBasicString {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringTupleAllocatorStringBasicString) {
        VectorConstructTransactionStringTupleAllocatorStringBasicString::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringTupleAllocatorStringTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringTupleAllocatorStringTuple) {
        VectorConstructTransactionStringTupleAllocatorStringTuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyTupleTupleAllocatorCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyTupleTupleAllocatorCopyableAny) {
        VectorConstructTransactionCopyableAnyTupleTupleAllocatorCopyableAny::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyTupleTupleAllocatorCopyableAnyTupleTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyTupleTupleAllocatorCopyableAnyTupleTuple) {
        VectorConstructTransactionCopyableAnyTupleTupleAllocatorCopyableAnyTupleTuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeTupleTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeTupleTupleAllocator) {
        VectorConstructTransactionElementOfImplCorpusTypeTupleTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTupleListTupleListTupleTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTupleListTupleListTupleTupleAllocator) {
        VectorConstructTransactionTupleListTupleListTupleTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTupleVariantTupleVariantTupleTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTupleVariantTupleVariantTupleTupleAllocator) {
        VectorConstructTransactionTupleVariantTupleVariantTupleTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI8VariantTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8VariantTupleAllocator) {
        VectorConstructTransactionI8VariantTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeVariantTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeVariantTupleAllocator) {
        VectorConstructTransactionElementOfImplCorpusTypeVariantTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeTupleVariantTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeTupleVariantTupleAllocator) {
        VectorConstructTransactionElementOfImplCorpusTypeTupleVariantTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionVariantTupleListTupleVariantTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionVariantTupleListTupleVariantTupleAllocator) {
        VectorConstructTransactionVariantTupleListTupleVariantTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
    ) {
        VectorConstructTransactionElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionFlagVariantTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFlagVariantTupleAllocator) {
        VectorConstructTransactionFlagVariantTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32VectorTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32VectorTupleAllocator) {
        VectorConstructTransactionI32VectorTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8TupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8TupleAllocator) {
        VectorConstructTransactionU8TupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU32TupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU32TupleAllocator) {
        VectorConstructTransactionU32TupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionMutexTestThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionMutexTestThread) {
        VectorConstructTransactionMutexTestThread::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI8VariantAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8VariantAllocator) {
        VectorConstructTransactionI8VariantAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyVariantAllocatorCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyVariantAllocatorCopyableAny) {
        VectorConstructTransactionCopyableAnyVariantAllocatorCopyableAny::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyVariantAllocatorCopyableAnyListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyVariantAllocatorCopyableAnyListTuple) {
        VectorConstructTransactionCopyableAnyVariantAllocatorCopyableAnyListTuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorElementOfImplCorpusType,
    ) {
        VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorElementOfImplCorpusType::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorI32) {
        VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorI32::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorI8U8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorI8U8) {
        VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorI8U8::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorI8U16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorI8U16) {
        VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorI8U16::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorU32) {
        VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorU32::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeTupleVariantAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeTupleVariantAllocator) {
        VectorConstructTransactionElementOfImplCorpusTypeTupleVariantAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTupleVariantTupleListTupleVariantAllocatorElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionTupleVariantTupleListTupleVariantAllocatorElementOfImplCorpusType,
    ) {
        VectorConstructTransactionTupleVariantTupleListTupleVariantAllocatorElementOfImplCorpusType::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTupleVariantTupleListTupleVariantAllocatorList {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTupleVariantTupleListTupleVariantAllocatorList) {
        VectorConstructTransactionTupleVariantTupleListTupleVariantAllocatorList::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeTupleVariantTupleVariantAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeTupleVariantTupleVariantAllocator) {
        VectorConstructTransactionElementOfImplCorpusTypeTupleVariantTupleVariantAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionFlagVariantAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFlagVariantAllocator) {
        VectorConstructTransactionFlagVariantAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionLastEdgeAndCounterVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionLastEdgeAndCounterVectorAllocator) {
        VectorConstructTransactionLastEdgeAndCounterVectorAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionBoolVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBoolVectorAllocator) {
        VectorConstructTransactionBoolVectorAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionRegexpDFAEdgeVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionRegexpDFAEdgeVectorAllocator) {
        VectorConstructTransactionRegexpDFAEdgeVectorAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32VectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32VectorAllocator) {
        VectorConstructTransactionI32VectorAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringVectorAllocator) {
        VectorConstructTransactionStringVectorAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionNodePtrMatcherAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionNodePtrMatcherAllocator) {
        VectorConstructTransactionNodePtrMatcherAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionUsizeStrongRootAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionUsizeStrongRootAllocator) {
        VectorConstructTransactionUsizeStrongRootAllocator::destroy_2(this)
    }
}

impl rt::Destroy for VectorConstructTransactionDefaultExportKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionDefaultExportKind) {
        VectorConstructTransactionDefaultExportKind::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionDriverActionKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionDriverActionKind) {
        VectorConstructTransactionDriverActionKind::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionDriverActionSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionDriverActionSpec) {
        VectorConstructTransactionDriverActionSpec::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionEdgeKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionEdgeKind) {
        VectorConstructTransactionEdgeKind::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionEdgeSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionEdgeSpec) {
        VectorConstructTransactionEdgeSpec::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionOpKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionOpKind) { VectorConstructTransactionOpKind::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionSourceModuleSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSourceModuleSpec) {
        VectorConstructTransactionSourceModuleSpec::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStmtSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStmtSpec) {
        VectorConstructTransactionStmtSpec::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionSyntheticModuleKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSyntheticModuleKind) {
        VectorConstructTransactionSyntheticModuleKind::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionThenSettleKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionThenSettleKind) {
        VectorConstructTransactionThenSettleKind::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionWrapperKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWrapperKind) {
        VectorConstructTransactionWrapperKind::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFunction) {
        VectorConstructTransactionFunction::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringLocalAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringLocalAllocator) {
        VectorConstructTransactionStringLocalAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionMemoryRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionMemoryRange) {
        VectorConstructTransactionMemoryRange::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionFlexibleExternalSourceStreamChunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFlexibleExternalSourceStreamChunk) {
        VectorConstructTransactionFlexibleExternalSourceStreamChunk::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionObjectTracedReferenceAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionObjectTracedReferenceAllocator) {
        VectorConstructTransactionObjectTracedReferenceAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionSharedFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSharedFlag) {
        VectorConstructTransactionSharedFlag::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionThreadId {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionThreadId) {
        VectorConstructTransactionThreadId::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTestClass1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTestClass1) {
        VectorConstructTransactionTestClass1::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionScopeType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionScopeType) {
        VectorConstructTransactionScopeType::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionObjectRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionObjectRequest) {
        VectorConstructTransactionObjectRequest::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionSnapshotScopeId {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSnapshotScopeId) {
        VectorConstructTransactionSnapshotScopeId::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringDirectHandleUncheckedAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringDirectHandleUncheckedAllocator) {
        VectorConstructTransactionStringDirectHandleUncheckedAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionFlagAndName {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFlagAndName) {
        VectorConstructTransactionFlagAndName::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionFixedArrayHandleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFixedArrayHandleAllocator) {
        VectorConstructTransactionFixedArrayHandleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionJSArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionJSArray) { VectorConstructTransactionJSArray::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionHeapEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionHeapEntry) {
        VectorConstructTransactionHeapEntry::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionFixedArrayLocalUncheckedAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFixedArrayLocalUncheckedAllocator) {
        VectorConstructTransactionFixedArrayLocalUncheckedAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionMachineType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionMachineType) {
        VectorConstructTransactionMachineType::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionMicrotaskQueueTestConfig {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionMicrotaskQueueTestConfig) {
        VectorConstructTransactionMicrotaskQueueTestConfig::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionNumberFormatSpan {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionNumberFormatSpan) {
        VectorConstructTransactionNumberFormatSpan::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionPositionTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionPositionTableEntry) {
        VectorConstructTransactionPositionTableEntry::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionPropertyDetails {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionPropertyDetails) {
        VectorConstructTransactionPropertyDetails::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionFunctionId {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFunctionId) {
        VectorConstructTransactionFunctionId::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionObjectTaggedAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionObjectTaggedAllocator) {
        VectorConstructTransactionObjectTaggedAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionParameterType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionParameterType) {
        VectorConstructTransactionParameterType::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionAllocatedOperand {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionAllocatedOperand) {
        VectorConstructTransactionAllocatedOperand::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionConstantOperand {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionConstantOperand) {
        VectorConstructTransactionConstantOperand::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementAccess {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementAccess) {
        VectorConstructTransactionElementAccess::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionInstructionOperand {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionInstructionOperand) {
        VectorConstructTransactionInstructionOperand::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionWriteBarrierKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWriteBarrierKind) {
        VectorConstructTransactionWriteBarrierKind::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionSharedOperator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSharedOperator) {
        VectorConstructTransactionSharedOperator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionSharedOperator_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSharedOperator_2) {
        VectorConstructTransactionSharedOperator_2::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionPureOperator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionPureOperator) {
        VectorConstructTransactionPureOperator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionBinaryOperation {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBinaryOperation) {
        VectorConstructTransactionBinaryOperation::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionLoadWithToInt64Extension {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionLoadWithToInt64Extension) {
        VectorConstructTransactionLoadWithToInt64Extension::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionMachInst2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionMachInst2) {
        VectorConstructTransactionMachInst2::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionMemoryAccess {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionMemoryAccess) {
        VectorConstructTransactionMemoryAccess::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionAddOrSub128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionAddOrSub128) {
        VectorConstructTransactionAddOrSub128::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionArchShuffle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionArchShuffle) {
        VectorConstructTransactionArchShuffle::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionBoundedLoop {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBoundedLoop) {
        VectorConstructTransactionBoundedLoop::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionBoundedPartialLoop {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBoundedPartialLoop) {
        VectorConstructTransactionBoundedPartialLoop::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionFloat32Type {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFloat32Type) {
        VectorConstructTransactionFloat32Type::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionFloat64Type {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFloat64Type) {
        VectorConstructTransactionFloat64Type::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionOverflowBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionOverflowBinopOp) {
        VectorConstructTransactionOverflowBinopOp::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionShuffleWithZeroInput {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionShuffleWithZeroInput) {
        VectorConstructTransactionShuffleWithZeroInput::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionSwizzleConstants {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSwizzleConstants) {
        VectorConstructTransactionSwizzleConstants::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionWord32Type {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWord32Type) {
        VectorConstructTransactionWord32Type::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionWord64Type {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWord64Type) {
        VectorConstructTransactionWord64Type::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTestCaseData {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTestCaseData) {
        VectorConstructTransactionTestCaseData::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionNodePtrAllocator_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionNodePtrAllocator_3) {
        VectorConstructTransactionNodePtrAllocator_3::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionBreakPoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBreakPoint) {
        VectorConstructTransactionBreakPoint::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionBreakpointValues {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBreakpointValues) {
        VectorConstructTransactionBreakpointValues::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionDebugSideTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionDebugSideTableEntry) {
        VectorConstructTransactionDebugSideTableEntry::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionAddressType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionAddressType) {
        VectorConstructTransactionAddressType::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCompileType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCompileType) {
        VectorConstructTransactionCompileType::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionFuzzBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFuzzBinopOp) {
        VectorConstructTransactionFuzzBinopOp::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionFuzzExtMulPairwiseTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFuzzExtMulPairwiseTree) {
        VectorConstructTransactionFuzzExtMulPairwiseTree::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionNullability {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionNullability) {
        VectorConstructTransactionNullability::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTrapHandlerStyle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTrapHandlerStyle) {
        VectorConstructTransactionTrapHandlerStyle::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionWasmCodeRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWasmCodeRange) {
        VectorConstructTransactionWasmCodeRange::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionWasmValueAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWasmValueAllocator) {
        VectorConstructTransactionWasmValueAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionFieldType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFieldType) {
        VectorConstructTransactionFieldType::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionModuleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionModuleAllocator) {
        VectorConstructTransactionModuleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionRecursionGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionRecursionGroup) {
        VectorConstructTransactionRecursionGroup::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionSubType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSubType) { VectorConstructTransactionSubType::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionValType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionValType) { VectorConstructTransactionValType::destroy(this) }
}

impl VectorTupleVariantTupleListTupleVariantAllocatorList {
    ///
    /// [vector.cons], construct/copy/destroy
    ///
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout: VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorDestroyVectorTupleVariantTupleListTupleVariantAllocatorList::call(
            &mut VectorDestroyVectorTupleVariantTupleListTupleVariantAllocatorList::new(this),
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, __x: *const Self) {
        (*this).__layout =
            VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::with_a(allocator_traits::<
                allocator<VariantTupleListTupleVariantTupleListTuple>,
            >::select_on_container_copy_construction(
                *VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__alloc_const(&raw const (*__x).__layout),
            ));
        Self::__init_with_size(
            this,
            VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__begin_ptr_const(&raw const (*__x).__layout),
            VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__end_ptr_const(&raw const (*__x).__layout),
            Self::size(__x),
        );
    }

    ///
    /// [vector.capacity], capacity
    ///
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__size(&raw const (*this).__layout)
    }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__capacity(&raw const (*this).__layout)
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__empty(&raw const (*this).__layout)
    }

    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits::<allocator<VariantTupleListTupleVariantTupleListTuple>>::max_size::<
            allocator<VariantTupleListTupleVariantTupleListTuple>,
            VariantTupleListTupleVariantTupleListTuple,
        >(*VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__alloc_const(
            &raw const (*this).__layout,
        ))
        .min(isize::MAX as usize)
    }

    ///
    /// element access
    ///
    #[inline]
    pub unsafe fn index(this: *mut Self, __n: usize) -> *mut VariantTupleListTupleVariantTupleListTuple {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__begin_ptr(&raw mut (*this).__layout).add(__n)
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut VariantTupleListTupleVariantTupleListTuple) {
        Self::emplace_back(this, __x);
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__base_destruct_at_end(
            this,
            VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__begin_ptr(&raw mut (*this).__layout),
        );
    }

    ///  Allocate space for __n objects
    ///  throws length_error if __n > max_size()
    ///  throws (probably bad_alloc) if memory run out
    ///  Precondition:  begin() == nullptr
    ///  Precondition:  size() == 0
    ///  Precondition:  capacity() == 0
    ///  Precondition:  __n > 0
    ///  Postcondition:  capacity() >= __n
    ///  Postcondition:  size() == 0
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_ref::<
            allocator<VariantTupleListTupleVariantTupleListTuple>,
            VariantTupleListTupleVariantTupleListTuple,
        >(
            VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__alloc(&raw mut (*this).__layout),
            __n,
        );
        VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__set_layout(
            &raw mut (*this).__layout,
            allocation.ptr,
            0,
            allocation.count,
        );
    }

    #[inline]
    pub unsafe fn __init_with_size(
        this: *mut Self,
        __first: *const VariantTupleListTupleVariantTupleListTuple,
        __last: *const VariantTupleListTupleVariantTupleListTuple,
        __n: usize,
    ) {
        let mut guard = rt::room!(
            __exception_guard_noexceptions<VectorDestroyVectorTupleVariantTupleListTupleVariantAllocatorList>
        );
        __make_exception_guard::<
            __exception_guard_noexceptions<VectorDestroyVectorTupleVariantTupleListTupleVariantAllocatorList>,
            VectorDestroyVectorTupleVariantTupleListTupleVariantAllocatorList,
        >(&raw mut guard, VectorDestroyVectorTupleVariantTupleListTupleVariantAllocatorList::new(this));
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<VectorDestroyVectorTupleVariantTupleListTupleVariantAllocatorList>::__complete(
            &raw mut guard,
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut VariantTupleListTupleVariantTupleListTuple) {
        let mut soon_to_be_end =
            VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<VariantTupleListTupleVariantTupleListTuple>>::destroy::<
                VariantTupleListTupleVariantTupleListTuple,
                (),
                (),
                0,
            >(
                *VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__set_bound_using_pointer(
            &raw mut (*this).__layout,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __throw_length_error_2(c"vector".as_ptr()) }

    ///  Precondition:  __new_size > capacity()
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        (2 * cap).max(__new_size)
    }

    #[inline]
    pub unsafe fn __construct_at_end(
        this: *mut Self,
        __first: *const VariantTupleListTupleVariantTupleListTuple,
        __last: *const VariantTupleListTupleVariantTupleListTuple,
        __n: usize,
    ) {
        rt::scoped!(
            VectorConstructTransactionTupleVariantTupleListTupleVariantAllocatorList,
            tx = VectorConstructTransactionTupleVariantTupleListTupleVariantAllocatorList::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy_tuple(
            VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__alloc(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline]
    pub unsafe fn new_move(__x: *mut Self) -> Self {
        Self {
            __layout: VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::new_move(&raw mut (*__x).__layout),
        }
    }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::object!(
                v = SplitBufferTuple::construct(
                    __n,
                    Self::size(this),
                    *VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__alloc(&raw mut (*this).__layout)
                )
            );
            VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__relocate(&raw mut (*this).__layout, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path(
        this: *mut Self,
        __args: *mut VariantTupleListTupleVariantTupleListTuple,
    ) -> *mut VariantTupleListTupleVariantTupleListTuple {
        rt::object!(
            v = SplitBufferTuple::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList::end(
            v as *mut SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList,
        );
        allocator_traits::<allocator<VariantTupleListTupleVariantTupleListTuple>>::construct_ref_4::<
            allocator<VariantTupleListTupleVariantTupleListTuple>,
            VariantTupleListTupleVariantTupleListTuple,
            *mut VariantTupleListTupleVariantTupleListTuple,
            0,
            0,
        >(
            *VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__alloc(&raw mut (*this).__layout), end, __args
        );
        end = end.add(1);
        SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList::__set_sentinel(
            v as *mut SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList,
            end,
        );
        VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__relocate(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back(
        this: *mut Self,
        __args: *mut VariantTupleListTupleVariantTupleListTuple,
    ) -> *mut VariantTupleListTupleVariantTupleListTuple {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<VariantTupleListTupleVariantTupleListTuple>>::construct_ref_4::<
                allocator<VariantTupleListTupleVariantTupleListTuple>,
                VariantTupleListTupleVariantTupleListTuple,
                *mut VariantTupleListTupleVariantTupleListTuple,
                0,
                0,
            >(
                *VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__alloc(&raw mut (*this).__layout),
                VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path(this, __args);
        }
        VectorLayoutTupleVariantTupleListTupleVariantAllocatorList::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorBoolVectorAllocator {
    #[inline]
    pub unsafe fn construct_with_x_bool(this: *mut Self, __n: usize, __x: *const VectorBoolAllocator) {
        (*this).__layout = VectorLayoutBoolVectorAllocator::new();
        let mut guard = rt::room!(__exception_guard_noexceptions<VectorDestroyVectorBoolVectorAllocator>);
        __make_exception_guard::<
            __exception_guard_noexceptions<VectorDestroyVectorBoolVectorAllocator>,
            VectorDestroyVectorBoolVectorAllocator,
        >(&raw mut guard, VectorDestroyVectorBoolVectorAllocator::new(this));
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_with_x_bool(this, __n, __x);
        }
        __exception_guard_noexceptions::<VectorDestroyVectorBoolVectorAllocator>::__complete(&raw mut guard);
    }

    ///  Copy constructs __n objects starting at __layout_.__end_ptr() from __x
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == old size() + __n
    ///  Postcondition:  [i] == __x for all i in [size() - __n, __n)
    #[inline]
    pub unsafe fn __construct_at_end_with_x_bool(this: *mut Self, __n: usize, __x: *const VectorBoolAllocator) {
        rt::scoped!(
            VectorConstructTransactionBoolVectorAllocator,
            tx = VectorConstructTransactionBoolVectorAllocator::new(this, __n)
        );
        let new_end = tx.__new_end;
        let mut pos = tx.__pos;
        while pos as *const VectorBoolAllocator != new_end {
            allocator_traits::<allocator<VectorBoolAllocator>>::construct_bool(
                *VectorLayoutBoolVectorAllocator::__alloc(&raw mut (*this).__layout),
                pos,
                __x,
            );
            pos = pos.add(1);
            tx.__pos = pos;
        }
    }
}

impl VectorI8Allocator {
    #[inline]
    pub unsafe fn construct_with_first_first_raw_hash_set_iterator_i8(
        this: *mut Self,
        __first: RawHashSetIteratorU8FlatHashSetPolicy,
        __last: RawHashSetIteratorU8FlatHashSetPolicy,
    ) {
        (*this).__layout = VectorLayoutI8Allocator::new();
        let n = distance_2::<RawHashSetIteratorU8FlatHashSetPolicy>(__first, __last) as usize;
        Self::__init_with_size_i8(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn __init_with_size_i8(
        this: *mut Self,
        __first: RawHashSetIteratorU8FlatHashSetPolicy,
        __last: RawHashSetIteratorU8FlatHashSetPolicy,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<VectorDestroyVectorI8Allocator>);
        __make_exception_guard::<
            __exception_guard_noexceptions<VectorDestroyVectorI8Allocator>,
            VectorDestroyVectorI8Allocator,
        >(&raw mut guard, VectorDestroyVectorI8Allocator::new(this));
        if __n > 0 {
            Self::__vallocate_usize(this, __n);
            Self::__construct_at_end_first_i8(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<VectorDestroyVectorI8Allocator>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_i8(
        this: *mut Self,
        __first: RawHashSetIteratorU8FlatHashSetPolicy,
        __last: RawHashSetIteratorU8FlatHashSetPolicy,
        __n: usize,
    ) {
        rt::scoped!(VectorConstructTransactionI8Allocator, tx = VectorConstructTransactionI8Allocator::new(this, __n));
        tx.__pos = __uninitialized_allocator_copy_i8(
            VectorLayoutI8Allocator::__alloc(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }
}

impl VectorI32Allocator {
    #[inline]
    pub unsafe fn construct_with_first_first_raw_hash_set_iterator_i32(
        this: *mut Self,
        __first: RawHashSetIteratorU32FlatHashSetPolicyU32,
        __last: RawHashSetIteratorU32FlatHashSetPolicyU32,
    ) {
        (*this).__layout = VectorLayoutI32Allocator::new();
        let n = distance_2::<RawHashSetIteratorU32FlatHashSetPolicyU32>(__first, __last) as usize;
        Self::__init_with_size_i32(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn construct_with_first_first_sparse_bit_vector_iterator(
        this: *mut Self,
        __first: SparseBitVectorIterator,
        __last: SparseBitVectorIterator,
    ) {
        (*this).__layout = VectorLayoutI32Allocator::new();
        let n = distance(__first, __last) as usize;
        Self::__init_with_size::<SparseBitVectorIterator, SparseBitVectorIterator, ()>(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn __init_with_size_i32(
        this: *mut Self,
        __first: RawHashSetIteratorU32FlatHashSetPolicyU32,
        __last: RawHashSetIteratorU32FlatHashSetPolicyU32,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<VectorDestroyVectorI32Allocator>);
        __make_exception_guard::<
            __exception_guard_noexceptions<VectorDestroyVectorI32Allocator>,
            VectorDestroyVectorI32Allocator,
        >(&raw mut guard, VectorDestroyVectorI32Allocator::new(this));
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_i32(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<VectorDestroyVectorI32Allocator>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_i32(
        this: *mut Self,
        __first: RawHashSetIteratorU32FlatHashSetPolicyU32,
        __last: RawHashSetIteratorU32FlatHashSetPolicyU32,
        __n: usize,
    ) {
        rt::scoped!(
            VectorConstructTransactionI32Allocator,
            tx = VectorConstructTransactionI32Allocator::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy_i32(
            VectorLayoutI32Allocator::__alloc(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }
}

impl VectorPath {
    #[inline]
    pub unsafe fn construct_with_first_first_path(
        this: *mut Self,
        __first: __wrap_iter<*const path>,
        __last: __wrap_iter<*const path>,
    ) {
        (*this).__layout = VectorLayoutPath::new();
        let n = distance_4::<__wrap_iter<*const path>, *const path>(__first, __last) as usize;
        Self::__init_with_size_5::<__wrap_iter<*const path>>(this, __first, __last, n);
    }
}

impl VectorUseCounterFeaturePairAllocator {
    #[inline]
    pub unsafe fn construct_with_first_first_use_counter_feature(
        this: *mut Self,
        __first: *const pair<UseCounterFeature, i32>,
        __last: *const pair<UseCounterFeature, i32>,
    ) {
        (*this).__layout = VectorLayoutUseCounterFeaturePairAllocator::new();
        let n = iterator::distance::<*const pair<UseCounterFeature, i32>>(__first, __last) as usize;
        Self::__init_with_size_ptr_4(this, __first, __last, n);
    }
}

impl VectorWasmType {
    #[inline]
    pub unsafe fn construct_with_first_first_raw_hash_set_iterator_u8(
        this: *mut Self,
        __first: RawHashSetIteratorU8FlatHashSetPolicy,
        __last: RawHashSetIteratorU8FlatHashSetPolicy,
    ) {
        (*this).__layout = VectorLayoutWasmType::new();
        let n = distance_2::<RawHashSetIteratorU8FlatHashSetPolicy>(__first, __last) as usize;
        Self::__init_with_size_5::<RawHashSetIteratorU8FlatHashSetPolicy, RawHashSetIteratorU8FlatHashSetPolicy>(
            this, __first, __last, n,
        );
    }

    #[inline]
    pub unsafe fn construct_with_first_first_i8(
        this: *mut Self,
        __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
    ) {
        (*this).__layout = VectorLayoutWasmType::new();
        let n = distance_4::<__wrap_iter<*mut i8>, *mut i8>(__first, __last) as usize;
        Self::__init_with_size_5::<__wrap_iter<*mut i8>, *mut i8>(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn insert_u8(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __x: *const u8,
    ) -> __wrap_iter<*mut u8> {
        Self::emplace_u8(this, __position, __x)
    }

    #[inline]
    pub unsafe fn erase_wrap_iter_u8(
        this: *mut Self,
        __first: __wrap_iter<*const u8>,
        __last: __wrap_iter<*const u8>,
    ) -> __wrap_iter<*mut u8> {
        rt::check!(le_2(cmp::<u8>(__first, __last), CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p = VectorLayoutWasmType::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<u8>(__first, Self::begin(this)));
        if !eq_wrap_iter_wrap_iter::<u8>(__first, __last) {
            Self::__destruct_at_end(
                this,
                move_ptr_3::<u8>(
                    p.offset(sub_wrap_iter::<u8>(__last, __first)),
                    VectorLayoutWasmType::__end_ptr(&raw mut (*this).__layout),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn emplace_u8(
        this: *mut Self,
        __position: __wrap_iter<*const u8>,
        __args: *const u8,
    ) -> __wrap_iter<*mut u8> {
        let mut p =
            VectorLayoutWasmType::__begin_ptr(&raw mut (*this).__layout)
                .offset(sub_wrap_iter_ptr_wrap_iter::<u8>(__position, Self::begin(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = VectorLayoutWasmType::__end_ptr(&raw mut (*this).__layout);
            if p == end {
                Self::__emplace_back_assume_capacity_2(this, __args);
            } else {
                rt::local!(
                    tmp = __temp_value::<u8>::construct(
                        VectorLayoutWasmType::__alloc(&raw mut (*this).__layout),
                        *__args
                    )
                );
                Self::__move_range(this, p, end, p.add(1));
                *p = *__temp_value::<u8>::get(tmp);
            }
        } else {
            rt::object!(
                v = __split_buffer::<u8>::construct_usize(
                    Self::__recommend(this, Self::size(this).wrapping_add(1)),
                    rt::ptr_diff(p, VectorLayoutWasmType::__begin_ptr(&raw mut (*this).__layout)) as usize,
                    *VectorLayoutWasmType::__alloc(&raw mut (*this).__layout)
                )
            );
            __split_buffer::<u8>::emplace_back_u8(v, __args);
            p = VectorLayoutWasmType::__relocate_with_pivot_split_buffer_ref_4(&raw mut (*this).__layout, v, p);
        }
        Self::__make_iter(this, p)
    }
}

impl VectorTestCaseData {
    #[inline]
    pub unsafe fn construct_with_first_first_test_case_data(
        this: *mut Self,
        __first: *const TestCaseData,
        __last: *const TestCaseData,
    ) {
        (*this).__layout = VectorLayoutTestCaseData::new();
        let n = iterator::distance::<*const TestCaseData>(__first, __last) as usize;
        Self::__init_with_size_ptr_3(this, __first, __last, n);
    }
}

impl VectorValueAllocator {
    #[inline]
    pub unsafe fn destroy_value(this: *mut Self) {
        VectorDestroyVectorValueAllocator::call_value(&mut VectorDestroyVectorValueAllocator::new(this));
    }

    #[inline]
    pub unsafe fn construct_copy_value(this: *mut Self, __x: *const Self) {
        (*this).__layout = VectorLayoutValueAllocator::with_a_allocator(
            allocator_traits::<allocator<Value>>::select_on_container_copy_construction(
                *VectorLayoutValueAllocator::__alloc_const(&raw const (*__x).__layout),
            ),
        );
        Self::__init_with_size_value(
            this,
            VectorLayoutValueAllocator::__begin_ptr_const(&raw const (*__x).__layout),
            VectorLayoutValueAllocator::__end_ptr_const(&raw const (*__x).__layout),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn construct_from_initializer_list_value(this: *mut Self, __il: initializer_list<Value>) {
        (*this).__layout = VectorLayoutValueAllocator::new();
        Self::__init_with_size_value(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_value(this: *mut Self, __args: *mut Value) {
        rt::scoped!(
            VectorConstructTransactionValueAllocator,
            tx = VectorConstructTransactionValueAllocator::new(this, 1)
        );
        allocator_traits::<allocator<Value>>::construct_value_value_move(
            *VectorLayoutValueAllocator::__alloc(&raw mut (*this).__layout),
            tx.__pos,
            __args,
        );
        tx.__pos = tx.__pos.add(1);
    }

    #[inline]
    pub unsafe fn insert_move_value(
        this: *mut Self,
        __position: __wrap_iter<*const Value>,
        __x: *mut Value,
    ) -> __wrap_iter<*mut Value> {
        Self::emplace_value(this, __position, __x)
    }

    #[inline]
    pub unsafe fn clear_value(this: *mut Self) {
        Self::__base_destruct_at_end_value(this, VectorLayoutValueAllocator::__begin_ptr(&raw mut (*this).__layout));
    }

    #[inline]
    pub unsafe fn __init_with_size_value(this: *mut Self, __first: *const Value, __last: *const Value, __n: usize) {
        let mut guard = rt::room!(__exception_guard_noexceptions<VectorDestroyVectorValueAllocator>);
        __make_exception_guard::<
            __exception_guard_noexceptions<VectorDestroyVectorValueAllocator>,
            VectorDestroyVectorValueAllocator,
        >(&raw mut guard, VectorDestroyVectorValueAllocator::new(this));
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_value(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<VectorDestroyVectorValueAllocator>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_value(this: *mut Self, __new_last: *mut Value) {
        let mut soon_to_be_end = VectorLayoutValueAllocator::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<Value>>::destroy_value(
                *VectorLayoutValueAllocator::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutValueAllocator::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_value(
        this: *mut Self,
        __first: *const Value,
        __last: *const Value,
        __n: usize,
    ) {
        rt::scoped!(
            VectorConstructTransactionValueAllocator,
            tx = VectorConstructTransactionValueAllocator::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy_value(
            VectorLayoutValueAllocator::__alloc(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline]
    pub unsafe fn __move_range_value(this: *mut Self, __from_s: *mut Value, __from_e: *mut Value, __to: *mut Value) {
        let old_last = VectorLayoutValueAllocator::__end_ptr(&raw mut (*this).__layout);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            rt::scoped!(
                VectorConstructTransactionValueAllocator,
                tx = VectorConstructTransactionValueAllocator::new(this, rt::ptr_diff(__from_e, i) as usize)
            );
            let mut pos = tx.__pos;
            while i < __from_e {
                allocator_traits::<allocator<Value>>::construct_value_value_move(
                    *VectorLayoutValueAllocator::__alloc(&raw mut (*this).__layout),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos = pos;
            }
        }
        move_backward(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn emplace_value(
        this: *mut Self,
        __position: __wrap_iter<*const Value>,
        __args: *mut Value,
    ) -> __wrap_iter<*mut Value> {
        let mut p = VectorLayoutValueAllocator::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<Value>(__position, Self::begin(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = VectorLayoutValueAllocator::__end_ptr(&raw mut (*this).__layout);
            if p == end {
                Self::__emplace_back_assume_capacity_value(this, __args);
            } else {
                rt::object!(
                    tmp = __temp_value::<Value>::construct_value(
                        VectorLayoutValueAllocator::__alloc(&raw mut (*this).__layout),
                        __args
                    )
                );
                Self::__move_range_value(this, p, end, p.add(1));
                assign_move_value(p, __temp_value::<Value>::get(tmp));
            }
        } else {
            rt::object!(
                v = __split_buffer::<Value>::construct(
                    Self::__recommend(this, Self::size(this).wrapping_add(1)),
                    rt::ptr_diff(p, VectorLayoutValueAllocator::__begin_ptr(&raw mut (*this).__layout)) as usize,
                    *VectorLayoutValueAllocator::__alloc(&raw mut (*this).__layout)
                )
            );
            __split_buffer::<Value>::emplace_back_value(v, __args);
            p = VectorLayoutValueAllocator::__relocate_with_pivot_value(&raw mut (*this).__layout, v, p);
        }
        Self::__make_iter(this, p)
    }
}

impl VectorZoneIntAllocator {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        VectorDestroyVectorZoneIntAllocator::call_i32(&mut VectorDestroyVectorZoneIntAllocator::new(this));
    }
}

impl VectorI32MapAllocator {
    #[inline]
    pub unsafe fn destroy_i32_map(this: *mut Self) {
        VectorDestroyVectorI32MapAllocator::call_i32_map(&mut VectorDestroyVectorI32MapAllocator::new(this));
    }

    #[inline]
    pub unsafe fn clear_i32_map(this: *mut Self) {
        Self::__base_destruct_at_end::<TreeNodeI32I32>(
            this,
            VectorLayoutI32MapAllocator::__begin_ptr(&raw mut (*this).__layout),
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i32_map(this: *mut Self) -> *mut MapI32I32PairAllocator {
        rt::object!(
            v = __split_buffer::<MapI32I32PairAllocator>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutI32MapAllocator::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutI32MapAllocator::end(v as *mut SplitBufferSizeLayoutI32MapAllocator);
        allocator_traits::<allocator<MapI32I32PairAllocator>>::construct_allocator_ref_2(
            *VectorLayoutI32MapAllocator::__alloc(&raw mut (*this).__layout),
            end,
        );
        end = end.add(1);
        SplitBufferSizeLayoutI32MapAllocator::__set_sentinel(v as *mut SplitBufferSizeLayoutI32MapAllocator, end);
        VectorLayoutI32MapAllocator::__relocate_i32(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i32_map(this: *mut Self) -> *mut MapI32I32PairAllocator {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<MapI32I32PairAllocator>>::construct_allocator_ref_2(
                *VectorLayoutI32MapAllocator::__alloc(&raw mut (*this).__layout),
                VectorLayoutI32MapAllocator::__end_ptr(&raw mut (*this).__layout),
            );
            VectorLayoutI32MapAllocator::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_i32_map(this);
        }
        VectorLayoutI32MapAllocator::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorStringMapAllocator {
    #[inline]
    pub unsafe fn destroy_string_map(this: *mut Self) {
        VectorDestroyVectorStringMapAllocator::call_string_map(&mut VectorDestroyVectorStringMapAllocator::new(this));
    }

    #[inline]
    pub unsafe fn clear_string_map(this: *mut Self) {
        Self::__base_destruct_at_end_string_map(
            this,
            VectorLayoutStringMapAllocator::__begin_ptr(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_string_map(this: *mut Self, __new_last: *mut MapValueString) {
        let mut soon_to_be_end = VectorLayoutStringMapAllocator::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<MapValueString>>::destroy_string_map(
                *VectorLayoutStringMapAllocator::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutStringMapAllocator::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }
}

impl VectorU8SpanPairAllocatorTestObject {
    #[inline]
    pub unsafe fn destroy_u8_span_pair(this: *mut Self) {
        VectorDestroyVectorU8SpanPairAllocatorTestObject::call_u8_span_pair(
            &mut VectorDestroyVectorU8SpanPairAllocatorTestObject::new(this),
        );
    }

    #[inline]
    pub unsafe fn clear_u8_span_pair(this: *mut Self) {
        Self::__base_destruct_at_end_u8_span_pair(
            this,
            VectorLayoutU8SpanPairAllocatorTestObject::__begin_ptr(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_u8_span_pair(this: *mut Self, __new_last: *mut PairU8SpanTestObject) {
        let mut soon_to_be_end = VectorLayoutU8SpanPairAllocatorTestObject::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<PairU8SpanTestObject>>::destroy_pair_3::<span<u8, *const u8>, TestObject>(
                *VectorLayoutU8SpanPairAllocatorTestObject::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutU8SpanPairAllocatorTestObject::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }
}

impl VectorStringPairAllocatorValue {
    #[inline]
    pub unsafe fn destroy_string_pair(this: *mut Self) {
        VectorDestroyVectorStringPairAllocatorValue::call_string_pair(
            &mut VectorDestroyVectorStringPairAllocatorValue::new(this),
        );
    }

    #[inline]
    pub unsafe fn clear_string_pair(this: *mut Self) {
        Self::__base_destruct_at_end_string_pair(
            this,
            VectorLayoutStringPairAllocatorValue::__begin_ptr(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_string_pair(
        this: *mut Self,
        __new_last: *mut PairStringBasicStringConstValue,
    ) {
        let mut soon_to_be_end = VectorLayoutStringPairAllocatorValue::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<PairStringBasicStringConstValue>>::destroy_string_pair_2(
                *VectorLayoutStringPairAllocatorValue::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutStringPairAllocatorValue::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }
}

impl VectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type_tuple(this: *mut Self) {
        VectorDestroyVectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::call_element_of_impl_corpus_type(&mut VectorDestroyVectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::new(this));
    }

    #[inline]
    pub unsafe fn push_back_move_element_of_impl_corpus_type(
        this: *mut Self,
        __x: *mut TupleCopyableAnyElementOfImplCorpusType_2,
    ) {
        Self::emplace_back_element_of_impl_corpus_type(this, __x);
    }

    #[inline]
    pub unsafe fn clear_element_of_impl_corpus_type(this: *mut Self) {
        Self::__base_destruct_at_end_element_of_impl_corpus_type(
            this,
            VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::__begin_ptr(
                &raw mut (*this).__layout,
            ),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_element_of_impl_corpus_type(
        this: *mut Self,
        __new_last: *mut TupleCopyableAnyElementOfImplCorpusType_2,
    ) {
        let mut soon_to_be_end =
            VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::__end_ptr(
                &raw mut (*this).__layout,
            );
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<TupleCopyableAnyElementOfImplCorpusType_2>>::destroy_element_of_impl_corpus_type(*VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::__alloc(&raw mut (*this).__layout), soon_to_be_end);
        }
        VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline]
    pub unsafe fn reserve_element_of_impl_corpus_type(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::object!(
                v = __split_buffer::<TupleCopyableAnyElementOfImplCorpusType_2>::construct(
                    __n,
                    Self::size(this),
                    *VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::__alloc(
                        &raw mut (*this).__layout
                    )
                )
            );
            VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::__relocate_element_of_impl_corpus_type(&raw mut (*this).__layout, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_element_of_impl_corpus_type(
        this: *mut Self,
        __args: *mut TupleCopyableAnyElementOfImplCorpusType_2,
    ) -> *mut TupleCopyableAnyElementOfImplCorpusType_2 {
        rt::object!(
            v = __split_buffer::<TupleCopyableAnyElementOfImplCorpusType_2>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::__alloc(
                    &raw mut (*this).__layout
                )
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::end(v as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny);
        allocator_traits::<allocator<TupleCopyableAnyElementOfImplCorpusType_2>>::construct_allocator_ref_6::<
            TupleCopyableAnyElementOfImplCorpusType_2,
            *mut TupleCopyableAnyElementOfImplCorpusType_2,
            false,
        >(
            *VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::__alloc(
                &raw mut (*this).__layout,
            ),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::__set_sentinel(v as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny, end);
        VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::__relocate_element_of_impl_corpus_type(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_element_of_impl_corpus_type(
        this: *mut Self,
        __args: *mut TupleCopyableAnyElementOfImplCorpusType_2,
    ) -> *mut TupleCopyableAnyElementOfImplCorpusType_2 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<TupleCopyableAnyElementOfImplCorpusType_2>>::construct_allocator_ref_6::<
                TupleCopyableAnyElementOfImplCorpusType_2,
                *mut TupleCopyableAnyElementOfImplCorpusType_2,
                false,
            >(
                *VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::__alloc(
                    &raw mut (*this).__layout,
                ),
                VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::__end_ptr(
                    &raw mut (*this).__layout,
                ),
                __args,
            );
            VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::__change_size(
                &raw mut (*this).__layout,
                1,
            );
        } else {
            Self::__emplace_back_slow_path_element_of_impl_corpus_type(this, __args);
        }
        VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::__end_ptr(
            &raw mut (*this).__layout,
        )
        .sub(1)
    }
}

impl VectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type_tuple(this: *mut Self) {
        VectorDestroyVectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny::call_element_of_impl_corpus_type(&mut VectorDestroyVectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny::new(this));
    }

    #[inline]
    pub unsafe fn push_back_move_element_of_impl_corpus_type(
        this: *mut Self,
        __x: *mut tuple_2<ElementOfImplCorpusType, CopyableAny>,
    ) {
        Self::emplace_back_element_of_impl_corpus_type(this, __x);
    }

    #[inline]
    pub unsafe fn clear_element_of_impl_corpus_type(this: *mut Self) {
        Self::__base_destruct_at_end_element_of_impl_corpus_type(
            this,
            VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny::__begin_ptr(
                &raw mut (*this).__layout,
            ),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_element_of_impl_corpus_type(
        this: *mut Self,
        __new_last: *mut tuple_2<ElementOfImplCorpusType, CopyableAny>,
    ) {
        let mut soon_to_be_end =
            VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny::__end_ptr(
                &raw mut (*this).__layout,
            );
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<AllocatorElementOfImplCorpusTypeTupleCopyableAny>::destroy_element_of_impl_corpus_type(
                *VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny::__alloc(
                    &raw mut (*this).__layout,
                ),
                soon_to_be_end,
            );
        }
        VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny::__set_bound_using_pointer(
            &raw mut (*this).__layout,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn reserve_element_of_impl_corpus_type(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::object!(
                v = SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny::construct(
                    __n,
                    Self::size(this),
                    *VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny::__alloc(
                        &raw mut (*this).__layout
                    )
                )
            );
            VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny::__relocate_element_of_impl_corpus_type(&raw mut (*this).__layout, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_element_of_impl_corpus_type(
        this: *mut Self,
        __args: *mut tuple_2<ElementOfImplCorpusType, CopyableAny>,
    ) -> *mut tuple_2<ElementOfImplCorpusType, CopyableAny> {
        rt::object!(
            v = SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny::__alloc(
                    &raw mut (*this).__layout
                )
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny::end(
            v as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny,
        );
        allocator_traits::<AllocatorElementOfImplCorpusTypeTupleCopyableAny>::construct_allocator_ref_6::<
            tuple_2<ElementOfImplCorpusType, CopyableAny>,
            *mut tuple_2<ElementOfImplCorpusType, CopyableAny>,
            false,
        >(
            *VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny::__alloc(
                &raw mut (*this).__layout,
            ),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny::__set_sentinel(
            v as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny,
            end,
        );
        VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny::__relocate_element_of_impl_corpus_type(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_element_of_impl_corpus_type(
        this: *mut Self,
        __args: *mut tuple_2<ElementOfImplCorpusType, CopyableAny>,
    ) -> *mut tuple_2<ElementOfImplCorpusType, CopyableAny> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<AllocatorElementOfImplCorpusTypeTupleCopyableAny>::construct_allocator_ref_6::<
                tuple_2<ElementOfImplCorpusType, CopyableAny>,
                *mut tuple_2<ElementOfImplCorpusType, CopyableAny>,
                false,
            >(
                *VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny::__alloc(
                    &raw mut (*this).__layout,
                ),
                VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny::__end_ptr(
                    &raw mut (*this).__layout,
                ),
                __args,
            );
            VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny::__change_size(
                &raw mut (*this).__layout,
                1,
            );
        } else {
            Self::__emplace_back_slow_path_element_of_impl_corpus_type(this, __args);
        }
        VectorLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny::__end_ptr(
            &raw mut (*this).__layout,
        )
        .sub(1)
    }
}

impl VectorElementOfImplCorpusTypeTupleAllocatorCopyableAny {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type_tuple(this: *mut Self) {
        VectorDestroyVectorElementOfImplCorpusTypeTupleAllocatorCopyableAny::call_element_of_impl_corpus_type(
            &mut VectorDestroyVectorElementOfImplCorpusTypeTupleAllocatorCopyableAny::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_move_element_of_impl_corpus_type(
        this: *mut Self,
        __x: *mut TupleElementOfImplCorpusTypeCopyableAny_2,
    ) {
        Self::emplace_back_element_of_impl_corpus_type(this, __x);
    }

    #[inline]
    pub unsafe fn clear_element_of_impl_corpus_type(this: *mut Self) {
        Self::__base_destruct_at_end_element_of_impl_corpus_type(
            this,
            VectorLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAny::__begin_ptr(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_element_of_impl_corpus_type(
        this: *mut Self,
        __new_last: *mut TupleElementOfImplCorpusTypeCopyableAny_2,
    ) {
        let mut soon_to_be_end =
            VectorLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAny::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<TupleElementOfImplCorpusTypeCopyableAny_2>>::destroy_element_of_impl_corpus_type(*VectorLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAny::__alloc(&raw mut (*this).__layout), soon_to_be_end);
        }
        VectorLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAny::__set_bound_using_pointer(
            &raw mut (*this).__layout,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn reserve_element_of_impl_corpus_type(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::object!(
                v = __split_buffer::<TupleElementOfImplCorpusTypeCopyableAny_2>::construct(
                    __n,
                    Self::size(this),
                    *VectorLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAny::__alloc(&raw mut (*this).__layout)
                )
            );
            VectorLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAny::__relocate_element_of_impl_corpus_type(
                &raw mut (*this).__layout,
                v,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_element_of_impl_corpus_type(
        this: *mut Self,
        __args: *mut TupleElementOfImplCorpusTypeCopyableAny_2,
    ) -> *mut TupleElementOfImplCorpusTypeCopyableAny_2 {
        rt::object!(
            v = __split_buffer::<TupleElementOfImplCorpusTypeCopyableAny_2>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAny::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType::end(
            v as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType,
        );
        allocator_traits::<allocator<TupleElementOfImplCorpusTypeCopyableAny_2>>::construct_allocator_ref_6::<
            TupleElementOfImplCorpusTypeCopyableAny_2,
            *mut TupleElementOfImplCorpusTypeCopyableAny_2,
            false,
        >(
            *VectorLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAny::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType::__set_sentinel(
            v as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType,
            end,
        );
        VectorLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAny::__relocate_element_of_impl_corpus_type(
            &raw mut (*this).__layout,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_element_of_impl_corpus_type(
        this: *mut Self,
        __args: *mut TupleElementOfImplCorpusTypeCopyableAny_2,
    ) -> *mut TupleElementOfImplCorpusTypeCopyableAny_2 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<TupleElementOfImplCorpusTypeCopyableAny_2>>::construct_allocator_ref_6::<
                TupleElementOfImplCorpusTypeCopyableAny_2,
                *mut TupleElementOfImplCorpusTypeCopyableAny_2,
                false,
            >(
                *VectorLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAny::__alloc(&raw mut (*this).__layout),
                VectorLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAny::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAny::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_element_of_impl_corpus_type(this, __args);
        }
        VectorLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAny::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorElementOfImplCorpusTypeTupleAllocatorBool {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type_tuple(this: *mut Self) {
        VectorDestroyVectorElementOfImplCorpusTypeTupleAllocatorBool::call_element_of_impl_corpus_type(
            &mut VectorDestroyVectorElementOfImplCorpusTypeTupleAllocatorBool::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_move_element_of_impl_corpus_type(
        this: *mut Self,
        __x: *mut TupleCopyableAnyTupleCopyableAny,
    ) {
        Self::emplace_back_element_of_impl_corpus_type(this, __x);
    }

    #[inline]
    pub unsafe fn clear_element_of_impl_corpus_type(this: *mut Self) {
        Self::__base_destruct_at_end_element_of_impl_corpus_type(
            this,
            VectorLayoutElementOfImplCorpusTypeTupleAllocatorBool::__begin_ptr(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_element_of_impl_corpus_type(
        this: *mut Self,
        __new_last: *mut TupleCopyableAnyTupleCopyableAny,
    ) {
        let mut soon_to_be_end =
            VectorLayoutElementOfImplCorpusTypeTupleAllocatorBool::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<TupleCopyableAnyTupleCopyableAny>>::destroy_element_of_impl_corpus_type(
                *VectorLayoutElementOfImplCorpusTypeTupleAllocatorBool::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutElementOfImplCorpusTypeTupleAllocatorBool::__set_bound_using_pointer(
            &raw mut (*this).__layout,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn reserve_element_of_impl_corpus_type(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::object!(
                v = __split_buffer::<TupleCopyableAnyTupleCopyableAny>::construct(
                    __n,
                    Self::size(this),
                    *VectorLayoutElementOfImplCorpusTypeTupleAllocatorBool::__alloc(&raw mut (*this).__layout)
                )
            );
            VectorLayoutElementOfImplCorpusTypeTupleAllocatorBool::__relocate_element_of_impl_corpus_type(
                &raw mut (*this).__layout,
                v,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_element_of_impl_corpus_type(
        this: *mut Self,
        __args: *mut TupleCopyableAnyTupleCopyableAny,
    ) -> *mut TupleCopyableAnyTupleCopyableAny {
        rt::object!(
            v = __split_buffer::<TupleCopyableAnyTupleCopyableAny>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutElementOfImplCorpusTypeTupleAllocatorBool::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny::end(
            v as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny,
        );
        allocator_traits::<allocator<TupleCopyableAnyTupleCopyableAny>>::construct_allocator_ref_6::<
            TupleCopyableAnyTupleCopyableAny,
            *mut TupleCopyableAnyTupleCopyableAny,
            false,
        >(
            *VectorLayoutElementOfImplCorpusTypeTupleAllocatorBool::__alloc(&raw mut (*this).__layout), end, __args
        );
        end = end.add(1);
        SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny::__set_sentinel(
            v as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny,
            end,
        );
        VectorLayoutElementOfImplCorpusTypeTupleAllocatorBool::__relocate_element_of_impl_corpus_type(
            &raw mut (*this).__layout,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_element_of_impl_corpus_type(
        this: *mut Self,
        __args: *mut TupleCopyableAnyTupleCopyableAny,
    ) -> *mut TupleCopyableAnyTupleCopyableAny {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<TupleCopyableAnyTupleCopyableAny>>::construct_allocator_ref_6::<
                TupleCopyableAnyTupleCopyableAny,
                *mut TupleCopyableAnyTupleCopyableAny,
                false,
            >(
                *VectorLayoutElementOfImplCorpusTypeTupleAllocatorBool::__alloc(&raw mut (*this).__layout),
                VectorLayoutElementOfImplCorpusTypeTupleAllocatorBool::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutElementOfImplCorpusTypeTupleAllocatorBool::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_element_of_impl_corpus_type(this, __args);
        }
        VectorLayoutElementOfImplCorpusTypeTupleAllocatorBool::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorI32TupleAllocatorI32Tuple {
    #[inline]
    pub unsafe fn destroy_i32_tuple(this: *mut Self) {
        VectorDestroyVectorI32TupleAllocatorI32Tuple::call_i32_tuple(
            &mut VectorDestroyVectorI32TupleAllocatorI32Tuple::new(this),
        );
    }

    #[inline]
    pub unsafe fn clear_i32_tuple(this: *mut Self) {
        Self::__base_destruct_at_end_i32(
            this,
            VectorLayoutI32TupleAllocatorI32Tuple::__begin_ptr(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_i32(this: *mut Self, __new_last: *mut TupleI32U8U8) {
        let mut soon_to_be_end = VectorLayoutI32TupleAllocatorI32Tuple::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<TupleI32U8U8>>::destroy_i32_tuple(
                *VectorLayoutI32TupleAllocatorI32Tuple::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutI32TupleAllocatorI32Tuple::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }
}

impl VectorI32TupleAllocatorU8 {
    #[inline]
    pub unsafe fn destroy_i32_tuple(this: *mut Self) {
        VectorDestroyVectorI32TupleAllocatorU8::call_i32_tuple(&mut VectorDestroyVectorI32TupleAllocatorU8::new(this));
    }

    #[inline]
    pub unsafe fn clear_i32_tuple(this: *mut Self) {
        Self::__base_destruct_at_end_i32(this, VectorLayoutI32TupleAllocatorU8::__begin_ptr(&raw mut (*this).__layout));
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_i32(this: *mut Self, __new_last: *mut TupleI32U8U8Allocator) {
        let mut soon_to_be_end = VectorLayoutI32TupleAllocatorU8::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<TupleI32U8U8Allocator>>::destroy_i32_tuple(
                *VectorLayoutI32TupleAllocatorU8::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutI32TupleAllocatorU8::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }
}

impl VectorU8TupleListTupleListTupleAllocator {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_tuple(this: *mut Self) {
        VectorDestroyVectorU8TupleListTupleListTupleAllocator::call_u8_tuple_list_tuple_list_tuple(
            &mut VectorDestroyVectorU8TupleListTupleListTupleAllocator::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_move_u8_tuple_list_tuple_list_tuple(
        this: *mut Self,
        __x: *mut TupleElementOfImplCorpusTypeListU8,
    ) {
        Self::emplace_back_u8_tuple_list_tuple_list_tuple(this, __x);
    }

    #[inline]
    pub unsafe fn clear_u8_tuple_list_tuple_list_tuple(this: *mut Self) {
        Self::__base_destruct_at_end_u8_tuple_list_tuple_list_tuple(
            this,
            VectorLayoutU8TupleListTupleListTupleAllocator::__begin_ptr(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_u8_tuple_list_tuple_list_tuple(
        this: *mut Self,
        __new_last: *mut TupleElementOfImplCorpusTypeListU8,
    ) {
        let mut soon_to_be_end = VectorLayoutU8TupleListTupleListTupleAllocator::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<TupleElementOfImplCorpusTypeListU8>>::destroy_u8_tuple_list_tuple_list_tuple(
                *VectorLayoutU8TupleListTupleListTupleAllocator::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutU8TupleListTupleListTupleAllocator::__set_bound_using_pointer(
            &raw mut (*this).__layout,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn reserve_u8(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::object!(
                v = __split_buffer::<TupleElementOfImplCorpusTypeListU8>::construct(
                    __n,
                    Self::size(this),
                    *VectorLayoutU8TupleListTupleListTupleAllocator::__alloc(&raw mut (*this).__layout)
                )
            );
            VectorLayoutU8TupleListTupleListTupleAllocator::__relocate_u8_tuple_list_tuple_list_tuple(
                &raw mut (*this).__layout,
                v,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_u8_tuple_list_tuple_list_tuple(
        this: *mut Self,
        __args: *mut TupleElementOfImplCorpusTypeListU8,
    ) -> *mut TupleElementOfImplCorpusTypeListU8 {
        rt::object!(
            v = __split_buffer::<TupleElementOfImplCorpusTypeListU8>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutU8TupleListTupleListTupleAllocator::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator::end(
            v as *mut SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator,
        );
        allocator_traits::<allocator<TupleElementOfImplCorpusTypeListU8>>::construct_ref_4::<
            allocator<TupleElementOfImplCorpusTypeListU8>,
            TupleElementOfImplCorpusTypeListU8,
            *mut TupleElementOfImplCorpusTypeListU8,
            0,
            0,
        >(*VectorLayoutU8TupleListTupleListTupleAllocator::__alloc(&raw mut (*this).__layout), end, __args);
        end = end.add(1);
        SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator::__set_sentinel(
            v as *mut SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator,
            end,
        );
        VectorLayoutU8TupleListTupleListTupleAllocator::__relocate_u8_tuple_list_tuple_list_tuple(
            &raw mut (*this).__layout,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_u8_tuple_list_tuple_list_tuple(
        this: *mut Self,
        __args: *mut TupleElementOfImplCorpusTypeListU8,
    ) -> *mut TupleElementOfImplCorpusTypeListU8 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<TupleElementOfImplCorpusTypeListU8>>::construct_ref_4::<
                allocator<TupleElementOfImplCorpusTypeListU8>,
                TupleElementOfImplCorpusTypeListU8,
                *mut TupleElementOfImplCorpusTypeListU8,
                0,
                0,
            >(
                *VectorLayoutU8TupleListTupleListTupleAllocator::__alloc(&raw mut (*this).__layout),
                VectorLayoutU8TupleListTupleListTupleAllocator::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutU8TupleListTupleListTupleAllocator::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_u8_tuple_list_tuple_list_tuple(this, __args);
        }
        VectorLayoutU8TupleListTupleListTupleAllocator::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorVariantTupleVariantTupleListTupleAllocator {
    #[inline]
    pub unsafe fn destroy_tuple_variant_tuple_variant_tuple_list_tuple(this: *mut Self) {
        VectorDestroyVectorVariantTupleVariantTupleListTupleAllocator::call_tuple_variant_tuple_variant_tuple_list_tuple(&mut VectorDestroyVectorVariantTupleVariantTupleListTupleAllocator::new(this));
    }

    #[inline]
    pub unsafe fn push_back_move_tuple_variant_tuple_variant_tuple_list_tuple(
        this: *mut Self,
        __x: *mut tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
    ) {
        Self::emplace_back_tuple_variant_tuple_variant_tuple_list_tuple(this, __x);
    }

    #[inline]
    pub unsafe fn clear_tuple_variant_tuple_variant_tuple_list_tuple(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_variant_tuple_variant_tuple_list_tuple(
            this,
            VectorLayoutVariantTupleVariantTupleListTupleAllocator::__begin_ptr(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_variant_tuple_variant_tuple_list_tuple(
        this: *mut Self,
        __new_last: *mut tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
    ) {
        let mut soon_to_be_end =
            VectorLayoutVariantTupleVariantTupleListTupleAllocator::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            AllocatorTraitsTupleVariantTupleVariantTupleListTuple::destroy_tuple_variant_tuple_variant_tuple_list_tuple(
                *VectorLayoutVariantTupleVariantTupleListTupleAllocator::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutVariantTupleVariantTupleListTupleAllocator::__set_bound_using_pointer(
            &raw mut (*this).__layout,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn reserve_variant_tuple_variant_tuple_list_tuple_allocator(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::object!(v = __split_buffer::<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>>::construct(__n, Self::size(this), *VectorLayoutVariantTupleVariantTupleListTupleAllocator::__alloc(&raw mut (*this).__layout)));
            VectorLayoutVariantTupleVariantTupleListTupleAllocator::__relocate_tuple_variant_tuple_variant_tuple_list_tuple(&raw mut (*this).__layout, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_tuple_variant_tuple_variant_tuple_list_tuple(
        this: *mut Self,
        __args: *mut tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
    ) -> *mut tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator> {
        rt::object!(
            v = __split_buffer::<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutVariantTupleVariantTupleListTupleAllocator::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator::end(
            v as *mut SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator,
        );
        AllocatorTraitsTupleVariantTupleVariantTupleListTuple::construct_ref_4::<
            allocator<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>>,
            tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
            *mut tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
            0,
            0,
        >(
            *VectorLayoutVariantTupleVariantTupleListTupleAllocator::__alloc(&raw mut (*this).__layout), end, __args
        );
        end = end.add(1);
        SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator::__set_sentinel(
            v as *mut SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator,
            end,
        );
        VectorLayoutVariantTupleVariantTupleListTupleAllocator::__relocate_tuple_variant_tuple_variant_tuple_list_tuple(
            &raw mut (*this).__layout,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_tuple_variant_tuple_variant_tuple_list_tuple(
        this: *mut Self,
        __args: *mut tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
    ) -> *mut tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator> {
        if Self::size(this) != Self::capacity(this) {
            AllocatorTraitsTupleVariantTupleVariantTupleListTuple::construct_ref_4::<
                allocator<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>>,
                tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
                *mut tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
                0,
                0,
            >(
                *VectorLayoutVariantTupleVariantTupleListTupleAllocator::__alloc(&raw mut (*this).__layout),
                VectorLayoutVariantTupleVariantTupleListTupleAllocator::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutVariantTupleVariantTupleListTupleAllocator::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_tuple_variant_tuple_variant_tuple_list_tuple(this, __args);
        }
        VectorLayoutVariantTupleVariantTupleListTupleAllocator::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorCopyableAnyTupleTupleAllocatorCopyableAny {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        VectorDestroyVectorCopyableAnyTupleTupleAllocatorCopyableAny::call_copyable_any(
            &mut VectorDestroyVectorCopyableAnyTupleTupleAllocatorCopyableAny::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_move_copyable_any(this: *mut Self, __x: *mut TupleCopyableAnyCopyableAnyTupleCopyableAny) {
        Self::emplace_back_copyable_any(this, __x);
    }

    #[inline]
    pub unsafe fn clear_copyable_any(this: *mut Self) {
        Self::__base_destruct_at_end_copyable_any(
            this,
            VectorLayoutCopyableAnyTupleTupleAllocatorCopyableAny::__begin_ptr(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_copyable_any(
        this: *mut Self,
        __new_last: *mut TupleCopyableAnyCopyableAnyTupleCopyableAny,
    ) {
        let mut soon_to_be_end =
            VectorLayoutCopyableAnyTupleTupleAllocatorCopyableAny::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<TupleCopyableAnyCopyableAnyTupleCopyableAny>>::destroy_copyable_any(
                *VectorLayoutCopyableAnyTupleTupleAllocatorCopyableAny::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutCopyableAnyTupleTupleAllocatorCopyableAny::__set_bound_using_pointer(
            &raw mut (*this).__layout,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn reserve_copyable_any(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::object!(
                v = __split_buffer::<TupleCopyableAnyCopyableAnyTupleCopyableAny>::construct(
                    __n,
                    Self::size(this),
                    *VectorLayoutCopyableAnyTupleTupleAllocatorCopyableAny::__alloc(&raw mut (*this).__layout)
                )
            );
            VectorLayoutCopyableAnyTupleTupleAllocatorCopyableAny::__relocate_copyable_any(
                &raw mut (*this).__layout,
                v,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_copyable_any(
        this: *mut Self,
        __args: *mut TupleCopyableAnyCopyableAnyTupleCopyableAny,
    ) -> *mut TupleCopyableAnyCopyableAnyTupleCopyableAny {
        rt::object!(
            v = __split_buffer::<TupleCopyableAnyCopyableAnyTupleCopyableAny>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutCopyableAnyTupleTupleAllocatorCopyableAny::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny::end(
            v as *mut SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny,
        );
        allocator_traits::<allocator<TupleCopyableAnyCopyableAnyTupleCopyableAny>>::construct_allocator_ref_6::<
            TupleCopyableAnyCopyableAnyTupleCopyableAny,
            *mut TupleCopyableAnyCopyableAnyTupleCopyableAny,
            false,
        >(
            *VectorLayoutCopyableAnyTupleTupleAllocatorCopyableAny::__alloc(&raw mut (*this).__layout), end, __args
        );
        end = end.add(1);
        SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny::__set_sentinel(
            v as *mut SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny,
            end,
        );
        VectorLayoutCopyableAnyTupleTupleAllocatorCopyableAny::__relocate_copyable_any(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_copyable_any(
        this: *mut Self,
        __args: *mut TupleCopyableAnyCopyableAnyTupleCopyableAny,
    ) -> *mut TupleCopyableAnyCopyableAnyTupleCopyableAny {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<TupleCopyableAnyCopyableAnyTupleCopyableAny>>::construct_allocator_ref_6::<
                TupleCopyableAnyCopyableAnyTupleCopyableAny,
                *mut TupleCopyableAnyCopyableAnyTupleCopyableAny,
                false,
            >(
                *VectorLayoutCopyableAnyTupleTupleAllocatorCopyableAny::__alloc(&raw mut (*this).__layout),
                VectorLayoutCopyableAnyTupleTupleAllocatorCopyableAny::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutCopyableAnyTupleTupleAllocatorCopyableAny::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_copyable_any(this, __args);
        }
        VectorLayoutCopyableAnyTupleTupleAllocatorCopyableAny::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorTupleListTupleListTupleTupleAllocator {
    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_tuple_tuple(this: *mut Self) {
        VectorDestroyVectorTupleListTupleListTupleTupleAllocator::call_u8_tuple_list_tuple_list_tuple_tuple(
            &mut VectorDestroyVectorTupleListTupleListTupleTupleAllocator::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_move_u8_tuple_list_tuple_list_tuple_tuple(
        this: *mut Self,
        __x: *mut tuple<TupleElementOfImplCorpusTypeListU8>,
    ) {
        Self::emplace_back_u8_tuple_list_tuple_list_tuple_tuple(this, __x);
    }

    #[inline]
    pub unsafe fn clear_u8_tuple_list_tuple_list_tuple_tuple(this: *mut Self) {
        Self::__base_destruct_at_end_u8_tuple_list_tuple_list_tuple_tuple(
            this,
            VectorLayoutTupleListTupleListTupleTupleAllocator::__begin_ptr(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_u8_tuple_list_tuple_list_tuple_tuple(
        this: *mut Self,
        __new_last: *mut tuple<TupleElementOfImplCorpusTypeListU8>,
    ) {
        let mut soon_to_be_end =
            VectorLayoutTupleListTupleListTupleTupleAllocator::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            AllocatorTraitsU8TupleListTupleListTupleTuple::destroy_u8_tuple_list_tuple_list_tuple_tuple(
                *VectorLayoutTupleListTupleListTupleTupleAllocator::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutTupleListTupleListTupleTupleAllocator::__set_bound_using_pointer(
            &raw mut (*this).__layout,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn reserve_tuple(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::object!(
                v = __split_buffer::<tuple<TupleElementOfImplCorpusTypeListU8>>::construct(
                    __n,
                    Self::size(this),
                    *VectorLayoutTupleListTupleListTupleTupleAllocator::__alloc(&raw mut (*this).__layout)
                )
            );
            VectorLayoutTupleListTupleListTupleTupleAllocator::__relocate_u8_tuple_list_tuple_list_tuple_tuple(
                &raw mut (*this).__layout,
                v,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_u8_tuple_list_tuple_list_tuple_tuple(
        this: *mut Self,
        __args: *mut tuple<TupleElementOfImplCorpusTypeListU8>,
    ) -> *mut tuple<TupleElementOfImplCorpusTypeListU8> {
        rt::object!(
            v = __split_buffer::<tuple<TupleElementOfImplCorpusTypeListU8>>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutTupleListTupleListTupleTupleAllocator::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator::end(
            v as *mut SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator,
        );
        AllocatorTraitsU8TupleListTupleListTupleTuple::construct_ref_4::<
            allocator<tuple<TupleElementOfImplCorpusTypeListU8>>,
            tuple<TupleElementOfImplCorpusTypeListU8>,
            *mut tuple<TupleElementOfImplCorpusTypeListU8>,
            0,
            0,
        >(*VectorLayoutTupleListTupleListTupleTupleAllocator::__alloc(&raw mut (*this).__layout), end, __args);
        end = end.add(1);
        SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator::__set_sentinel(
            v as *mut SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator,
            end,
        );
        VectorLayoutTupleListTupleListTupleTupleAllocator::__relocate_u8_tuple_list_tuple_list_tuple_tuple(
            &raw mut (*this).__layout,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_u8_tuple_list_tuple_list_tuple_tuple(
        this: *mut Self,
        __args: *mut tuple<TupleElementOfImplCorpusTypeListU8>,
    ) -> *mut tuple<TupleElementOfImplCorpusTypeListU8> {
        if Self::size(this) != Self::capacity(this) {
            AllocatorTraitsU8TupleListTupleListTupleTuple::construct_ref_4::<
                allocator<tuple<TupleElementOfImplCorpusTypeListU8>>,
                tuple<TupleElementOfImplCorpusTypeListU8>,
                *mut tuple<TupleElementOfImplCorpusTypeListU8>,
                0,
                0,
            >(
                *VectorLayoutTupleListTupleListTupleTupleAllocator::__alloc(&raw mut (*this).__layout),
                VectorLayoutTupleListTupleListTupleTupleAllocator::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutTupleListTupleListTupleTupleAllocator::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_u8_tuple_list_tuple_list_tuple_tuple(this, __args);
        }
        VectorLayoutTupleListTupleListTupleTupleAllocator::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorVariantTupleListTupleVariantTupleAllocator {
    #[inline]
    pub unsafe fn destroy_tuple_variant_tuple_list_tuple_variant_tuple(this: *mut Self) {
        VectorDestroyVectorVariantTupleListTupleVariantTupleAllocator::call_tuple_variant_tuple_list_tuple_variant_tuple(&mut VectorDestroyVectorVariantTupleListTupleVariantTupleAllocator::new(this));
    }

    #[inline]
    pub unsafe fn push_back_move_tuple_variant_tuple_list_tuple_variant_tuple(
        this: *mut Self,
        __x: *mut TupleBoolElementOfImplCorpusType,
    ) {
        Self::emplace_back_tuple_variant_tuple_list_tuple_variant_tuple(this, __x);
    }

    #[inline]
    pub unsafe fn clear_tuple_variant_tuple_list_tuple_variant_tuple(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_variant_tuple_list_tuple_variant_tuple(
            this,
            VectorLayoutVariantTupleListTupleVariantTupleAllocator::__begin_ptr(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_variant_tuple_list_tuple_variant_tuple(
        this: *mut Self,
        __new_last: *mut TupleBoolElementOfImplCorpusType,
    ) {
        let mut soon_to_be_end =
            VectorLayoutVariantTupleListTupleVariantTupleAllocator::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<TupleBoolElementOfImplCorpusType>>::destroy_tuple_variant_tuple_list_tuple_variant_tuple(*VectorLayoutVariantTupleListTupleVariantTupleAllocator::__alloc(&raw mut (*this).__layout), soon_to_be_end);
        }
        VectorLayoutVariantTupleListTupleVariantTupleAllocator::__set_bound_using_pointer(
            &raw mut (*this).__layout,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn reserve_variant_tuple_list_tuple_variant_tuple_allocator(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::object!(
                v = __split_buffer::<TupleBoolElementOfImplCorpusType>::construct(
                    __n,
                    Self::size(this),
                    *VectorLayoutVariantTupleListTupleVariantTupleAllocator::__alloc(&raw mut (*this).__layout)
                )
            );
            VectorLayoutVariantTupleListTupleVariantTupleAllocator::__relocate_tuple_variant_tuple_list_tuple_variant_tuple(&raw mut (*this).__layout, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_tuple_variant_tuple_list_tuple_variant_tuple(
        this: *mut Self,
        __args: *mut TupleBoolElementOfImplCorpusType,
    ) -> *mut TupleBoolElementOfImplCorpusType {
        rt::object!(
            v = __split_buffer::<TupleBoolElementOfImplCorpusType>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutVariantTupleListTupleVariantTupleAllocator::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator::end(
            v as *mut SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator,
        );
        allocator_traits::<allocator<TupleBoolElementOfImplCorpusType>>::construct_ref_4::<
            allocator<TupleBoolElementOfImplCorpusType>,
            TupleBoolElementOfImplCorpusType,
            *mut TupleBoolElementOfImplCorpusType,
            0,
            0,
        >(
            *VectorLayoutVariantTupleListTupleVariantTupleAllocator::__alloc(&raw mut (*this).__layout), end, __args
        );
        end = end.add(1);
        SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator::__set_sentinel(
            v as *mut SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator,
            end,
        );
        VectorLayoutVariantTupleListTupleVariantTupleAllocator::__relocate_tuple_variant_tuple_list_tuple_variant_tuple(
            &raw mut (*this).__layout,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_tuple_variant_tuple_list_tuple_variant_tuple(
        this: *mut Self,
        __args: *mut TupleBoolElementOfImplCorpusType,
    ) -> *mut TupleBoolElementOfImplCorpusType {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<TupleBoolElementOfImplCorpusType>>::construct_ref_4::<
                allocator<TupleBoolElementOfImplCorpusType>,
                TupleBoolElementOfImplCorpusType,
                *mut TupleBoolElementOfImplCorpusType,
                0,
                0,
            >(
                *VectorLayoutVariantTupleListTupleVariantTupleAllocator::__alloc(&raw mut (*this).__layout),
                VectorLayoutVariantTupleListTupleVariantTupleAllocator::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutVariantTupleListTupleVariantTupleAllocator::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_tuple_variant_tuple_list_tuple_variant_tuple(this, __args);
        }
        VectorLayoutVariantTupleListTupleVariantTupleAllocator::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorModuleVectorTupleAllocator {
    #[inline]
    pub unsafe fn destroy_module(this: *mut Self) {
        VectorDestroyVectorModuleVectorTupleAllocator::call_module(
            &mut VectorDestroyVectorModuleVectorTupleAllocator::new(this),
        );
    }

    #[inline]
    pub unsafe fn clear_module(this: *mut Self) {
        Self::__base_destruct_at_end_module(
            this,
            VectorLayoutModuleVectorTupleAllocator::__begin_ptr(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_module(this: *mut Self, __new_last: *mut tuple<VectorModuleAllocator>) {
        let mut soon_to_be_end = VectorLayoutModuleVectorTupleAllocator::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            AllocatorTraitsModuleVectorTuple::destroy_module(
                *VectorLayoutModuleVectorTupleAllocator::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutModuleVectorTupleAllocator::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }
}

impl VectorWasmOpcodeFuzzBinopOp {
    #[inline]
    pub unsafe fn destroy_wasm_opcode(this: *mut Self) {
        VectorDestroyVectorWasmOpcodeFuzzBinopOp::call_wasm_opcode(&mut VectorDestroyVectorWasmOpcodeFuzzBinopOp::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn clear_wasm_opcode(this: *mut Self) {
        Self::__base_destruct_at_end_wasm_opcode(
            this,
            VectorLayoutWasmOpcodeFuzzBinopOp::__begin_ptr(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_wasm_opcode(
        this: *mut Self,
        __new_last: *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    ) {
        let mut soon_to_be_end = VectorLayoutWasmOpcodeFuzzBinopOp::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>::destroy_wasm_opcode(
                *VectorLayoutWasmOpcodeFuzzBinopOp::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutWasmOpcodeFuzzBinopOp::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }
}

impl VectorElementOfImplCorpusTypeVariantAllocatorI8U8 {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type_variant(this: *mut Self) {
        VectorDestroyVectorElementOfImplCorpusTypeVariantAllocatorI8U8::call(
            &mut VectorDestroyVectorElementOfImplCorpusTypeVariantAllocatorI8U8::new(this),
        );
    }

    #[inline]
    pub unsafe fn construct_copy_element_of_impl_corpus_type(this: *mut Self, __x: *const Self) {
        (*this).__layout = VectorLayoutElementOfImplCorpusTypeVariantAllocatorI8U8::with_a_allocator(
            allocator_traits::<allocator<VariantI8U8>>::select_on_container_copy_construction(
                *VectorLayoutElementOfImplCorpusTypeVariantAllocatorI8U8::__alloc_const(&raw const (*__x).__layout),
            ),
        );
        Self::__init_with_size_element_of_impl_corpus_type(
            this,
            VectorLayoutElementOfImplCorpusTypeVariantAllocatorI8U8::__begin_ptr_const(&raw const (*__x).__layout),
            VectorLayoutElementOfImplCorpusTypeVariantAllocatorI8U8::__end_ptr_const(&raw const (*__x).__layout),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_element_of_impl_corpus_type(
        this: *mut Self,
        __first: *const VariantI8U8,
        __last: *const VariantI8U8,
        __n: usize,
    ) {
        let mut guard =
            rt::room!(__exception_guard_noexceptions<VectorDestroyVectorElementOfImplCorpusTypeVariantAllocatorI8U8>);
        __make_exception_guard::<
            __exception_guard_noexceptions<VectorDestroyVectorElementOfImplCorpusTypeVariantAllocatorI8U8>,
            VectorDestroyVectorElementOfImplCorpusTypeVariantAllocatorI8U8,
        >(&raw mut guard, VectorDestroyVectorElementOfImplCorpusTypeVariantAllocatorI8U8::new(this));
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_element_of_impl_corpus_type(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<VectorDestroyVectorElementOfImplCorpusTypeVariantAllocatorI8U8>::__complete(
            &raw mut guard,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_element_of_impl_corpus_type(
        this: *mut Self,
        __first: *const VariantI8U8,
        __last: *const VariantI8U8,
        __n: usize,
    ) {
        rt::scoped!(
            VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorI8U8,
            tx = VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorI8U8::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy::<
            VariantI8U8,
            *const VariantI8U8,
            *const VariantI8U8,
            AllocatorDestroyRangeReverseElementOfImplCorpusTypeVariantU8,
        >(
            VectorLayoutElementOfImplCorpusTypeVariantAllocatorI8U8::__alloc(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }
}

impl VectorElementOfImplCorpusTypeVariantAllocatorI8U16 {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type_variant(this: *mut Self) {
        VectorDestroyVectorElementOfImplCorpusTypeVariantAllocatorI8U16::call(
            &mut VectorDestroyVectorElementOfImplCorpusTypeVariantAllocatorI8U16::new(this),
        );
    }

    #[inline]
    pub unsafe fn construct_copy_element_of_impl_corpus_type(this: *mut Self, __x: *const Self) {
        (*this).__layout = VectorLayoutElementOfImplCorpusTypeVariantAllocatorI8U16::with_a_allocator(
            allocator_traits::<allocator<VariantI8U16>>::select_on_container_copy_construction(
                *VectorLayoutElementOfImplCorpusTypeVariantAllocatorI8U16::__alloc_const(&raw const (*__x).__layout),
            ),
        );
        Self::__init_with_size_element_of_impl_corpus_type(
            this,
            VectorLayoutElementOfImplCorpusTypeVariantAllocatorI8U16::__begin_ptr_const(&raw const (*__x).__layout),
            VectorLayoutElementOfImplCorpusTypeVariantAllocatorI8U16::__end_ptr_const(&raw const (*__x).__layout),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_element_of_impl_corpus_type(
        this: *mut Self,
        __first: *const VariantI8U16,
        __last: *const VariantI8U16,
        __n: usize,
    ) {
        let mut guard =
            rt::room!(__exception_guard_noexceptions<VectorDestroyVectorElementOfImplCorpusTypeVariantAllocatorI8U16>);
        __make_exception_guard::<
            __exception_guard_noexceptions<VectorDestroyVectorElementOfImplCorpusTypeVariantAllocatorI8U16>,
            VectorDestroyVectorElementOfImplCorpusTypeVariantAllocatorI8U16,
        >(&raw mut guard, VectorDestroyVectorElementOfImplCorpusTypeVariantAllocatorI8U16::new(this));
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_element_of_impl_corpus_type(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<VectorDestroyVectorElementOfImplCorpusTypeVariantAllocatorI8U16>::__complete(
            &raw mut guard,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_element_of_impl_corpus_type(
        this: *mut Self,
        __first: *const VariantI8U16,
        __last: *const VariantI8U16,
        __n: usize,
    ) {
        rt::scoped!(
            VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorI8U16,
            tx = VectorConstructTransactionElementOfImplCorpusTypeVariantAllocatorI8U16::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy::<
            VariantI8U16,
            *const VariantI8U16,
            *const VariantI8U16,
            AllocatorDestroyRangeReverseElementOfImplCorpusTypeVariantU16,
        >(
            VectorLayoutElementOfImplCorpusTypeVariantAllocatorI8U16::__alloc(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }
}

impl VectorValueVectorAllocator {
    #[inline]
    pub unsafe fn destroy_value_vector(this: *mut Self) {
        VectorDestroyVectorValueVectorAllocator::call_value_vector(&mut VectorDestroyVectorValueVectorAllocator::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn clear_value_vector(this: *mut Self) {
        Self::__base_destruct_at_end_value_vector(
            this,
            VectorLayoutValueVectorAllocator::__begin_ptr(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_value_vector(this: *mut Self, __new_last: *mut VectorValueAllocator) {
        let mut soon_to_be_end = VectorLayoutValueVectorAllocator::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<VectorValueAllocator>>::destroy_value_vector(
                *VectorLayoutValueVectorAllocator::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutValueVectorAllocator::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }
}

impl VectorStringMatcherAllocator {
    #[inline]
    pub unsafe fn destroy_string_matcher(this: *mut Self) {
        VectorDestroyVectorStringMatcherAllocator::call_string_matcher(
            &mut VectorDestroyVectorStringMatcherAllocator::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_move_string_matcher(this: *mut Self, __x: *mut MatcherString) {
        Self::emplace_back_string_matcher(this, __x);
    }

    #[inline]
    pub unsafe fn clear_string_matcher(this: *mut Self) {
        Self::__base_destruct_at_end_string_matcher(
            this,
            VectorLayoutStringMatcherAllocator::__begin_ptr(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_string_matcher(this: *mut Self, __new_last: *mut MatcherString) {
        let mut soon_to_be_end = VectorLayoutStringMatcherAllocator::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<MatcherString>>::destroy_string_matcher(
                *VectorLayoutStringMatcherAllocator::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutStringMatcherAllocator::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline]
    pub unsafe fn reserve_string(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::object!(
                v = __split_buffer::<MatcherString>::construct(
                    __n,
                    Self::size(this),
                    *VectorLayoutStringMatcherAllocator::__alloc(&raw mut (*this).__layout)
                )
            );
            VectorLayoutStringMatcherAllocator::__relocate_string_matcher(&raw mut (*this).__layout, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_matcher(
        this: *mut Self,
        __args: *mut MatcherString,
    ) -> *mut MatcherString {
        rt::object!(
            v = __split_buffer::<MatcherString>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutStringMatcherAllocator::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            SplitBufferSizeLayoutStringMatcherAllocator::end(v as *mut SplitBufferSizeLayoutStringMatcherAllocator);
        allocator_traits::<allocator<MatcherString>>::construct_allocator_ref_6::<
            MatcherString,
            *mut MatcherString,
            false,
        >(*VectorLayoutStringMatcherAllocator::__alloc(&raw mut (*this).__layout), end, __args);
        end = end.add(1);
        SplitBufferSizeLayoutStringMatcherAllocator::__set_sentinel(
            v as *mut SplitBufferSizeLayoutStringMatcherAllocator,
            end,
        );
        VectorLayoutStringMatcherAllocator::__relocate_string_matcher(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_matcher(this: *mut Self, __args: *mut MatcherString) -> *mut MatcherString {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<MatcherString>>::construct_allocator_ref_6::<
                MatcherString,
                *mut MatcherString,
                false,
            >(
                *VectorLayoutStringMatcherAllocator::__alloc(&raw mut (*this).__layout),
                VectorLayoutStringMatcherAllocator::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutStringMatcherAllocator::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string_matcher(this, __args);
        }
        VectorLayoutStringMatcherAllocator::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl vector_2<usize, StrongRootAllocatorUsize> {
    #[inline]
    pub unsafe fn index(this: *mut Self, __n: usize) -> *mut usize {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_2::<usize, StrongRootAllocatorUsize>::__begin_ptr(&raw mut (*this).__layout).add(__n)
    }
}

impl VectorNodePtrMatcherAllocator {
    ///
    /// [vector.modifiers], modifiers
    ///
    #[inline]
    pub unsafe fn push_back_node(this: *mut Self, __x: *const Matcher<*mut Node>) {
        Self::emplace_back_matcher::<*const Matcher<*mut Node>>(this, __x);
    }
}

impl VectorGCedBasicMemberAllocator {
    #[inline]
    pub unsafe fn push_back_move_g_ced(this: *mut Self, __x: *mut BasicMemberGCedConstUntracedMemberTag) {
        Self::emplace_back_g_ced(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_g_ced(
        this: *mut Self,
        __args: *mut BasicMemberGCedConstUntracedMemberTag,
    ) -> *mut BasicMemberGCedConstUntracedMemberTag {
        rt::object!(
            v = __split_buffer::<BasicMemberGCedConstUntracedMemberTag>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutGCedBasicMemberAllocator::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            SplitBufferSizeLayoutGCedBasicMemberAllocator::end(v as *mut SplitBufferSizeLayoutGCedBasicMemberAllocator);
        allocator_traits::<allocator<BasicMemberGCedConstUntracedMemberTag>>::construct_move_allocator_ref(
            *VectorLayoutGCedBasicMemberAllocator::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutGCedBasicMemberAllocator::__set_sentinel(
            v as *mut SplitBufferSizeLayoutGCedBasicMemberAllocator,
            end,
        );
        VectorLayoutGCedBasicMemberAllocator::__relocate_split_buffer_ref_5(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_g_ced(
        this: *mut Self,
        __args: *mut BasicMemberGCedConstUntracedMemberTag,
    ) -> *mut BasicMemberGCedConstUntracedMemberTag {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<BasicMemberGCedConstUntracedMemberTag>>::construct_move_allocator_ref(
                *VectorLayoutGCedBasicMemberAllocator::__alloc(&raw mut (*this).__layout),
                VectorLayoutGCedBasicMemberAllocator::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutGCedBasicMemberAllocator::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_g_ced(this, __args);
        }
        VectorLayoutGCedBasicMemberAllocator::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorList {
    #[inline]
    pub unsafe fn push_back_move_tuple_list_tuple_variant_tuple_list_tuple(
        this: *mut Self,
        __x: *mut tuple_2<ListVariant, ElementOfImplCorpusType>,
    ) {
        Self::emplace_back_tuple_list_tuple_variant_tuple_list_tuple(this, __x);
    }

    #[inline]
    pub unsafe fn reserve_list(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::object!(
                v = SplitBufferList::construct(
                    __n,
                    Self::size(this),
                    *VectorLayoutList::__alloc(&raw mut (*this).__layout)
                )
            );
            VectorLayoutList::__relocate_tuple_list_tuple_variant_tuple_list_tuple(&raw mut (*this).__layout, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_tuple_list_tuple_variant_tuple_list_tuple(
        this: *mut Self,
        __args: *mut tuple_2<ListVariant, ElementOfImplCorpusType>,
    ) -> *mut tuple_2<ListVariant, ElementOfImplCorpusType> {
        rt::object!(
            v = SplitBufferList::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutList::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutList::end(v as *mut SplitBufferSizeLayoutList);
        allocator_traits::<AllocatorTuple>::construct_ref_4::<
            AllocatorTuple,
            tuple_2<ListVariant, ElementOfImplCorpusType>,
            *mut tuple_2<ListVariant, ElementOfImplCorpusType>,
            0,
            0,
        >(*VectorLayoutList::__alloc(&raw mut (*this).__layout), end, __args);
        end = end.add(1);
        SplitBufferSizeLayoutList::__set_sentinel(v as *mut SplitBufferSizeLayoutList, end);
        VectorLayoutList::__relocate_tuple_list_tuple_variant_tuple_list_tuple(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_tuple_list_tuple_variant_tuple_list_tuple(
        this: *mut Self,
        __args: *mut tuple_2<ListVariant, ElementOfImplCorpusType>,
    ) -> *mut tuple_2<ListVariant, ElementOfImplCorpusType> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<AllocatorTuple>::construct_ref_4::<
                AllocatorTuple,
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                *mut tuple_2<ListVariant, ElementOfImplCorpusType>,
                0,
                0,
            >(
                *VectorLayoutList::__alloc(&raw mut (*this).__layout),
                VectorLayoutList::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutList::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_tuple_list_tuple_variant_tuple_list_tuple(this, __args);
        }
        VectorLayoutList::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorValTypeAllocator {
    #[inline]
    pub unsafe fn insert_move_val_type(
        this: *mut Self,
        __position: __wrap_iter<*const ValType>,
        __x: *mut ValType,
    ) -> __wrap_iter<*mut ValType> {
        Self::emplace_val_type(this, __position, __x)
    }

    #[inline]
    pub unsafe fn insert_with_last_val_type(
        this: *mut Self,
        __position: __wrap_iter<*const ValType>,
        __first: __wrap_iter<*const ValType>,
        __last: __wrap_iter<*const ValType>,
    ) -> __wrap_iter<*mut ValType> {
        Self::__insert_with_size_val_type(
            this,
            __position,
            __first,
            __last,
            distance_4::<__wrap_iter<*const ValType>, *const ValType>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn emplace_val_type(
        this: *mut Self,
        __position: __wrap_iter<*const ValType>,
        __args: *mut ValType,
    ) -> __wrap_iter<*mut ValType> {
        let mut p = VectorLayoutValTypeAllocator::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<ValType>(__position, Self::begin(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = VectorLayoutValTypeAllocator::__end_ptr(&raw mut (*this).__layout);
            if p == end {
                Self::__emplace_back_assume_capacity_move_2(this, __args);
            } else {
                rt::local!(
                    tmp = __temp_value::<ValType>::construct_allocator_ref(
                        VectorLayoutValTypeAllocator::__alloc(&raw mut (*this).__layout),
                        __args
                    )
                );
                Self::__move_range_ptr_6(this, p, end, p.add(1));
                *p = *__temp_value::<ValType>::get(tmp);
            }
        } else {
            rt::object!(
                v = __split_buffer::<ValType>::construct(
                    Self::__recommend(this, Self::size(this).wrapping_add(1)),
                    rt::ptr_diff(p, VectorLayoutValTypeAllocator::__begin_ptr(&raw mut (*this).__layout)) as usize,
                    *VectorLayoutValTypeAllocator::__alloc(&raw mut (*this).__layout)
                )
            );
            __split_buffer::<ValType>::emplace_back_val_type(v, __args);
            p = VectorLayoutValTypeAllocator::__relocate_with_pivot::<__split_buffer<ValType>>(
                &raw mut (*this).__layout,
                v,
                p,
            );
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_val_type(
        this: *mut Self,
        __position: __wrap_iter<*const ValType>,
        __first: __wrap_iter<*const ValType>,
        __last: __wrap_iter<*const ValType>,
        __n: isize,
    ) -> __wrap_iter<*mut ValType> {
        let mut p = VectorLayoutValTypeAllocator::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<ValType>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= VectorLayoutValTypeAllocator::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = VectorLayoutValTypeAllocator::__end_ptr(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<__wrap_iter<*const ValType>>(__first, dx);
                    Self::__construct_at_end_first_2::<__wrap_iter<*const ValType>, *const ValType>(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__move_range_ptr_6(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_2::<__wrap_iter<*const ValType>, *const ValType>(
                            this, __first, dx, p,
                        );
                    }
                } else {
                    Self::__move_range_ptr_6(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_2::<__wrap_iter<*const ValType>, *const ValType>(
                        this, __first, __n, p,
                    );
                }
            } else {
                rt::object!(
                    v = __split_buffer::<ValType>::construct(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, VectorLayoutValTypeAllocator::__begin_ptr(&raw mut (*this).__layout)) as usize,
                        *VectorLayoutValTypeAllocator::__alloc(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<ValType>::__construct_at_end_with_size_ptr___wrap_iter_2(v, __first, __n as usize);
                p = VectorLayoutValTypeAllocator::__relocate_with_pivot::<__split_buffer<ValType>>(
                    &raw mut (*this).__layout,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl VectorCopyableAnyAllocator {
    #[inline]
    pub unsafe fn insert_with_last_copyable_any(
        this: *mut Self,
        __position: __wrap_iter<*const CopyableAny>,
        __first: __wrap_iter<*const CopyableAny>,
        __last: __wrap_iter<*const CopyableAny>,
    ) -> __wrap_iter<*mut CopyableAny> {
        Self::__insert_with_size_copyable_any(
            this,
            __position,
            __first,
            __last,
            distance_4::<__wrap_iter<*const CopyableAny>, *const CopyableAny>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __insert_with_size_copyable_any(
        this: *mut Self,
        __position: __wrap_iter<*const CopyableAny>,
        __first: __wrap_iter<*const CopyableAny>,
        __last: __wrap_iter<*const CopyableAny>,
        __n: isize,
    ) -> __wrap_iter<*mut CopyableAny> {
        let mut p = VectorLayoutCopyableAnyAllocator::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<CopyableAny>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= VectorLayoutCopyableAnyAllocator::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = VectorLayoutCopyableAnyAllocator::__end_ptr(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<__wrap_iter<*const CopyableAny>>(__first, dx);
                    Self::__construct_at_end_first_5::<__wrap_iter<*const CopyableAny>>(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__move_range_ptr_3(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_ptr___wrap_iter_2(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_ptr_3(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_ptr___wrap_iter_2(this, __first, __n, p);
                }
            } else {
                rt::object!(
                    v = __split_buffer::<CopyableAny>::construct(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, VectorLayoutCopyableAnyAllocator::__begin_ptr(&raw mut (*this).__layout))
                            as usize,
                        *VectorLayoutCopyableAnyAllocator::__alloc(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<CopyableAny>::__construct_at_end_with_size_copyable_any(v, __first, __n as usize);
                p = VectorLayoutCopyableAnyAllocator::__relocate_with_pivot_split_buffer_ref_3(
                    &raw mut (*this).__layout,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl VectorStringDictionaryEntryAllocator {
    #[inline]
    pub unsafe fn insert_with_last_string_dictionary_entry_ptr_wrap_iter(
        this: *mut Self,
        __position: WrapIterStringDictionaryEntryPtr,
        __first: WrapIterStringDictionaryEntryPtr,
        __last: WrapIterStringDictionaryEntryPtr,
    ) -> WrapIterStringDictionaryEntryPtr_2 {
        Self::__insert_with_size_string_dictionary_entry_ptr_wrap_iter(
            this,
            __position,
            __first,
            __last,
            distance_4::<WrapIterStringDictionaryEntryPtr, *const DictionaryEntry<basic_string<i8>>>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __insert_with_size_string_dictionary_entry_ptr_wrap_iter(
        this: *mut Self,
        __position: WrapIterStringDictionaryEntryPtr,
        __first: WrapIterStringDictionaryEntryPtr,
        __last: WrapIterStringDictionaryEntryPtr,
        __n: isize,
    ) -> WrapIterStringDictionaryEntryPtr_2 {
        let mut p = VectorLayoutStringDictionaryEntryAllocator::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<DictionaryEntry<basic_string<i8>>>(__position, Self::begin(this)));
        if __n > 0 {
            if __n
                <= VectorLayoutStringDictionaryEntryAllocator::__remaining_capacity(&raw const (*this).__layout)
                    as isize
            {
                let end = VectorLayoutStringDictionaryEntryAllocator::__end_ptr(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<WrapIterStringDictionaryEntryPtr>(__first, dx);
                    Self::__construct_at_end_first::<
                        WrapIterStringDictionaryEntryPtr,
                        *const DictionaryEntry<basic_string<i8>>,
                        AllocatorDestroyRangeReverseStringDictionaryEntry,
                    >(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_ptr(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_ptr___wrap_iter_2(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_ptr(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_ptr___wrap_iter_2(this, __first, __n, p);
                }
            } else {
                rt::object!(
                    v = SplitBufferStringDictionaryEntryAllocator::construct(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(
                            p,
                            VectorLayoutStringDictionaryEntryAllocator::__begin_ptr(&raw mut (*this).__layout)
                        ) as usize,
                        *VectorLayoutStringDictionaryEntryAllocator::__alloc(&raw mut (*this).__layout)
                    )
                );
                SplitBufferStringDictionaryEntryAllocator::__construct_at_end_with_size_dictionary_entry_ptr_wrap_iter(
                    v,
                    __first,
                    __n as usize,
                );
                p = VectorLayoutStringDictionaryEntryAllocator::__relocate_with_pivot_split_buffer_ref(
                    &raw mut (*this).__layout,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl VectorStringViewAllocator {
    #[inline]
    pub unsafe fn insert_with_last_raw_view(
        this: *mut Self,
        __position: WrapIterStringView,
        __first: __wrap_iter<*mut raw_view>,
        __last: __wrap_iter<*mut raw_view>,
    ) -> WrapIterStringView_2 {
        Self::__insert_with_size_raw_view(
            this,
            __position,
            __first,
            __last,
            distance_4::<__wrap_iter<*mut raw_view>, *mut raw_view>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_raw_view(
        this: *mut Self,
        mut __first: __wrap_iter<*mut raw_view>,
        __n: isize,
        mut __position: *mut basic_string_view<i8, CharTraitsI8>,
    ) {
        let end_position = __position.offset(__n);
        while __position != end_position {
            {
                rt::local!(
                    tmp = TempValueStringView::construct_string_view(
                        VectorLayoutStringViewAllocator::__alloc(&raw mut (*this).__layout),
                        *__first.deref()
                    )
                );
                *__position = *TempValueStringView::get(tmp);
            }
            __position = __position.add(1);
            __wrap_iter::<*mut raw_view>::inc_2(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_string_view(
        this: *mut Self,
        __first: __wrap_iter<*mut raw_view>,
        __last: __wrap_iter<*mut raw_view>,
        __n: usize,
    ) {
        rt::scoped!(
            VectorConstructTransactionStringViewAllocator,
            tx = VectorConstructTransactionStringViewAllocator::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy_string_view(
            VectorLayoutStringViewAllocator::__alloc(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline]
    pub unsafe fn __insert_with_size_raw_view(
        this: *mut Self,
        __position: WrapIterStringView,
        __first: __wrap_iter<*mut raw_view>,
        __last: __wrap_iter<*mut raw_view>,
        __n: isize,
    ) -> WrapIterStringView_2 {
        let mut p = VectorLayoutStringViewAllocator::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<basic_string_view<i8, CharTraitsI8>>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= VectorLayoutStringViewAllocator::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = VectorLayoutStringViewAllocator::__end_ptr(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<__wrap_iter<*mut raw_view>>(__first, dx);
                    Self::__construct_at_end_first_string_view(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_ptr_2(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_raw_view(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_ptr_2(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_raw_view(this, __first, __n, p);
                }
            } else {
                rt::object!(
                    v = SplitBufferStringView::construct(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, VectorLayoutStringViewAllocator::__begin_ptr(&raw mut (*this).__layout))
                            as usize,
                        *VectorLayoutStringViewAllocator::__alloc(&raw mut (*this).__layout)
                    )
                );
                SplitBufferStringView::__construct_at_end_with_size_raw_view(v, __first, __n as usize);
                p = VectorLayoutStringViewAllocator::__relocate_with_pivot::<SplitBufferStringView>(
                    &raw mut (*this).__layout,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl VectorFieldTypeAllocator {
    #[inline]
    pub unsafe fn insert_with_last_field_type(
        this: *mut Self,
        __position: __wrap_iter<*const FieldType>,
        __first: __wrap_iter<*const FieldType>,
        __last: __wrap_iter<*const FieldType>,
    ) -> __wrap_iter<*mut FieldType> {
        Self::__insert_with_size_field_type(
            this,
            __position,
            __first,
            __last,
            distance_4::<__wrap_iter<*const FieldType>, *const FieldType>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_field_type(
        this: *mut Self,
        __first: __wrap_iter<*const FieldType>,
        __n: isize,
        __position: *mut FieldType,
    ) {
        __copy_n(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __insert_with_size_field_type(
        this: *mut Self,
        __position: __wrap_iter<*const FieldType>,
        __first: __wrap_iter<*const FieldType>,
        __last: __wrap_iter<*const FieldType>,
        __n: isize,
    ) -> __wrap_iter<*mut FieldType> {
        let mut p = VectorLayoutFieldTypeAllocator::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<FieldType>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= VectorLayoutFieldTypeAllocator::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = VectorLayoutFieldTypeAllocator::__end_ptr(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<__wrap_iter<*const FieldType>>(__first, dx);
                    Self::__construct_at_end_first_6::<__wrap_iter<*const FieldType>, 29>(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__move_range_ptr_4::<29>(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_field_type(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_ptr_4::<29>(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_field_type(this, __first, __n, p);
                }
            } else {
                rt::object!(
                    v = __split_buffer::<FieldType>::construct(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, VectorLayoutFieldTypeAllocator::__begin_ptr(&raw mut (*this).__layout))
                            as usize,
                        *VectorLayoutFieldTypeAllocator::__alloc(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<FieldType>::__construct_at_end_with_size_ptr___wrap_iter_2(v, __first, __n as usize);
                p = VectorLayoutFieldTypeAllocator::__relocate_with_pivot::<__split_buffer<FieldType>>(
                    &raw mut (*this).__layout,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl VectorTestBodyWrapped {
    #[inline]
    pub unsafe fn __vallocate_test_body_wrapped(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least(VectorLayoutTestBodyWrapped::__alloc(&raw mut (*this).__layout), __n);
        VectorLayoutTestBodyWrapped::__set_layout(&raw mut (*this).__layout, allocation.ptr, 0, allocation.count);
    }
}

impl rt::Destroy for VectorGenerationLimit {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGenerationLimit) { VectorGenerationLimit::destroy(this) }
}

impl rt::Destroy for VectorValueAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorValueAllocator) { VectorValueAllocator::destroy_value(this) }
}

impl rt::Destroy for VectorLastEdgeAndCounterAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorLastEdgeAndCounterAllocator) { VectorLastEdgeAndCounterAllocator::destroy(this) }
}

impl rt::Destroy for VectorOldLimit {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorOldLimit) { VectorOldLimit::destroy(this) }
}

impl rt::Destroy for VectorTestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTestCase) { VectorTestCase::destroy_2(this) }
}

impl rt::Destroy for VectorTestCase_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTestCase_2) { VectorTestCase_2::destroy_2(this) }
}

impl rt::Destroy for VectorTestCase_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTestCase_3) { VectorTestCase_3::destroy_2(this) }
}

impl rt::Destroy for VectorTestCase_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTestCase_4) { VectorTestCase_4::destroy_2(this) }
}

impl rt::Destroy for VectorTestBodyWrapped {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTestBodyWrapped) { VectorTestBodyWrapped::destroy(this) }
}

impl rt::Destroy for VectorYoungLimit {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorYoungLimit) { VectorYoungLimit::destroy(this) }
}

impl rt::Destroy for VectorUnrecognizedFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUnrecognizedFlag) { VectorUnrecognizedFlag::destroy_2(this) }
}

impl rt::Destroy for VectorStringPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringPtrAllocator) { VectorStringPtrAllocator::destroy(this) }
}

impl rt::Destroy for VectorTestInfoPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTestInfoPtrAllocator) { VectorTestInfoPtrAllocator::destroy(this) }
}

impl rt::Destroy for VectorHeapGraphEdge {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorHeapGraphEdge) { VectorHeapGraphEdge::destroy(this) }
}

impl rt::Destroy for VectorOperator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorOperator) { VectorOperator::destroy(this) }
}

impl rt::Destroy for VectorSubTypePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSubTypePtrAllocator) { VectorSubTypePtrAllocator::destroy(this) }
}

impl rt::Destroy for VectorVoidPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorVoidPtrAllocator) { VectorVoidPtrAllocator::destroy(this) }
}

impl rt::Destroy for VectorBlockAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBlockAllocator) { VectorBlockAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorGCedBasicCrossThreadPersistentAllocatorStrongCrossThreadPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGCedBasicCrossThreadPersistentAllocatorStrongCrossThreadPersistentPolicy) {
        VectorGCedBasicCrossThreadPersistentAllocatorStrongCrossThreadPersistentPolicy::destroy_2(this)
    }
}

impl rt::Destroy for VectorGCedBasicCrossThreadPersistentAllocatorWeakCrossThreadPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGCedBasicCrossThreadPersistentAllocatorWeakCrossThreadPersistentPolicy) {
        VectorGCedBasicCrossThreadPersistentAllocatorWeakCrossThreadPersistentPolicy::destroy_2(this)
    }
}

impl rt::Destroy for VectorGCedBasicMemberAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGCedBasicMemberAllocator) { VectorGCedBasicMemberAllocator::destroy(this) }
}

impl rt::Destroy for VectorGCedBasicPersistentAllocatorGCedStrongPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGCedBasicPersistentAllocatorGCedStrongPersistentPolicy) {
        VectorGCedBasicPersistentAllocatorGCedStrongPersistentPolicy::destroy_2(this)
    }
}

impl rt::Destroy for VectorGCedBasicPersistentAllocatorGCedWeakPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGCedBasicPersistentAllocatorGCedWeakPersistentPolicy) {
        VectorGCedBasicPersistentAllocatorGCedWeakPersistentPolicy::destroy_2(this)
    }
}

impl rt::Destroy for VectorGCedBasicPersistentAllocator131072 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGCedBasicPersistentAllocator131072) {
        VectorGCedBasicPersistentAllocator131072::destroy_2(this)
    }
}

impl rt::Destroy for VectorGCedBasicPersistentAllocator240 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGCedBasicPersistentAllocator240) {
        VectorGCedBasicPersistentAllocator240::destroy_2(this)
    }
}

impl rt::Destroy for VectorGCedBasicPersistentAllocator8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGCedBasicPersistentAllocator8) {
        VectorGCedBasicPersistentAllocator8::destroy_2(this)
    }
}

impl rt::Destroy for VectorEphemeronKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorEphemeronKey) { VectorEphemeronKey::destroy_2(this) }
}

impl rt::Destroy for VectorCopyableAnyAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorCopyableAnyAllocator) { VectorCopyableAnyAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorStringDictionaryEntryAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringDictionaryEntryAllocator) {
        VectorStringDictionaryEntryAllocator::destroy_2(this)
    }
}

impl rt::Destroy for VectorI32VectorDictionaryEntryAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32VectorDictionaryEntryAllocator) {
        VectorI32VectorDictionaryEntryAllocator::destroy_2(this)
    }
}

impl rt::Destroy for VectorU8VectorDictionaryEntryAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU8VectorDictionaryEntryAllocator) {
        VectorU8VectorDictionaryEntryAllocator::destroy_2(this)
    }
}

impl rt::Destroy for VectorU16VectorDictionaryEntryAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU16VectorDictionaryEntryAllocator) {
        VectorU16VectorDictionaryEntryAllocator::destroy_2(this)
    }
}

impl rt::Destroy for VectorFilePathAndData {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFilePathAndData) { VectorFilePathAndData::destroy_2(this) }
}

impl rt::Destroy for VectorFuzzTestFuzzerImplInput {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFuzzTestFuzzerImplInput) { VectorFuzzTestFuzzerImplInput::destroy_2(this) }
}

impl rt::Destroy for VectorRegexpDFAEdgeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorRegexpDFAEdgeAllocator) { VectorRegexpDFAEdgeAllocator::destroy(this) }
}

impl rt::Destroy for VectorASTNodeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorASTNodeAllocator) { VectorASTNodeAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorI32RecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32RecyclingZoneAllocator) { VectorI32RecyclingZoneAllocator::destroy(this) }
}

impl rt::Destroy for VectorZoneIntAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorZoneIntAllocator) { VectorZoneIntAllocator::destroy_i32(this) }
}

impl rt::Destroy for VectorFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFrame) { VectorFrame::destroy_2(this) }
}

impl rt::Destroy for VectorPrefilter {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPrefilter) { VectorPrefilter::destroy(this) }
}

impl rt::Destroy for VectorProgInst {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorProgInst) { VectorProgInst::destroy(this) }
}

impl rt::Destroy for VectorRegexp {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorRegexp) { VectorRegexp::destroy(this) }
}

impl rt::Destroy for VectorRuneRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorRuneRange) { VectorRuneRange::destroy(this) }
}

impl rt::Destroy for VectorF64ArrayAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorF64ArrayAllocator) { VectorF64ArrayAllocator::destroy(this) }
}

impl rt::Destroy for VectorF32ArrayAllocator16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorF32ArrayAllocator16) { VectorF32ArrayAllocator16::destroy(this) }
}

impl rt::Destroy for VectorF32ArrayAllocator8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorF32ArrayAllocator8) { VectorF32ArrayAllocator8::destroy(this) }
}

impl rt::Destroy for VectorI32ArrayAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32ArrayAllocator) { VectorI32ArrayAllocator::destroy(this) }
}

impl rt::Destroy for VectorI16ArrayAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI16ArrayAllocator) { VectorI16ArrayAllocator::destroy(this) }
}

impl rt::Destroy for VectorI8ArrayAllocator32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI8ArrayAllocator32) { VectorI8ArrayAllocator32::destroy(this) }
}

impl rt::Destroy for VectorU8ArrayAllocator16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU8ArrayAllocator16) { VectorU8ArrayAllocator16::destroy(this) }
}

impl rt::Destroy for VectorU8ArrayAllocator32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU8ArrayAllocator32) { VectorU8ArrayAllocator32::destroy(this) }
}

impl rt::Destroy for VectorUsizeArrayAllocator12 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUsizeArrayAllocator12) { VectorUsizeArrayAllocator12::destroy(this) }
}

impl rt::Destroy for VectorUsizeArrayAllocator4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUsizeArrayAllocator4) { VectorUsizeArrayAllocator4::destroy(this) }
}

impl rt::Destroy for VectorUsizeArrayAllocator8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUsizeArrayAllocator8) { VectorUsizeArrayAllocator8::destroy(this) }
}

impl rt::Destroy for VectorU16ArrayAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU16ArrayAllocator) { VectorU16ArrayAllocator::destroy(this) }
}

impl rt::Destroy for VectorSimd128ArrayAllocator2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSimd128ArrayAllocator2) { VectorSimd128ArrayAllocator2::destroy(this) }
}

impl rt::Destroy for VectorSimd128ArrayAllocator3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSimd128ArrayAllocator3) { VectorSimd128ArrayAllocator3::destroy(this) }
}

impl rt::Destroy for VectorSimd128ArrayAllocator4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSimd128ArrayAllocator4) { VectorSimd128ArrayAllocator4::destroy(this) }
}

impl rt::Destroy for VectorI32MapAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32MapAllocator) { VectorI32MapAllocator::destroy_i32_map(this) }
}

impl rt::Destroy for VectorStringMapAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringMapAllocator) { VectorStringMapAllocator::destroy_string_map(this) }
}

impl rt::Destroy for VectorASTNodeOptionalAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorASTNodeOptionalAllocator) { VectorASTNodeOptionalAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorI32OptionalAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32OptionalAllocator) { VectorI32OptionalAllocator::destroy(this) }
}

impl rt::Destroy for VectorF64PairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorF64PairAllocator) { VectorF64PairAllocator::destroy(this) }
}

impl rt::Destroy for VectorU8SpanPairAllocatorU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU8SpanPairAllocatorU8) { VectorU8SpanPairAllocatorU8::destroy(this) }
}

impl rt::Destroy for VectorU8SpanPairAllocatorTestObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU8SpanPairAllocatorTestObject) {
        VectorU8SpanPairAllocatorTestObject::destroy_u8_span_pair(this)
    }
}

impl rt::Destroy for VectorStringPairAllocatorValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringPairAllocatorValue) {
        VectorStringPairAllocatorValue::destroy_string_pair(this)
    }
}

impl rt::Destroy for VectorStringPairAllocatorUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringPairAllocatorUsize) { VectorStringPairAllocatorUsize::destroy_6(this) }
}

impl rt::Destroy for VectorStringPairAllocatorByteSize {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringPairAllocatorByteSize) {
        VectorStringPairAllocatorByteSize::destroy_6(this)
    }
}

impl rt::Destroy for VectorI32VectorPairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32VectorPairAllocator) { VectorI32VectorPairAllocator::destroy_5(this) }
}

impl rt::Destroy for VectorStringHasSubstrMatcherPolymorphicMatcherPairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringHasSubstrMatcherPolymorphicMatcherPairAllocator) {
        VectorStringHasSubstrMatcherPolymorphicMatcherPairAllocator::destroy_6(this)
    }
}

impl rt::Destroy for VectorUsizePairAllocatorI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUsizePairAllocatorI32) { VectorUsizePairAllocatorI32::destroy(this) }
}

impl rt::Destroy for VectorI32SetAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32SetAllocator) { VectorI32SetAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorStrTupleAllocatorI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStrTupleAllocatorI32) { VectorStrTupleAllocatorI32::destroy(this) }
}

impl rt::Destroy for VectorI32TupleAllocatorI32Tuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32TupleAllocatorI32Tuple) {
        VectorI32TupleAllocatorI32Tuple::destroy_i32_tuple(this)
    }
}

impl rt::Destroy for VectorI32TupleAllocatorU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32TupleAllocatorU8) { VectorI32TupleAllocatorU8::destroy_i32_tuple(this) }
}

impl rt::Destroy for VectorI32TupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32TupleAllocator) { VectorI32TupleAllocator::destroy(this) }
}

impl rt::Destroy for VectorSimd128ArrayTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSimd128ArrayTupleAllocator) { VectorSimd128ArrayTupleAllocator::destroy(this) }
}

impl rt::Destroy for VectorI32SetTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32SetTupleAllocator) { VectorI32SetTupleAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorStringTupleAllocatorString {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringTupleAllocatorString) { VectorStringTupleAllocatorString::destroy_2(this) }
}

impl rt::Destroy for VectorStringTupleAllocatorU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringTupleAllocatorU8) { VectorStringTupleAllocatorU8::destroy_11(this) }
}

impl rt::Destroy for VectorStringTupleAllocatorU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringTupleAllocatorU16) { VectorStringTupleAllocatorU16::destroy_11(this) }
}

impl rt::Destroy for VectorStringTupleAllocatorI8Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringTupleAllocatorI8Allocator) {
        VectorStringTupleAllocatorI8Allocator::destroy_2(this)
    }
}

impl rt::Destroy for VectorI32VectorTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32VectorTupleAllocator) { VectorI32VectorTupleAllocator::destroy_10(this) }
}

impl rt::Destroy for VectorModuleVectorTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorModuleVectorTupleAllocator) {
        VectorModuleVectorTupleAllocator::destroy_module(this)
    }
}

impl rt::Destroy for VectorModuleGraphSpecTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorModuleGraphSpecTupleAllocator) {
        VectorModuleGraphSpecTupleAllocator::destroy_2(this)
    }
}

impl rt::Destroy for VectorWasmOpcodeSimd128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmOpcodeSimd128) { VectorWasmOpcodeSimd128::destroy(this) }
}

impl rt::Destroy for VectorWasmOpcodeFloat32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmOpcodeFloat32) { VectorWasmOpcodeFloat32::destroy(this) }
}

impl rt::Destroy for VectorWasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmOpcode) { VectorWasmOpcode::destroy(this) }
}

impl rt::Destroy for VectorWasmOpcodeFuzzBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmOpcodeFuzzBinopOp) { VectorWasmOpcodeFuzzBinopOp::destroy_wasm_opcode(this) }
}

impl rt::Destroy for VectorWasmOpcodeU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmOpcodeU8) { VectorWasmOpcodeU8::destroy(this) }
}

impl rt::Destroy for VectorWasmOpcodeI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmOpcodeI32) { VectorWasmOpcodeI32::destroy(this) }
}

impl rt::Destroy for VectorMutexTestThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorMutexTestThread) { VectorMutexTestThread::destroy_2(this) }
}

impl rt::Destroy for VectorU8ArrayUniquePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU8ArrayUniquePtrAllocator) { VectorU8ArrayUniquePtrAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorU32UniquePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU32UniquePtrAllocator) { VectorU32UniquePtrAllocator::destroy_13(this) }
}

impl rt::Destroy for VectorDeserializeThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDeserializeThread) { VectorDeserializeThread::destroy_2(this) }
}

impl rt::Destroy for VectorMergeThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorMergeThread) { VectorMergeThread::destroy_2(this) }
}

impl rt::Destroy for VectorCachedData {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorCachedData) { VectorCachedData::destroy_12(this) }
}

impl rt::Destroy for VectorConsumeCodeCacheTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConsumeCodeCacheTask) { VectorConsumeCodeCacheTask::destroy_12(this) }
}

impl rt::Destroy for VectorConcurrentAllocationThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConcurrentAllocationThread) { VectorConcurrentAllocationThread::destroy_2(this) }
}

impl rt::Destroy for VectorIdentityMapOnClientThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorIdentityMapOnClientThread) { VectorIdentityMapOnClientThread::destroy_2(this) }
}

impl rt::Destroy for VectorInfiniteLooperThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorInfiniteLooperThread) { VectorInfiniteLooperThread::destroy_2(this) }
}

impl rt::Destroy for VectorLargeObjectConcurrentAllocationThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorLargeObjectConcurrentAllocationThread) {
        VectorLargeObjectConcurrentAllocationThread::destroy_2(this)
    }
}

impl rt::Destroy for VectorSharedFixedArrayAllocationThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSharedFixedArrayAllocationThread) {
        VectorSharedFixedArrayAllocationThread::destroy_2(this)
    }
}

impl rt::Destroy for VectorSharedLargeOldSpaceAllocationThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSharedLargeOldSpaceAllocationThread) {
        VectorSharedLargeOldSpaceAllocationThread::destroy_2(this)
    }
}

impl rt::Destroy for VectorSharedMapSpaceAllocationThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSharedMapSpaceAllocationThread) {
        VectorSharedMapSpaceAllocationThread::destroy_2(this)
    }
}

impl rt::Destroy for VectorSharedOldSpaceAllocationThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSharedOldSpaceAllocationThread) {
        VectorSharedOldSpaceAllocationThread::destroy_2(this)
    }
}

impl rt::Destroy for VectorSharedTrustedLargeObjectSpaceAllocationThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSharedTrustedLargeObjectSpaceAllocationThread) {
        VectorSharedTrustedLargeObjectSpaceAllocationThread::destroy_2(this)
    }
}

impl rt::Destroy for VectorSharedTrustedSpaceAllocationThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSharedTrustedSpaceAllocationThread) {
        VectorSharedTrustedSpaceAllocationThread::destroy_2(this)
    }
}

impl rt::Destroy for VectorTrustedToSharedTrustedPointerOnClient {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTrustedToSharedTrustedPointerOnClient) {
        VectorTrustedToSharedTrustedPointerOnClient::destroy_2(this)
    }
}

impl rt::Destroy for VectorTestingAssemblerBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTestingAssemblerBuffer) { VectorTestingAssemblerBuffer::destroy_2(this) }
}

impl rt::Destroy for VectorIsolateAllocatingThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorIsolateAllocatingThread) { VectorIsolateAllocatingThread::destroy_2(this) }
}

impl rt::Destroy for VectorGenericKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGenericKind) { VectorGenericKind::destroy(this) }
}

impl rt::Destroy for VectorFunctionTypeVariantAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFunctionTypeVariantAllocator) {
        VectorFunctionTypeVariantAllocator::destroy_2(this)
    }
}

impl rt::Destroy for VectorNumTypeVariantAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNumTypeVariantAllocator) { VectorNumTypeVariantAllocator::destroy(this) }
}

impl rt::Destroy for VectorValueVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorValueVectorAllocator) { VectorValueVectorAllocator::destroy_value_vector(this) }
}

impl rt::Destroy for VectorLastEdgeAndCounterVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorLastEdgeAndCounterVectorAllocator) {
        VectorLastEdgeAndCounterVectorAllocator::destroy_2(this)
    }
}

impl rt::Destroy for VectorBoolVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBoolVectorAllocator) { VectorBoolVectorAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorU8VectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU8VectorAllocator) { VectorU8VectorAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorDriverActionSpecVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDriverActionSpecVectorAllocator) {
        VectorDriverActionSpecVectorAllocator::destroy_2(this)
    }
}

impl rt::Destroy for VectorEdgeSpecVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorEdgeSpecVectorAllocator) { VectorEdgeSpecVectorAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorSourceModuleSpecVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSourceModuleSpecVectorAllocator) {
        VectorSourceModuleSpecVectorAllocator::destroy_16(this)
    }
}

impl rt::Destroy for VectorStmtSpecVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStmtSpecVectorAllocator) { VectorStmtSpecVectorAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorSyntheticModuleKindVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSyntheticModuleKindVectorAllocator) {
        VectorSyntheticModuleKindVectorAllocator::destroy_2(this)
    }
}

impl rt::Destroy for VectorFuzzBinopOpVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFuzzBinopOpVectorAllocator) { VectorFuzzBinopOpVectorAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorFieldTypeVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFieldTypeVectorAllocator) { VectorFieldTypeVectorAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorModuleVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorModuleVectorAllocator) { VectorModuleVectorAllocator::destroy_16(this) }
}

impl rt::Destroy for VectorRecursionGroupVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorRecursionGroupVectorAllocator) {
        VectorRecursionGroupVectorAllocator::destroy_16(this)
    }
}

impl rt::Destroy for VectorSubTypeVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSubTypeVectorAllocator) { VectorSubTypeVectorAllocator::destroy_16(this) }
}

impl rt::Destroy for VectorValTypeVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorValTypeVectorAllocator) { VectorValTypeVectorAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorI32MatcherAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32MatcherAllocator) { VectorI32MatcherAllocator::destroy_17(this) }
}

impl rt::Destroy for VectorStringMatcherAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringMatcherAllocator) {
        VectorStringMatcherAllocator::destroy_string_matcher(this)
    }
}

impl rt::Destroy for VectorU8MatcherAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU8MatcherAllocator) { VectorU8MatcherAllocator::destroy_17(this) }
}

impl rt::Destroy for VectorU32MatcherAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU32MatcherAllocator) { VectorU32MatcherAllocator::destroy_17(this) }
}

impl rt::Destroy for VectorTryAbortResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTryAbortResult) { VectorTryAbortResult::destroy_17(this) }
}

impl rt::Destroy for VectorBasicBlockPtrMatcherAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBasicBlockPtrMatcherAllocator) {
        VectorBasicBlockPtrMatcherAllocator::destroy_17(this)
    }
}

impl rt::Destroy for VectorNodePtrMatcherAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNodePtrMatcherAllocator) { VectorNodePtrMatcherAllocator::destroy_17(this) }
}

impl rt::Destroy for VectorNodePtrMatcherAllocator_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNodePtrMatcherAllocator_2) { VectorNodePtrMatcherAllocator_2::destroy_17(this) }
}

impl rt::Destroy for vector_2<usize, StrongRootAllocatorUsize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_2<usize, StrongRootAllocatorUsize>) {
        vector_2::<usize, StrongRootAllocatorUsize>::destroy(this)
    }
}

impl rt::Destroy for VectorDefaultExportKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDefaultExportKind) { VectorDefaultExportKind::destroy(this) }
}

impl rt::Destroy for VectorDriverActionKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDriverActionKind) { VectorDriverActionKind::destroy(this) }
}

impl rt::Destroy for VectorDriverActionSpecAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDriverActionSpecAllocator) { VectorDriverActionSpecAllocator::destroy(this) }
}

impl rt::Destroy for VectorEdgeKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorEdgeKind) { VectorEdgeKind::destroy(this) }
}

impl rt::Destroy for VectorEdgeSpecAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorEdgeSpecAllocator) { VectorEdgeSpecAllocator::destroy(this) }
}

impl rt::Destroy for VectorModuleGraphSpecAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorModuleGraphSpecAllocator) { VectorModuleGraphSpecAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorOpKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorOpKind) { VectorOpKind::destroy(this) }
}

impl rt::Destroy for VectorSourceModuleSpecAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSourceModuleSpecAllocator) { VectorSourceModuleSpecAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorStmtSpecAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStmtSpecAllocator) { VectorStmtSpecAllocator::destroy(this) }
}

impl rt::Destroy for VectorSyntheticModuleKindAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSyntheticModuleKindAllocator) {
        VectorSyntheticModuleKindAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorThenExportSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorThenExportSpec) { VectorThenExportSpec::destroy(this) }
}

impl rt::Destroy for VectorThenSettleKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorThenSettleKind) { VectorThenSettleKind::destroy(this) }
}

impl rt::Destroy for VectorWrapperKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWrapperKind) { VectorWrapperKind::destroy(this) }
}

impl rt::Destroy for VectorCompiledWasmModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorCompiledWasmModule) { VectorCompiledWasmModule::destroy_2(this) }
}

impl rt::Destroy for VectorFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFunction) { VectorFunction::destroy_2(this) }
}

impl rt::Destroy for VectorModuleGlobalAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorModuleGlobalAllocator) { VectorModuleGlobalAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorIsolate {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorIsolate) { VectorIsolate::destroy(this) }
}

impl rt::Destroy for VectorStringLocalAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringLocalAllocator) { VectorStringLocalAllocator::destroy(this) }
}

impl rt::Destroy for VectorMemoryRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorMemoryRange) { VectorMemoryRange::destroy(this) }
}

impl rt::Destroy for VectorFlexibleExternalSourceStreamChunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFlexibleExternalSourceStreamChunk) {
        VectorFlexibleExternalSourceStreamChunk::destroy(this)
    }
}

impl rt::Destroy for VectorObjectTracedReferenceAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorObjectTracedReferenceAllocator) {
        VectorObjectTracedReferenceAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorFlags {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFlags) { VectorFlags::destroy(this) }
}

impl rt::Destroy for VectorSharedFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSharedFlag) { VectorSharedFlag::destroy(this) }
}

impl rt::Destroy for VectorThreadId {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorThreadId) { VectorThreadId::destroy(this) }
}

impl rt::Destroy for VectorTestClass1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTestClass1) { VectorTestClass1::destroy(this) }
}

impl rt::Destroy for VectorLocationAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorLocationAllocator) { VectorLocationAllocator::destroy(this) }
}

impl rt::Destroy for VectorScopeType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorScopeType) { VectorScopeType::destroy(this) }
}

impl rt::Destroy for VectorObjectRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorObjectRequest) { VectorObjectRequest::destroy(this) }
}

impl rt::Destroy for VectorSnapshotScopeId {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSnapshotScopeId) { VectorSnapshotScopeId::destroy(this) }
}

impl rt::Destroy for VectorSnapshotSourceScopeDataPtrAllocator_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSnapshotSourceScopeDataPtrAllocator_2) {
        VectorSnapshotSourceScopeDataPtrAllocator_2::destroy(this)
    }
}

impl rt::Destroy for VectorSnapshotSourceScopeDataAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSnapshotSourceScopeDataAllocator) {
        VectorSnapshotSourceScopeDataAllocator::destroy_2(this)
    }
}

impl rt::Destroy for VectorFlagAndName {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFlagAndName) { VectorFlagAndName::destroy(this) }
}

impl rt::Destroy for VectorFloat32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFloat32) { VectorFloat32::destroy(this) }
}

impl rt::Destroy for VectorFixedArrayHandleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFixedArrayHandleAllocator) { VectorFixedArrayHandleAllocator::destroy(this) }
}

impl rt::Destroy for VectorHeapNumberHandleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorHeapNumberHandleAllocator) { VectorHeapNumberHandleAllocator::destroy(this) }
}

impl rt::Destroy for VectorJSArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorJSArray) { VectorJSArray::destroy(this) }
}

impl rt::Destroy for VectorMapHandleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorMapHandleAllocator) { VectorMapHandleAllocator::destroy(this) }
}

impl rt::Destroy for VectorStringHandleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringHandleAllocator) { VectorStringHandleAllocator::destroy(this) }
}

impl rt::Destroy for VectorWasmExportedFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmExportedFunction) { VectorWasmExportedFunction::destroy(this) }
}

impl rt::Destroy for VectorMicrotaskQueueTestConfig {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorMicrotaskQueueTestConfig) { VectorMicrotaskQueueTestConfig::destroy(this) }
}

impl rt::Destroy for VectorParkedThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorParkedThread) { VectorParkedThread::destroy(this) }
}

impl rt::Destroy for VectorPositionTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPositionTableEntry) { VectorPositionTableEntry::destroy(this) }
}

impl rt::Destroy for VectorPropertyDetails {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPropertyDetails) { VectorPropertyDetails::destroy(this) }
}

impl rt::Destroy for VectorRunningThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorRunningThread) { VectorRunningThread::destroy(this) }
}

impl rt::Destroy for VectorFunctionId {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFunctionId) { VectorFunctionId::destroy(this) }
}

impl rt::Destroy for VectorSegment {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSegment) { VectorSegment::destroy(this) }
}

impl rt::Destroy for VectorSegmentBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSegmentBase) { VectorSegmentBase::destroy(this) }
}

impl rt::Destroy for VectorSimd128Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSimd128Allocator) { VectorSimd128Allocator::destroy(this) }
}

impl rt::Destroy for VectorFixedArrayTaggedAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFixedArrayTaggedAllocator) { VectorFixedArrayTaggedAllocator::destroy(this) }
}

impl rt::Destroy for VectorObjectTaggedAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorObjectTaggedAllocator) { VectorObjectTaggedAllocator::destroy(this) }
}

impl rt::Destroy for VectorTokenValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTokenValue) { VectorTokenValue::destroy(this) }
}

impl rt::Destroy for VectorWasmCodePointer {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmCodePointer) { VectorWasmCodePointer::destroy(this) }
}

impl rt::Destroy for VectorAllocatedOperand {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorAllocatedOperand) { VectorAllocatedOperand::destroy(this) }
}

impl rt::Destroy for VectorConstantOperand {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstantOperand) { VectorConstantOperand::destroy(this) }
}

impl rt::Destroy for VectorInstructionOperand {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorInstructionOperand) { VectorInstructionOperand::destroy(this) }
}

impl rt::Destroy for VectorI32PersistentMapAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32PersistentMapAllocator) { VectorI32PersistentMapAllocator::destroy(this) }
}

impl rt::Destroy for VectorWriteBarrierKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWriteBarrierKind) { VectorWriteBarrierKind::destroy(this) }
}

impl rt::Destroy for VectorBlockPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBlockPtrAllocator) { VectorBlockPtrAllocator::destroy(this) }
}

impl rt::Destroy for VectorNodePtrAllocator_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNodePtrAllocator_4) { VectorNodePtrAllocator_4::destroy(this) }
}

impl rt::Destroy for VectorInternalFieldData {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorInternalFieldData) { VectorInternalFieldData::destroy(this) }
}

impl rt::Destroy for VectorDebugSideTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDebugSideTableEntry) { VectorDebugSideTableEntry::destroy_2(this) }
}

impl rt::Destroy for VectorAddressType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorAddressType) { VectorAddressType::destroy(this) }
}

impl rt::Destroy for VectorCompileType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorCompileType) { VectorCompileType::destroy(this) }
}

impl rt::Destroy for VectorFuzzBinopOpAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFuzzBinopOpAllocator) { VectorFuzzBinopOpAllocator::destroy(this) }
}

impl rt::Destroy for VectorFuzzExtMulPairwiseTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFuzzExtMulPairwiseTree) { VectorFuzzExtMulPairwiseTree::destroy(this) }
}

impl rt::Destroy for VectorNullability {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNullability) { VectorNullability::destroy(this) }
}

impl rt::Destroy for VectorRefTypeKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorRefTypeKind) { VectorRefTypeKind::destroy(this) }
}

impl rt::Destroy for VectorTrapHandlerStyle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTrapHandlerStyle) { VectorTrapHandlerStyle::destroy(this) }
}

impl rt::Destroy for VectorWasmCodeRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmCodeRange) { VectorWasmCodeRange::destroy(this) }
}

impl rt::Destroy for VectorArrayType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorArrayType) { VectorArrayType::destroy(this) }
}

impl rt::Destroy for VectorFieldTypeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFieldTypeAllocator) { VectorFieldTypeAllocator::destroy(this) }
}

impl rt::Destroy for VectorFunctionTypeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFunctionTypeAllocator) { VectorFunctionTypeAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorModuleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorModuleAllocator) { VectorModuleAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorNumTypeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNumTypeAllocator) { VectorNumTypeAllocator::destroy(this) }
}

impl rt::Destroy for VectorRecursionGroupAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorRecursionGroupAllocator) { VectorRecursionGroupAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorRefType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorRefType) { VectorRefType::destroy(this) }
}

impl rt::Destroy for VectorStructType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStructType) { VectorStructType::destroy_2(this) }
}

impl rt::Destroy for VectorSubTypeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSubTypeAllocator) { VectorSubTypeAllocator::destroy_2(this) }
}

impl rt::Destroy for VectorValTypeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorValTypeAllocator) { VectorValTypeAllocator::destroy(this) }
}

impl rt::Destroy for VectorEnvelopeEncoder {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorEnvelopeEncoder) { VectorEnvelopeEncoder::destroy(this) }
}

impl rt::Destroy for VectorVoidPtrAllocator_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorVoidPtrAllocator_2) { VectorVoidPtrAllocator_2::destroy(this) }
}

impl VectorObjectTracedReferenceAllocator {
    #[inline]
    pub unsafe fn reserve_object(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::object!(
                v = __split_buffer::<TracedReference<Object>>::construct(
                    __n,
                    Self::size(this),
                    *VectorLayoutObjectTracedReferenceAllocator::__alloc(&raw mut (*this).__layout)
                )
            );
            VectorLayoutObjectTracedReferenceAllocator::__relocate_split_buffer_ref_5(&raw mut (*this).__layout, v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_isolate_ptr(
        this: *mut Self,
        __args: *mut Isolate,
        __args_2: Local<Object>,
    ) -> *mut TracedReference<Object> {
        rt::object!(
            v = __split_buffer::<TracedReference<Object>>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutObjectTracedReferenceAllocator::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutObjectTracedReferenceAllocator::end(
            v as *mut SplitBufferSizeLayoutObjectTracedReferenceAllocator,
        );
        AllocatorTraitsObjectTracedReference::construct_object(
            *VectorLayoutObjectTracedReferenceAllocator::__alloc(&raw mut (*this).__layout),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        SplitBufferSizeLayoutObjectTracedReferenceAllocator::__set_sentinel(
            v as *mut SplitBufferSizeLayoutObjectTracedReferenceAllocator,
            end,
        );
        VectorLayoutObjectTracedReferenceAllocator::__relocate_split_buffer_ref_5(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_isolate_ptr(
        this: *mut Self,
        __args: *mut Isolate,
        __args_2: Local<Object>,
    ) -> *mut TracedReference<Object> {
        if Self::size(this) != Self::capacity(this) {
            AllocatorTraitsObjectTracedReference::construct_object(
                *VectorLayoutObjectTracedReferenceAllocator::__alloc(&raw mut (*this).__layout),
                VectorLayoutObjectTracedReferenceAllocator::__end_ptr(&raw mut (*this).__layout),
                __args,
                __args_2,
            );
            VectorLayoutObjectTracedReferenceAllocator::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_isolate_ptr(this, __args, __args_2);
        }
        VectorLayoutObjectTracedReferenceAllocator::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorEphemeronKey {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ephemeron_key(
        this: *mut Self,
        __args: *mut *mut EphemeronKey,
    ) -> *mut BasicPersistent<EphemeronKey, StrongPersistentPolicy> {
        rt::object!(
            v = SplitBufferEphemeronKey::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutEphemeronKey::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutEphemeronKey::end(v as *mut SplitBufferSizeLayoutEphemeronKey);
        allocator_traits::<AllocatorEphemeronKey>::construct_allocator_ref_9::<*mut EphemeronKey, *mut *mut EphemeronKey>(
            *VectorLayoutEphemeronKey::__alloc(&raw mut (*this).__layout),
            end,
            *__args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutEphemeronKey::__set_sentinel(v as *mut SplitBufferSizeLayoutEphemeronKey, end);
        VectorLayoutEphemeronKey::__relocate_split_buffer_ref_4(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_ephemeron_key(
        this: *mut Self,
        __args: *mut *mut EphemeronKey,
    ) -> *mut BasicPersistent<EphemeronKey, StrongPersistentPolicy> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<AllocatorEphemeronKey>::construct_allocator_ref_9::<
                *mut EphemeronKey,
                *mut *mut EphemeronKey,
            >(
                *VectorLayoutEphemeronKey::__alloc(&raw mut (*this).__layout),
                VectorLayoutEphemeronKey::__end_ptr(&raw mut (*this).__layout),
                *__args,
            );
            VectorLayoutEphemeronKey::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_ephemeron_key(this, __args);
        }
        VectorLayoutEphemeronKey::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorIRObject {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ir_object(this: *mut Self, __args: *mut IRObject) -> *mut IRObject {
        rt::object!(
            v = __split_buffer::<IRObject>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutIRObject::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutIRObject::end(v as *mut SplitBufferSizeLayoutIRObject);
        allocator_traits::<allocator<IRObject>>::construct_allocator_ref_7(
            *VectorLayoutIRObject::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutIRObject::__set_sentinel(v as *mut SplitBufferSizeLayoutIRObject, end);
        VectorLayoutIRObject::__relocate_split_buffer_ref(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_ir_object(this: *mut Self, __args: *mut IRObject) -> *mut IRObject {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<IRObject>>::construct_allocator_ref_7(
                *VectorLayoutIRObject::__alloc(&raw mut (*this).__layout),
                VectorLayoutIRObject::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutIRObject::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_ir_object(this, __args);
        }
        VectorLayoutIRObject::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorStringTupleAllocatorI8Allocator {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_basic_string_string_tuple(
        this: *mut Self,
        __args: *mut basic_string<i8>,
    ) -> *mut tuple<basic_string<i8>> {
        rt::object!(
            v = SplitBufferStringTupleAllocator::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutStringTupleAllocatorI8Allocator::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutStringTupleAllocatorStringTuple::end(
            v as *mut SplitBufferSizeLayoutStringTupleAllocatorStringTuple,
        );
        allocator_traits::<AllocatorStringTuple>::construct_string_tuple(
            *VectorLayoutStringTupleAllocatorI8Allocator::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutStringTupleAllocatorStringTuple::__set_sentinel(
            v as *mut SplitBufferSizeLayoutStringTupleAllocatorStringTuple,
            end,
        );
        VectorLayoutStringTupleAllocatorI8Allocator::__relocate(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_basic_string(
        this: *mut Self,
        __args: *mut basic_string<i8>,
    ) -> *mut tuple<basic_string<i8>> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<AllocatorStringTuple>::construct_string_tuple(
                *VectorLayoutStringTupleAllocatorI8Allocator::__alloc(&raw mut (*this).__layout),
                VectorLayoutStringTupleAllocatorI8Allocator::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutStringTupleAllocatorI8Allocator::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string_basic_string_string_tuple(this, __args);
        }
        VectorLayoutStringTupleAllocatorI8Allocator::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorCustomSpaceBase {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_compactable_custom_space_3(
        this: *mut Self,
        __args: *mut UniquePtrCompactableCustomSpace,
    ) -> *mut UniquePtrCustomSpaceBase {
        rt::object!(
            v = __split_buffer::<UniquePtrCustomSpaceBase>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutCustomSpaceBase::end(v as *mut SplitBufferSizeLayoutCustomSpaceBase);
        allocator_traits::<allocator<UniquePtrCustomSpaceBase>>::construct_custom_space_base_compactable_custom_space_2(
            *VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutCustomSpaceBase::__set_sentinel(v as *mut SplitBufferSizeLayoutCustomSpaceBase, end);
        VectorLayoutCustomSpaceBase::__relocate(&raw mut (*this).__layout, v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_compactable_custom_space(
        this: *mut Self,
        __args: *mut UniquePtrCompactableCustomSpace_2,
    ) -> *mut UniquePtrCustomSpaceBase {
        rt::object!(
            v = __split_buffer::<UniquePtrCustomSpaceBase>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutCustomSpaceBase::end(v as *mut SplitBufferSizeLayoutCustomSpaceBase);
        allocator_traits::<allocator<UniquePtrCustomSpaceBase>>::construct_custom_space_base_compactable_custom_space(
            *VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutCustomSpaceBase::__set_sentinel(v as *mut SplitBufferSizeLayoutCustomSpaceBase, end);
        VectorLayoutCustomSpaceBase::__relocate(&raw mut (*this).__layout, v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_compactable_custom_space_2(
        this: *mut Self,
        __args: *mut UniquePtrCompactableCustomSpace_3,
    ) -> *mut UniquePtrCustomSpaceBase {
        rt::object!(
            v = __split_buffer::<UniquePtrCustomSpaceBase>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutCustomSpaceBase::end(v as *mut SplitBufferSizeLayoutCustomSpaceBase);
        allocator_traits::<allocator<UniquePtrCustomSpaceBase>>::construct_custom_space_base_compactable_custom_space_3(
            *VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutCustomSpaceBase::__set_sentinel(v as *mut SplitBufferSizeLayoutCustomSpaceBase, end);
        VectorLayoutCustomSpaceBase::__relocate(&raw mut (*this).__layout, v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_compactable_custom_space_for_sampler(
        this: *mut Self,
        __args: *mut UniquePtrCompactableCustomSpaceForSampler,
    ) -> *mut UniquePtrCustomSpaceBase {
        rt::object!(
            v = __split_buffer::<UniquePtrCustomSpaceBase>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutCustomSpaceBase::end(v as *mut SplitBufferSizeLayoutCustomSpaceBase);
        allocator_traits::<allocator<UniquePtrCustomSpaceBase>>::construct_custom_space_base_compactable_custom_space_for_sampler(*VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout), end, __args);
        end = end.add(1);
        SplitBufferSizeLayoutCustomSpaceBase::__set_sentinel(v as *mut SplitBufferSizeLayoutCustomSpaceBase, end);
        VectorLayoutCustomSpaceBase::__relocate(&raw mut (*this).__layout, v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_custom_space1(
        this: *mut Self,
        __args: *mut UniquePtrCustomSpace1,
    ) -> *mut UniquePtrCustomSpaceBase {
        rt::object!(
            v = __split_buffer::<UniquePtrCustomSpaceBase>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutCustomSpaceBase::end(v as *mut SplitBufferSizeLayoutCustomSpaceBase);
        allocator_traits::<allocator<UniquePtrCustomSpaceBase>>::construct_custom_space_base_custom_space1(
            *VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutCustomSpaceBase::__set_sentinel(v as *mut SplitBufferSizeLayoutCustomSpaceBase, end);
        VectorLayoutCustomSpaceBase::__relocate(&raw mut (*this).__layout, v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_custom_space2(
        this: *mut Self,
        __args: *mut UniquePtrCustomSpace2,
    ) -> *mut UniquePtrCustomSpaceBase {
        rt::object!(
            v = __split_buffer::<UniquePtrCustomSpaceBase>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutCustomSpaceBase::end(v as *mut SplitBufferSizeLayoutCustomSpaceBase);
        allocator_traits::<allocator<UniquePtrCustomSpaceBase>>::construct_custom_space_base_custom_space2(
            *VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutCustomSpaceBase::__set_sentinel(v as *mut SplitBufferSizeLayoutCustomSpaceBase, end);
        VectorLayoutCustomSpaceBase::__relocate(&raw mut (*this).__layout, v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_custom_space_for_test(
        this: *mut Self,
        __args: *mut UniquePtrCustomSpaceForTest,
    ) -> *mut UniquePtrCustomSpaceBase {
        rt::object!(
            v = __split_buffer::<UniquePtrCustomSpaceBase>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutCustomSpaceBase::end(v as *mut SplitBufferSizeLayoutCustomSpaceBase);
        allocator_traits::<allocator<UniquePtrCustomSpaceBase>>::construct_custom_space_base_custom_space_for_test(
            *VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutCustomSpaceBase::__set_sentinel(v as *mut SplitBufferSizeLayoutCustomSpaceBase, end);
        VectorLayoutCustomSpaceBase::__relocate(&raw mut (*this).__layout, v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_default_compactable_custom_space(
        this: *mut Self,
        __args: *mut UniquePtrDefaultCompactableCustomSpace,
    ) -> *mut UniquePtrCustomSpaceBase {
        rt::object!(
            v = __split_buffer::<UniquePtrCustomSpaceBase>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutCustomSpaceBase::end(v as *mut SplitBufferSizeLayoutCustomSpaceBase);
        allocator_traits::<allocator<UniquePtrCustomSpaceBase>>::construct_custom_space_base_default_compactable_custom_space(*VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout), end, __args);
        end = end.add(1);
        SplitBufferSizeLayoutCustomSpaceBase::__set_sentinel(v as *mut SplitBufferSizeLayoutCustomSpaceBase, end);
        VectorLayoutCustomSpaceBase::__relocate(&raw mut (*this).__layout, v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_not_compactable_custom_space(
        this: *mut Self,
        __args: *mut UniquePtrNotCompactableCustomSpace,
    ) -> *mut UniquePtrCustomSpaceBase {
        rt::object!(
            v = __split_buffer::<UniquePtrCustomSpaceBase>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutCustomSpaceBase::end(v as *mut SplitBufferSizeLayoutCustomSpaceBase);
        allocator_traits::<allocator<UniquePtrCustomSpaceBase>>::construct_custom_space_base_not_compactable_custom_space(*VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout), end, __args);
        end = end.add(1);
        SplitBufferSizeLayoutCustomSpaceBase::__set_sentinel(v as *mut SplitBufferSizeLayoutCustomSpaceBase, end);
        VectorLayoutCustomSpaceBase::__relocate(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_compactable_custom_space(
        this: *mut Self,
        __args: *mut UniquePtrCompactableCustomSpace,
    ) -> *mut UniquePtrCustomSpaceBase {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<UniquePtrCustomSpaceBase>>::construct_custom_space_base_compactable_custom_space_2(*VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout), VectorLayoutCustomSpaceBase::__end_ptr(&raw mut (*this).__layout), __args);
            VectorLayoutCustomSpaceBase::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_compactable_custom_space_3(this, __args);
        }
        VectorLayoutCustomSpaceBase::__end_ptr(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_compactable_custom_space_3(
        this: *mut Self,
        __args: *mut UniquePtrCompactableCustomSpace_2,
    ) -> *mut UniquePtrCustomSpaceBase {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<UniquePtrCustomSpaceBase>>::construct_custom_space_base_compactable_custom_space(*VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout), VectorLayoutCustomSpaceBase::__end_ptr(&raw mut (*this).__layout), __args);
            VectorLayoutCustomSpaceBase::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_compactable_custom_space(this, __args);
        }
        VectorLayoutCustomSpaceBase::__end_ptr(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_compactable_custom_space_2(
        this: *mut Self,
        __args: *mut UniquePtrCompactableCustomSpace_3,
    ) -> *mut UniquePtrCustomSpaceBase {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<UniquePtrCustomSpaceBase>>::construct_custom_space_base_compactable_custom_space_3(*VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout), VectorLayoutCustomSpaceBase::__end_ptr(&raw mut (*this).__layout), __args);
            VectorLayoutCustomSpaceBase::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_compactable_custom_space_2(this, __args);
        }
        VectorLayoutCustomSpaceBase::__end_ptr(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_compactable_custom_space_for_sampler(
        this: *mut Self,
        __args: *mut UniquePtrCompactableCustomSpaceForSampler,
    ) -> *mut UniquePtrCustomSpaceBase {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<UniquePtrCustomSpaceBase>>::construct_custom_space_base_compactable_custom_space_for_sampler(*VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout), VectorLayoutCustomSpaceBase::__end_ptr(&raw mut (*this).__layout), __args);
            VectorLayoutCustomSpaceBase::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_compactable_custom_space_for_sampler(this, __args);
        }
        VectorLayoutCustomSpaceBase::__end_ptr(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_custom_space1(
        this: *mut Self,
        __args: *mut UniquePtrCustomSpace1,
    ) -> *mut UniquePtrCustomSpaceBase {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<UniquePtrCustomSpaceBase>>::construct_custom_space_base_custom_space1(
                *VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout),
                VectorLayoutCustomSpaceBase::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutCustomSpaceBase::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_custom_space1(this, __args);
        }
        VectorLayoutCustomSpaceBase::__end_ptr(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_custom_space2(
        this: *mut Self,
        __args: *mut UniquePtrCustomSpace2,
    ) -> *mut UniquePtrCustomSpaceBase {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<UniquePtrCustomSpaceBase>>::construct_custom_space_base_custom_space2(
                *VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout),
                VectorLayoutCustomSpaceBase::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutCustomSpaceBase::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_custom_space2(this, __args);
        }
        VectorLayoutCustomSpaceBase::__end_ptr(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_custom_space_for_test(
        this: *mut Self,
        __args: *mut UniquePtrCustomSpaceForTest,
    ) -> *mut UniquePtrCustomSpaceBase {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<UniquePtrCustomSpaceBase>>::construct_custom_space_base_custom_space_for_test(
                *VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout),
                VectorLayoutCustomSpaceBase::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutCustomSpaceBase::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_custom_space_for_test(this, __args);
        }
        VectorLayoutCustomSpaceBase::__end_ptr(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_default_compactable_custom_space(
        this: *mut Self,
        __args: *mut UniquePtrDefaultCompactableCustomSpace,
    ) -> *mut UniquePtrCustomSpaceBase {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<UniquePtrCustomSpaceBase>>::construct_custom_space_base_default_compactable_custom_space(*VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout), VectorLayoutCustomSpaceBase::__end_ptr(&raw mut (*this).__layout), __args);
            VectorLayoutCustomSpaceBase::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_default_compactable_custom_space(this, __args);
        }
        VectorLayoutCustomSpaceBase::__end_ptr(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_not_compactable_custom_space(
        this: *mut Self,
        __args: *mut UniquePtrNotCompactableCustomSpace,
    ) -> *mut UniquePtrCustomSpaceBase {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<UniquePtrCustomSpaceBase>>::construct_custom_space_base_not_compactable_custom_space(*VectorLayoutCustomSpaceBase::__alloc(&raw mut (*this).__layout), VectorLayoutCustomSpaceBase::__end_ptr(&raw mut (*this).__layout), __args);
            VectorLayoutCustomSpaceBase::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_not_compactable_custom_space(this, __args);
        }
        VectorLayoutCustomSpaceBase::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorI32PersistentMapAllocator {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_zone(this: *mut Self, __args: *mut Zone) -> *mut PersistentMap_2<i32> {
        rt::object!(
            v = __split_buffer::<PersistentMap_2<i32>>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutI32PersistentMapAllocator::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutI32PersistentMapAllocator::end(
            v as *mut SplitBufferSizeLayoutI32PersistentMapAllocator,
        );
        AllocatorTraitsI32PersistentMap::construct_i32_persistent_map(
            *VectorLayoutI32PersistentMapAllocator::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutI32PersistentMapAllocator::__set_sentinel(
            v as *mut SplitBufferSizeLayoutI32PersistentMapAllocator,
            end,
        );
        VectorLayoutI32PersistentMapAllocator::__relocate(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_zone(this: *mut Self, __args: *mut Zone) -> *mut PersistentMap_2<i32> {
        if Self::size(this) != Self::capacity(this) {
            AllocatorTraitsI32PersistentMap::construct_i32_persistent_map(
                *VectorLayoutI32PersistentMapAllocator::__alloc(&raw mut (*this).__layout),
                VectorLayoutI32PersistentMapAllocator::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutI32PersistentMapAllocator::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_zone(this, __args);
        }
        VectorLayoutI32PersistentMapAllocator::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorDebugSideTableEntry {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i32(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut VectorEntryValue,
    ) -> *mut DebugSideTableEntry {
        rt::object!(
            v = __split_buffer::<DebugSideTableEntry>::construct(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutDebugSideTableEntry::__alloc(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutDebugSideTableEntry::end(v as *mut SplitBufferSizeLayoutDebugSideTableEntry);
        allocator_traits::<allocator<DebugSideTableEntry>>::construct_ptr_allocator_ref_2::<
            i32,
            VectorEntryValue,
            i32,
            VectorEntryValue,
        >(*VectorLayoutDebugSideTableEntry::__alloc(&raw mut (*this).__layout), end, *__args, __args_2);
        end = end.add(1);
        SplitBufferSizeLayoutDebugSideTableEntry::__set_sentinel(
            v as *mut SplitBufferSizeLayoutDebugSideTableEntry,
            end,
        );
        VectorLayoutDebugSideTableEntry::__relocate_split_buffer_ref_3(&raw mut (*this).__layout, v);
        end
    }
}

impl VectorBoolAllocator {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __bit_iterator<Self, true> { Self::__make_iter_const(this, 0) }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __bit_iterator<Self, true> {
        Self::__make_iter_const(this, (*this).__size)
    }

    #[inline]
    pub unsafe fn __init_with_size(
        this: *mut Self,
        __first: __bit_iterator<Self, true>,
        __last: __bit_iterator<Self, true>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<vector_destroy_vector>);
        __make_exception_guard::<__exception_guard_noexceptions<vector_destroy_vector>, vector_destroy_vector>(
            &raw mut guard,
            vector_destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_bool_vector___bit_iterator(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __make_iter_const(this: *const Self, __pos: usize) -> __bit_iterator<Self, true> {
        <__bit_iterator<Self, true>>::new((*this).__begin.add(__pos / 64), (__pos % 64) as u32)
    }

    #[inline]
    pub unsafe fn __construct_at_end_bool_ptr(this: *mut Self, __first: *const bool, __last: *const bool, __n: usize) {
        __copy::<*const bool, BitIteratorBool, ()>(__first, __last, Self::end(this));
        (*this).__size = (*this).__size.wrapping_add(__n);
        // Ensure uninitialized leading bits in the last word are set to zero
        if Self::end(this).__ctz != 0 {
            fill_n::<BitIteratorBool, u32, i32>(Self::end(this), 64u32.wrapping_sub(Self::end(this).__ctz), &0);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_bool_vector___bit_iterator(
        this: *mut Self,
        __first: __bit_iterator<Self, true>,
        __last: __bit_iterator<Self, true>,
        __n: usize,
    ) {
        __copy_2::<
            __bit_iterator<Self, true>,
            BitIteratorBool,
            SpecializedAlgorithmBool,
            UnwrapIterImplBoolVectorBitIterator,
        >(__first, __last, Self::end(this));
        (*this).__size = (*this).__size.wrapping_add(__n);
        // Ensure uninitialized leading bits in the last word are set to zero
        if Self::end(this).__ctz != 0 {
            fill_n::<BitIteratorBool, u32, i32>(Self::end(this), 64u32.wrapping_sub(Self::end(this).__ctz), &0);
        }
    }

    #[inline]
    pub unsafe fn construct_with_first(
        this: *mut Self,
        __first: __bit_iterator<Self, true>,
        __last: __bit_iterator<Self, true>,
    ) {
        (*this).__begin = std::ptr::null_mut::<usize>();
        (*this).__size = 0;
        (*this).__cap = 0;
        let n = iterator::distance::<__bit_iterator<Self, true>>(__first, __last) as usize;
        Self::__init_with_size(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn construct_from_bool(this: *mut Self, __il: initializer_list<bool>) {
        (*this).__begin = std::ptr::null_mut::<usize>();
        (*this).__size = 0;
        (*this).__cap = 0;
        let n = __il.size();
        if n > 0 {
            Self::__vallocate(this, n);
            Self::__construct_at_end_bool_ptr(this, __il.begin(), __il.end(), n);
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, __v: *const Self) {
        (*this).__begin = std::ptr::null_mut::<usize>();
        (*this).__size = 0;
        (*this).__cap = 0;
        _ = allocator_traits::<allocator<usize>>::select_on_container_copy_construction(allocator::<usize> {
            _empty: 0,
            _of: std::marker::PhantomData,
        });
        if Self::size(__v) > 0 {
            Self::__vallocate(this, Self::size(__v));
            copy_n_ptr::<*mut usize, usize, ()>(
                (*__v).__begin,
                Self::__external_cap_to_internal(Self::size(__v)),
                (*this).__begin,
            );
            (*this).__size = Self::size(__v);
        }
    }

    #[inline]
    pub unsafe fn new_move(__v: *mut Self) -> Self {
        Self {
            __begin: __exchange_ptr::<usize>(&raw mut (*__v).__begin, &mut std::ptr::null_mut::<rt::c_void>()),
            __size: __exchange_usize(&raw mut (*__v).__size, 0),
            __cap: __exchange_usize(&raw mut (*__v).__cap, 0),
        }
    }
}
