// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__hash_table

use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_platform::TraceStateObserver;
use crate::lib::memory;
use crate::lib::algorithm::fill_n_hash_node_ptr___hash_node_base_ptr_ptr;
use crate::lib::functional::{HashPtr, __hash_impl, __hash_impl_2, equal_to, hash};
use crate::lib::hash_table::{
    BucketListDeallocatorHashNodePtrHashNodeBasePtr, BucketListDeallocatorIsolate_2,
    BucketListDeallocatorNativeModule_4, HashConstIteratorHeapObjectTaggedHashNodePtr, HashConstIteratorI32HashNodePtr,
    HashConstIteratorMemoryChunk, HashConstIteratorNodePtrHashNodePtr, HashConstIteratorOpIndexHashNodePtr,
    HashConstIteratorOperation, HashConstIteratorString16HashNodePtr, HashConstIteratorU32HashNodePtr,
    HashConstIteratorUsizeHashValueTypeHashNodePtr_2, HashIteratorCachedStackFrameKey, HashIteratorCodeEntry,
    HashIteratorCompilationDependency, HashIteratorEphemeronHashTable, HashIteratorFunctionSig,
    HashIteratorHeapObjectHandleHashValueTypeHashNodePtr, HashIteratorHeapObjectTaggedHashNodePtr,
    HashIteratorHeapObjectTaggedHashValueTypeHashNodePtr, HashIteratorI32HashNodePtr,
    HashIteratorI32HashValueTypeHashNodePtr_5, HashIteratorI32HashValueTypeHashNodePtr_7,
    HashIteratorI32PairHashValueTypeHashNodePtr, HashIteratorI32PairHashValueTypeHashNodePtr_2,
    HashIteratorImportWrapperCacheKey, HashIteratorIsizePairHashValueTypeHashNodePtr, HashIteratorJSDispatchHandle,
    HashIteratorMap, HashIteratorMemoryChunk, HashIteratorModuleHandleHashValueTypeHashNodePtr,
    HashIteratorNodePtrHashNodePtr, HashIteratorNodePtrHashValueTypeHashNodePtr, HashIteratorObject,
    HashIteratorOpIndexHashNodePtr, HashIteratorOperation, HashIteratorRpoNumber, HashIteratorSharedFunctionInfo,
    HashIteratorStackEntryWrapperCacheKey, HashIteratorString16HashNodePtr, HashIteratorString_17,
    HashIteratorU32HashNodePtr, HashIteratorU32HashValueTypeHashNodePtr, HashIteratorUsizeHashNodePtr,
    HashIteratorUsizeHashValueTypeHashNodePtr_3, HashIteratorValueNode, HashIteratorVoidPtrHashValueTypeHashNodePtr,
    HashIteratorWasmCodePtrHashValueTypeHashNodePtr, HashNodeBaseCachedStackFrameKey, HashNodeBaseCodeEntry,
    HashNodeBaseCompilationDependency, HashNodeBaseData, HashNodeBaseEphemeronHashTable, HashNodeBaseFunctionSig,
    HashNodeBaseHeapObjectHandleHashValueTypeHashNodePtr, HashNodeBaseHeapObjectTaggedHashNodePtr,
    HashNodeBaseHeapObjectTaggedHashValueTypeHashNodePtr, HashNodeBaseI32HashNodePtr,
    HashNodeBaseI32HashValueTypeHashNodePtr_5, HashNodeBaseI32HashValueTypeHashNodePtr_7,
    HashNodeBaseI32HashValueTypeHashNodePtr_8, HashNodeBaseI32PairHashValueTypeHashNodePtr,
    HashNodeBaseI32PairHashValueTypeHashNodePtr_2, HashNodeBaseImportWrapperCacheKey,
    HashNodeBaseIsizePairHashValueTypeHashNodePtr, HashNodeBaseJSDispatchHandle, HashNodeBaseMap,
    HashNodeBaseMemoryChunk, HashNodeBaseModuleHandleHashValueTypeHashNodePtr, HashNodeBaseNodePtrHashNodePtr,
    HashNodeBaseNodePtrHashValueTypeHashNodePtr, HashNodeBaseObject, HashNodeBaseOpIndexHashNodePtr,
    HashNodeBaseOperation, HashNodeBaseRpoNumber, HashNodeBaseSharedFunctionInfo,
    HashNodeBaseStackEntryWrapperCacheKey, HashNodeBaseString16HashNodePtr, HashNodeBaseString_16,
    HashNodeBaseString_18, HashNodeBaseTraceStateObserver, HashNodeBaseU32HashNodePtr,
    HashNodeBaseU32HashValueTypeHashNodePtr, HashNodeBaseUsizeHashNodePtr, HashNodeBaseValueNode,
    HashNodeBaseVoidPtrHashValueTypeHashNodePtr, HashNodeBaseWasmCodePtrHashValueTypeHashNodePtr,
    HashNodeBytecodeSequenceNode, HashNodeCallProbabilities, HashNodeCallProbability, HashNodeCodeToLogPerModule,
    HashNodeConstant, HashNodeCpuProfiler, HashNodeDebugSideTable, HashNodeFixedUInt16Array,
    HashNodeFunctionTypeFeedback, HashNodeHeapObject, HashNodeHeapObjectTagged,
    HashNodeHeapObjectTaggedUnorderedSetUniquePtr, HashNodeI32Map, HashNodeI32UnorderedMapUniquePtr,
    HashNodeI8ArrayUniquePtr, HashNodeInlinedAllocation, HashNodeIsize, HashNodeNativeContextTagInfo,
    HashNodeNativeModuleInfo, HashNodeNodeIsize, HashNodeOpIndexSnapshotTableKey, HashNodePackNode,
    HashNodePerIsolateThreadData, HashNodeProcessedFeedback, HashNodeProfileNode, HashNodePropertyAccessInfo,
    HashNodeScript, HashNodeScriptData, HashNodeSourceTextModule, HashNodeStrHeapObject, HashNodeString,
    HashNodeString_2, HashNodeTypedSlots, HashNodeU32Builtin, HashNodeU32U32, HashNodeU32Usize, HashNodeU32Vector,
    HashNodeUsizeI32, HashNodeUsizePairVector, HashNodeUsizePtr, HashNodeUsizeVoid, HashNodeV8DebuggerId,
    HashNodeValueType, HashNodeVariableTrackerState, HashNodeVirtualObjectU32, HashNodeVoidPtrPtr,
    HashNodeVoidPtrUsize, HashNodeWeakScriptHandle, HashTableAbstractCode, HashTableBackingStore, HashTableBaseData,
    HashTableBytecodeSequenceNode, HashTableCallProbabilities, HashTableCallProbability, HashTableCharacterRange,
    HashTableCodeEntry, HashTableCodeToLogPerModule, HashTableCompilationDependency, HashTableConstant,
    HashTableContext, HashTableCopyConstructClosureValueNode, HashTableCpuProfiler, HashTableDebugSideTable,
    HashTableEmplaceUniqueClosureBuiltinBuiltin, HashTableEmplaceUniqueClosureBuiltinBuiltinRef,
    HashTableEmplaceUniqueClosureBuiltinBuiltinRef_2, HashTableEmplaceUniqueClosureBuiltinBuiltin_2,
    HashTableEmplaceUniqueClosureBytecode, HashTableEmplaceUniqueClosureCallProbability,
    HashTableEmplaceUniqueClosureCodeEntry, HashTableEmplaceUniqueClosureCodeEntryAndPosition,
    HashTableEmplaceUniqueClosureCompilationDependency, HashTableEmplaceUniqueClosureConstant,
    HashTableEmplaceUniqueClosureEphemeronHashTable, HashTableEmplaceUniqueClosureFeedbackSource,
    HashTableEmplaceUniqueClosureFixedUInt16Array, HashTableEmplaceUniqueClosureHeapObjectHandle,
    HashTableEmplaceUniqueClosureHeapObjectHandleTuple, HashTableEmplaceUniqueClosureHeapObjectTaggedHashValueType,
    HashTableEmplaceUniqueClosureHeapObjectTaggedHeapObjectTaggedHeapObject,
    HashTableEmplaceUniqueClosureHeapObjectTaggedHeapObjectTaggedKeyEqualSafe,
    HashTableEmplaceUniqueClosureHeapObjectTaggedHeapObjectTaggedRef,
    HashTableEmplaceUniqueClosureHeapObjectTaggedUnorderedSetUniquePtr, HashTableEmplaceUniqueClosureI32FlatHashSet,
    HashTableEmplaceUniqueClosureI32HashValueTypeOpIndex,
    HashTableEmplaceUniqueClosureI32HashValueTypeV8DebuggerBarrier,
    HashTableEmplaceUniqueClosureI32HashValueTypeV8DebuggerId, HashTableEmplaceUniqueClosureI32PairMoveTuple,
    HashTableEmplaceUniqueClosureI32PairTuple, HashTableEmplaceUniqueClosureI32TupleI32UnorderedMapUniquePtr,
    HashTableEmplaceUniqueClosureI32TupleI32UnorderedMapUniquePtr_2,
    HashTableEmplaceUniqueClosureImportWrapperCacheKey, HashTableEmplaceUniqueClosureInlinedAllocationPtrHashValueType,
    HashTableEmplaceUniqueClosureIsizePairTuple, HashTableEmplaceUniqueClosureIsizeTuple,
    HashTableEmplaceUniqueClosureMap, HashTableEmplaceUniqueClosureMemoryChunkPtr,
    HashTableEmplaceUniqueClosureMemoryChunkPtrTuple, HashTableEmplaceUniqueClosureModuleHandleHashValueType,
    HashTableEmplaceUniqueClosureModuleTypeIndex, HashTableEmplaceUniqueClosureMutablePagePtrMoveTuple,
    HashTableEmplaceUniqueClosureMutablePagePtrTuple, HashTableEmplaceUniqueClosureNativeModulePtrHashValueType,
    HashTableEmplaceUniqueClosureNativeModulePtrHashValueType_2, HashTableEmplaceUniqueClosureNodePtrNodeHashCode,
    HashTableEmplaceUniqueClosureNodePtrZoneVector, HashTableEmplaceUniqueClosureObject,
    HashTableEmplaceUniqueClosureOpIndexHashValueType, HashTableEmplaceUniqueClosureOpIndexOpIndexZoneAllocator,
    HashTableEmplaceUniqueClosureOperation, HashTableEmplaceUniqueClosurePropertyAccessTarget,
    HashTableEmplaceUniqueClosureRpoNumber, HashTableEmplaceUniqueClosureSourceTextModule,
    HashTableEmplaceUniqueClosureStackEntryWrapperCacheKey, HashTableEmplaceUniqueClosureStackFrame,
    HashTableEmplaceUniqueClosureString16, HashTableEmplaceUniqueClosureStringHandleHandleHash,
    HashTableEmplaceUniqueClosureStringHandleHashValueType, HashTableEmplaceUniqueClosureStringHandleStringHandleHash,
    HashTableEmplaceUniqueClosureThreadId, HashTableEmplaceUniqueClosureU32HashValueTypeU32,
    HashTableEmplaceUniqueClosureU32HashValueTypeVariableTrackerState,
    HashTableEmplaceUniqueClosureU32HashValueTypeVirtualObject, HashTableEmplaceUniqueClosureU32I32,
    HashTableEmplaceUniqueClosureU32I32_2, HashTableEmplaceUniqueClosureU32MoveTupleU32,
    HashTableEmplaceUniqueClosureU32MoveTupleU32_2, HashTableEmplaceUniqueClosureU32TupleCharacterRange,
    HashTableEmplaceUniqueClosureU32Usize, HashTableEmplaceUniqueClosureU8,
    HashTableEmplaceUniqueClosureUsizeHashValueTypeI8, HashTableEmplaceUniqueClosureUsizeHashValueTypeI8_2,
    HashTableEmplaceUniqueClosureUsizeI32, HashTableEmplaceUniqueClosureUsizeI32_2,
    HashTableEmplaceUniqueClosureUsizeRefTuple, HashTableEmplaceUniqueClosureUsizeRefTuple_2,
    HashTableEmplaceUniqueClosureUsizeTupleI8, HashTableEmplaceUniqueClosureUsizeTupleI8_2,
    HashTableEmplaceUniqueClosureValueNodePtrTupleTuple, HashTableEmplaceUniqueClosureVoidPtrHashValueTypeBackingStore,
    HashTableEmplaceUniqueClosureVoidPtrHashValueTypeUsize_2, HashTableEmplaceUniqueClosureVoidPtrHashValueTypeUsize_3,
    HashTableEmplaceUniqueClosureVoidPtrPtrRef, HashTableEmplaceUniqueClosureVoidPtrUsize,
    HashTableEmplaceUniqueClosureWasmCodePtrTuple, HashTableEmplaceUniqueClosureWasmCodePtrTuple_2,
    HashTableEmplaceUniqueClosureWasmMemoryAddress, HashTableFixedUInt16Array, HashTableFunctionTypeFeedback,
    HashTableGapJumpRecordRecord, HashTableHeapObjectHandle, HashTableHeapObjectTaggedHeapObjectTaggedEqualTo,
    HashTableHeapObjectTaggedHeapObjectTaggedUnorderedMapEqual, HashTableHeapObjectTaggedKeyEqualSafe,
    HashTableHeapObjectTaggedUnorderedSetUniquePtr, HashTableI32FlatHashSet, HashTableI32I32Allocator,
    HashTableI32I32PairPairAllocator, HashTableI32Map, HashTableI32SmallVector, HashTableI32UnorderedMapUniquePtr,
    HashTableI8ArrayUniquePtr, HashTableInlinedAllocationPtrZoneUnorderedSetPtr, HashTableInstanceType,
    HashTableIsizeMutablePage, HashTableJSObjectFieldStats, HashTableMap, HashTableMemoryChunk,
    HashTableModuleTypeIndex, HashTableNativeContextTagInfo, HashTableNativeModuleInfo, HashTableNode,
    HashTableNodePtrI32PairPairZoneAllocator, HashTableNodePtrIsizePairPairZoneAllocator,
    HashTableNodePtrIsizePairZoneAllocator, HashTableNodePtrNodePtrZoneAllocator, HashTableNodePtrValueNode,
    HashTableNodePtrZoneVector, HashTableObjectHandleString, HashTableObjectTagged,
    HashTableOpIndexOpIndexZoneAllocator, HashTableOpIndexSnapshotTableKey,
    HashTableOpIndexSnapshotTableKeyDoublyThreadedList, HashTableOperation, HashTablePackNodePtr,
    HashTablePerIsolateThreadData, HashTableProcessedFeedback, HashTableProfileNode, HashTablePropertyAccessInfo,
    HashTableScript, HashTableScriptData, HashTableSourceTextModule, HashTableStackFrame, HashTableStrHeapObject,
    HashTableString16String16, HashTableStringHandleHash, HashTableStringStringHandleHash, HashTableStringUnorderedMap,
    HashTableTraceStateObserver, HashTableTypedSlots, HashTableU32, HashTableU32Builtin, HashTableU32ContextHash,
    HashTableU32JSDispatchHandle, HashTableU32U32, HashTableU32Vector, HashTableU8, HashTableUnorderedStringSet,
    HashTableUsizeHeapObject, HashTableUsizeI32, HashTableUsizePairVector, HashTableUsizePtr, HashTableUsizeUsize,
    HashTableUsizeVoid, HashTableV8DebuggerBarrier, HashTableV8DebuggerId, HashTableValueType,
    HashTableVariableTrackerState, HashTableVirtualObjectU32, HashTableVoidPtrPtr, HashTableVoidPtrUsize,
    HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey, HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
    HashTableWeakScriptHandle, __bucket_list_deallocator, __constrain_hash_2, __hash_const_iterator, __hash_iterator,
    __hash_node, __hash_node_base, __hash_node_destructor, __is_hash_power2_2, eq, ne, ne_hash_const_iterator,
};
use crate::lib::math::ceil_2;
use crate::lib::memory::{
    AllocatorEphemeronHashTable, AllocatorI32HashNode, AllocatorI32HashValueTypeHashNodeI32,
    AllocatorJSDispatchHandleHashValueTypeHashNode, AllocatorSharedFunctionInfo,
    AllocatorStringHashValueTypeHashNodeInstanceType, AllocatorTraitsIsolate_2, AllocatorU32HashNode,
    UniquePtrBasePagePtrHashValueTypeHashNode, UniquePtrBuiltinHashValueTypeHashNodeCallProbability,
    UniquePtrBuiltinHashValueTypeHashNodePtrHashNodeBasePtrArray_2,
    UniquePtrBuiltinHashValueTypeHashNodePtrHashNodeBasePtrArray_3,
    UniquePtrBuiltinHashValueTypeHashNodePtrHashNodeBasePtrArray_4, UniquePtrBytecodeHashValueTypeHashNode,
    UniquePtrBytecodeHashValueTypeHashNodePtrHashNodeBasePtrArray, UniquePtrCachedStackFrameKeyHashValueTypeHashNode,
    UniquePtrCachedStackFrameKeyHashValueTypeHashNodePtrHashNodeBasePtrArray,
    UniquePtrCodeEntryAndPositionHashValueTypeHashNode,
    UniquePtrCodeEntryAndPositionHashValueTypeHashNodePtrHashNodeBasePtrArray, UniquePtrCodeEntryPtrHashNode,
    UniquePtrCodeEntryPtrHashNodePtrHashNodeBasePtrArray, UniquePtrCompilationDependencyPtrHashNode,
    UniquePtrCompilationDependencyPtrHashNodePtrHashNodeBasePtrArray, UniquePtrDebugSideTable,
    UniquePtrEphemeronHashTableTaggedHashValueTypeHashNode, UniquePtrFeedbackSourceHashValueTypeHashNode,
    UniquePtrFeedbackSourceHashValueTypeHashNodePtrHashNodeBasePtrArray, UniquePtrFunctionSig,
    UniquePtrHandleHeapObject, UniquePtrHandleModule, UniquePtrHandleString,
    UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayBasePage,
    UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayInlinedAllocation,
    UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayIsolate_2,
    UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayMemoryChunk,
    UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayMutablePage,
    UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayMutablePage_2,
    UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayNativeModule,
    UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayNativeModule_2,
    UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayNativeModule_4,
    UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayNode_3,
    UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayPtrHashValueTypeHashNodePtrHashNodeBasePtr,
    UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayPtrHashValueTypeHashNodePtrHashNodeBasePtr_2,
    UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayPtrHashValueTypeHashNodePtrHashNodeBasePtr_3,
    UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayWasmCode,
    UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayWasmCode_2, UniquePtrHeapObjectHandleHashNode,
    UniquePtrHeapObjectHandleHashNodePtrHashNodeBasePtrArray, UniquePtrHeapObjectHandleHashValueTypeHashNode,
    UniquePtrHeapObjectTaggedHashNode, UniquePtrHeapObjectTaggedHashNodePtrHashNodeBasePtrArray,
    UniquePtrHeapObjectTaggedHashValueTypeHashNodeMap,
    UniquePtrHeapObjectTaggedHashValueTypeHashNodeNativeContextTagInfo, UniquePtrHeapObjectTaggedUnorderedSet,
    UniquePtrI32HashNode, UniquePtrI32HashNodePtrHashNodeBasePtrArray, UniquePtrI32HashValueTypeHashNodeConstant,
    UniquePtrI32HashValueTypeHashNodeI32SmallVector, UniquePtrI32HashValueTypeHashNodeI32UnorderedMapUniquePtr,
    UniquePtrI32HashValueTypeHashNodeOpIndex,
    UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_13,
    UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_14,
    UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_2,
    UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_22,
    UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_7,
    UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator,
    UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_2,
    UniquePtrI32HashValueTypeHashNodeScriptData, UniquePtrI32HashValueTypeHashNodeUsize,
    UniquePtrI32HashValueTypeHashNodeV8DebuggerBarrier, UniquePtrI32HashValueTypeHashNodeV8DebuggerId,
    UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeAllocatorHashNodeDestructor,
    UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeZoneAllocatorHashNodeDestructor, UniquePtrI8Array,
    UniquePtrImportWrapperCacheKeyHashValueTypeHashNode,
    UniquePtrImportWrapperCacheKeyHashValueTypeHashNodePtrHashNodeBasePtrArray,
    UniquePtrInlinedAllocationPtrHashValueTypeHashNode,
    UniquePtrInstanceTypeHashValueTypeHashNodePtrHashNodeBasePtrArray, UniquePtrIsizeHashValueTypeHashNode,
    UniquePtrIsizeHashValueTypeHashNodePtrHashNodeBasePtrArray, UniquePtrIsizePairHashValueTypeHashNode,
    UniquePtrIsolatePtrHashValueTypeHashNodeCpuProfiler, UniquePtrJSDispatchHandle, UniquePtrMap,
    UniquePtrMemoryChunkPtrHashNode, UniquePtrMemoryChunkPtrHashNodePtrHashNodeBasePtrArray,
    UniquePtrMemoryChunkPtrHashValueTypeHashNode, UniquePtrModuleHandleHashValueTypeHashNode,
    UniquePtrMutablePageIsize, UniquePtrMutablePageTypedSlots, UniquePtrNativeModuleInfo,
    UniquePtrNativeModulePtrHashValueTypeHashNodeNativeModuleInfo,
    UniquePtrNodePtrHashNodeNodePtrHashNodeZoneAllocatorHashNodeDestructor,
    UniquePtrNodePtrHashNodePtrHashNodeBasePtrArrayHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator,
    UniquePtrNodePtrHashValueTypeHashNodeNode, UniquePtrObjectTaggedHashNode,
    UniquePtrObjectTaggedHashNodePtrHashNodeBasePtrArray,
    UniquePtrOpIndexHashNodeOpIndexHashNodeZoneAllocatorHashNodeDestructor,
    UniquePtrOpIndexHashNodePtrHashNodeBasePtrArrayOpIndexHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator,
    UniquePtrOpIndexHashValueTypeHashNodeBaseData, UniquePtrOpIndexHashValueTypeHashNodePackNodePtr,
    UniquePtrOpIndexHashValueTypeHashNodePtrHashNodeBasePtrArray_3,
    UniquePtrOpIndexHashValueTypeHashNodePtrHashNodeBasePtrArray_4,
    UniquePtrOpIndexHashValueTypeHashNodePtrHashNodeBasePtrArray_5, UniquePtrOperationPtrHashNode,
    UniquePtrOperationPtrHashNodePtrHashNodeBasePtrArray,
    UniquePtrPairHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator,
    UniquePtrPairHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocatorI32,
    UniquePtrPairHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocatorIsize,
    UniquePtrPropertyAccessTargetHashValueTypeHashNode,
    UniquePtrPropertyAccessTargetHashValueTypeHashNodePtrHashNodeBasePtrArray, UniquePtrRpoNumberHashValueTypeHashNode,
    UniquePtrRpoNumberHashValueTypeHashNodePtrHashNodeBasePtrArray, UniquePtrSharedFunctionInfo, UniquePtrSignature,
    UniquePtrSourceTextModuleTaggedHashNode, UniquePtrSourceTextModuleTaggedHashNodePtrHashNodeBasePtrArray,
    UniquePtrStackEntryWrapperCacheKeyHashValueTypeHashNode,
    UniquePtrStackEntryWrapperCacheKeyHashValueTypeHashNodePtrHashNodeBasePtrArray, UniquePtrString16HashNode,
    UniquePtrString16HashNodePtrHashNodeBasePtrArray, UniquePtrString16HashValueTypeHashNodePtrHashNodeBasePtrArray_2,
    UniquePtrStringHandleHashNode, UniquePtrStringHandleHashNodePtrHashNodeBasePtrArray,
    UniquePtrStringHandleHashValueTypeHashNode, UniquePtrStringHashValueTypeHashNodeInstanceType, UniquePtrStrongAlias,
    UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayEphemeronHashTable,
    UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayHeapObject,
    UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayHeapObject_2,
    UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayHeapObject_3,
    UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayHeapObject_4,
    UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayMap, UniquePtrTaggedPairHashNodePtrHashNodeBasePtrArray,
    UniquePtrThreadIdHashValueTypeHashNode, UniquePtrThreadIdHashValueTypeHashNodePtrHashNodeBasePtrArray,
    UniquePtrTraceStateObserverPtrHashNodePtrHashNodeBasePtrArray, UniquePtrTuple, UniquePtrU32HashNode,
    UniquePtrU32HashNodePtrHashNodeBasePtrArray, UniquePtrU32HashValueTypeHashNodeCharacterRange,
    UniquePtrU32HashValueTypeHashNodeFixedUInt16Array,
    UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_2,
    UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_4,
    UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_5,
    UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_8,
    UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_2,
    UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_3,
    UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_4,
    UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_5,
    UniquePtrU32HashValueTypeHashNodeU32, UniquePtrU32HashValueTypeHashNodeU32Vector,
    UniquePtrU32HashValueTypeHashNodeUsizePtr, UniquePtrU32HashValueTypeHashNodeVariableTrackerState,
    UniquePtrU32HashValueTypeHashNodeVirtualObject, UniquePtrUsizeHashNodePtrHashNodeBasePtrArray,
    UniquePtrUsizeHashValueTypeHashNodeI8, UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_12,
    UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_4,
    UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_8, UniquePtrUsizeHashValueTypeHashNodeU32,
    UniquePtrUsizeHashValueTypeHashNodeVoid, UniquePtrValueNodePtrTupleHashValueTypeHashNode,
    UniquePtrVoidPtrHashValueTypeHashNodeBackingStore, UniquePtrVoidPtrHashValueTypeHashNodeUsize,
    UniquePtrVoidPtrHashValueTypeHashNodeVoidPtrPtr, UniquePtrWasmCodePtrHashValueTypeHashNodeDebugSideTable,
    UniquePtrWasmCodePtrHashValueTypeHashNodeU8, UniquePtrWasmMemoryAddressHashValueTypeHashNode,
    UniquePtrWasmMemoryAddressHashValueTypeHashNodePtrHashNodeBasePtrArray, __construct_at_4, __construct_at_i32_2,
    __construct_at_usize_hash_value_type___hash_node_ptr_move_tuple,
    __construct_at_usize_ref_hash_value_type___hash_node, __construct_at_usize_usize, __destroy_at, allocator,
    allocator_traits, shared_ptr,
};
use crate::lib::string::basic_string;
use crate::lib::tuple::{
    TupleContextLocalMove, TupleI32Pair, TupleI32PairMove, TupleIsize, TupleIsolatePtrRef, TupleJSDispatchHandle,
    TupleValueNodePtrTuple, tuple, tuple_2, tuple_5,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::unordered_map::{
    UnorderedMapEqualCodeToLogPerModule, UnorderedMapEqualI32ValueNode, UnorderedMapHasherCodeToLogPerModule,
    UnorderedMapHasherI32ValueNode,
};
use crate::lib::utility::{
    PairBasePagePtrHashValueTypeHashNodePtrHashIterator, PairBuiltinHashValueTypeHashNodePtrHashIterator_4,
    PairBytecode, PairCachedStackFrameKeyConst, PairCodeEntryAndPosition, PairEphemeronHashTableTaggedConst,
    PairFeedbackSourceHashValueTypeHashNodePtrHashIterator, PairFunctionSigSignatureConst, PairHeapObjectHandleConst,
    PairHeapObjectHandleHashNodePtrHashIterator, PairHeapObjectTaggedConstMap,
    PairHeapObjectTaggedHashValueTypeHashNodePtrHashIterator_3, PairI32ConstI32SmallVector, PairI32ConstOpIndex_2,
    PairI32ConstV8DebuggerBarrier, PairI32HashValueTypeHashNodePtrHashIterator_11,
    PairI32HashValueTypeHashNodePtrHashIterator_16, PairI32HashValueTypeHashNodePtrHashIterator_4,
    PairI32HashValueTypeHashNodePtrHashIterator_9, PairI32PairConstI32I32, PairI32PairConstNode,
    PairImportWrapperCacheKey, PairInlinedAllocationPtrHashValueTypeHashNodePtrHashIterator,
    PairIsizeHashValueTypeHashNodePtrHashIterator, PairIsizePairConstNode,
    PairIsolatePtrHashValueTypeHashNodePtrHashIteratorIsolate, PairJSDispatchHandleStrongAliasConst,
    PairMapTaggedConst, PairMemoryChunk, PairModuleHandleConst, PairMutablePagePtrHashValueTypeHashNodePtrHashIterator,
    PairMutablePagePtrHashValueTypeHashNodePtrHashIterator_2, PairNativeModulePtrHashValueTypeHashNodePtrHashIterator,
    PairNodePtrConst, PairOpIndexHashValueTypeHashNodePtrHashIterator_2,
    PairPropertyAccessTargetHashValueTypeHashNodePtrHashIterator, PairRpoNumberConst, PairSharedFunctionInfoTagged,
    PairSourceTextModuleTaggedHashNodePtrHashIterator, PairStackEntryWrapperCacheKey,
    PairStringBasicStringConstInstanceType, PairStringHandleCell, PairStringHandleConst,
    PairStringHandleHashNodePtrHashIterator, PairThreadIdHashValueTypeHashNodePtrHashIterator,
    PairU32ConstCharacterRange, PairU32HashValueTypeHashNodePtrHashIterator_2,
    PairU32HashValueTypeHashNodePtrHashIterator_4, PairU32HashValueTypeHashNodePtrHashIterator_5,
    PairU32HashValueTypeHashNodePtrHashIterator_7, PairU32HashValueTypeHashNodePtrHashIterator_8,
    PairU32HashValueTypeHashNodePtrHashIterator_9, PairUsizeConstContext,
    PairUsizeHashValueTypeHashNodePtrHashIterator_3, PairUsizeHashValueTypeHashNodePtrHashIterator_6,
    PairUsizeHashValueTypeHashNodePtrHashIterator_9, PairValueNodePtrTupleConst, PairVoidPtrConstBackingStore,
    PairVoidPtrHashValueTypeHashNodePtrHashIterator, PairVoidPtrHashValueTypeHashNodePtrHashIterator_2,
    PairWasmCodePtrConst, PairWasmCodePtrHashValueTypeHashNodePtrHashIterator,
    PairWasmMemoryAddressHashValueTypeHashNodePtrHashIterator, __exception_guard_noexceptions, __make_exception_guard,
    __try_key_extraction_emplace_unique_closure_6, pair, piecewise_construct_t, swap_ref,
};
use crate::lib::vector::VectorU32Allocator;
use crate::opaque::{
    HashValueTypeBackingStore, HashValueTypeCharacterRange, HashValueTypeContext, HashValueTypeGapJumpRecordRecord,
    HashValueTypeI32FlatHashSet, HashValueTypeI32I32, HashValueTypeI32SmallVector, HashValueTypeInstanceType,
    HashValueTypeJSObjectFieldStats, HashValueTypeMap, HashValueTypeModuleTypeIndex, HashValueTypeNodePtrI32,
    HashValueTypeNodePtrIsize, HashValueTypeNodePtrValueNode, HashValueTypeNodePtrZoneVector,
    HashValueTypeObjectString, HashValueTypeOpIndex, HashValueTypeStackFrame, HashValueTypeU32, HashValueTypeU8,
    HashValueTypeUnorderedStringSet, HashValueTypeUsizeHeapObject, HashValueTypeV8DebuggerBarrier,
    HashValueTypeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
    HashValueTypeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, JSDispatchHandleAliasTag, __hash_value_type,
};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::thread_id::ThreadId;
use crate::src::base::unique_array::UniqueArray;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::signature::Signature;
use crate::src::compiler::access_info::PropertyAccessInfo;
use crate::src::compiler::backend::instruction::{Constant, RpoNumber};
use crate::src::compiler::compilation_dependencies::{
    CompilationDependency, CompilationDependencyEqual, CompilationDependencyHash,
};
use crate::src::compiler::escape_analysis::{VariableTrackerState, VirtualObject};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::js_heap_broker::PropertyAccessTarget;
use crate::src::compiler::node::Node;
use crate::src::compiler::processed_feedback::ProcessedFeedback;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::Operation;
use crate::src::compiler::turboshaft::snapshot_table::SnapshotTableKeyKeyDataOpIndex_2;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::{BaseData, WasmMemoryAddress};
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
use crate::src::copies::lib::memory::{
    __construct_at_i32___hash_value_type___hash_node_allocator_ref,
    __construct_at_string___hash_value_type___hash_node_allocator_ref,
    __construct_at_string_handle_hash_value_type_hash_node_zone_allocator_ref,
    __construct_at_u32___hash_node_allocator_ref,
};
use crate::src::copies::lib::unordered_map::{swap, swap_unordered_map_equal};
use crate::src::copies::lib::utility::{
    __try_key_extraction_builtin_builtin, __try_key_extraction_builtin_builtin_ref, __try_key_extraction_i32_i32,
    __try_key_extraction_i32_piecewise_construct_t, __try_key_extraction_native_module, __try_key_extraction_u32,
    __try_key_extraction_usize_emplace_unique_closure, __try_key_extraction_usize_usize_ref_tuple,
    __try_key_extraction_usize_usize_tuple, __try_key_extraction_void, __try_key_extraction_wasm_code,
};
use crate::src::execution::isolate::{Isolate, PerIsolateThreadData};
use crate::src::handles::handles::{DirectHandle, Handle, HandleByteArrayFixedUInt16Array};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger::CachedStackFrameKey;
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
use crate::src::inspector::v8_stack_trace_impl::StackFrame;
use crate::src::logging::log::EnumerateCompiledFunctionsClosure;
use crate::src::maglev::maglev_ir::{InlinedAllocation, ValueNode};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::map::Map;
use crate::src::objects::module::Module;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedJSPrototype, TaggedObject};
use crate::src::profiler::cpu_profiler::CpuProfiler;
use crate::src::profiler::heap_snapshot_generator::NativeContextTagInfo;
use crate::src::profiler::profile_generator::{CodeEntry, CodeEntryAndPosition};
use crate::src::regexp::regexp_bytecodes::Bytecode;
use crate::src::snapshot::sort_builtins::CallProbability;
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};
use crate::src::wasm::wasm_engine::WeakScriptHandle;
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
use crate::src::wasm::wasm_stack_wrapper_cache::StackEntryWrapperCacheKey;
use crate::src::zone::zone_allocator::{
    ZoneAllocator, ZoneAllocatorFunctionSig, ZoneAllocatorString, ZoneAllocatorValueNodePtrTupleHashValueTypeHashNode,
};
use crate::src::zone::zone_containers::{ZoneUnorderedSetInlinedAllocation, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetI32Allocator;

impl __hash_node<HashValueTypeI32SmallVector, PairI32ConstI32SmallVector> {
    #[inline]
    pub unsafe fn construct_i32_small_vector(
        this: *mut Self,
        __hash: usize,
        __na: AllocatorI32HashValueTypeHashNodeI32,
        __args: piecewise_construct_t,
        __args_4: tuple<*const i32>,
        __args_5: tuple_5,
    ) {
        *(this as *mut HashNodeBaseI32HashValueTypeHashNodePtr_8) =
            HashNodeBaseI32HashValueTypeHashNodePtr_8::with_next(std::ptr::null_mut::<
                HashNodeBaseI32HashValueTypeHashNodePtr_8,
            >());
        (*this).__hash = __hash;
        allocator_traits::<AllocatorI32HashValueTypeHashNodeI32>::construct_allocator_ref_tuple_pair_2::<
            i32,
            SmallVector<i32, 32>,
        >(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node<HashValueTypeInstanceType, PairStringBasicStringConstInstanceType> {
    #[inline]
    pub unsafe fn construct_instance_type(
        this: *mut Self,
        __hash: usize,
        __na: AllocatorStringHashValueTypeHashNodeInstanceType,
        __args: piecewise_construct_t,
        __args_4: tuple<*mut basic_string<i8>>,
        __args_5: tuple_5,
    ) {
        *(this as *mut HashNodeBaseString_16) =
            HashNodeBaseString_16::with_next(std::ptr::null_mut::<HashNodeBaseString_16>());
        (*this).__hash = __hash;
        allocator_traits::<AllocatorStringHashValueTypeHashNodeInstanceType>::construct_string___hash_value_type___hash_node_allocator(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node<HashValueTypeObjectString, PairStringHandleConst> {
    #[inline]
    pub unsafe fn construct_object(
        this: *mut Self,
        __hash: usize,
        __na: *mut ZoneAllocatorString,
        __args: PairStringHandleCell,
    ) {
        *(this as *mut HashNodeBaseString_18) =
            HashNodeBaseString_18::with_next(std::ptr::null_mut::<HashNodeBaseString_18>());
        (*this).__hash = __hash;
        allocator_traits::<ZoneAllocatorString>::construct_string(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node<u32, u32> {
    #[inline]
    pub unsafe fn construct_void(this: *mut Self, __hash: usize, __na: AllocatorU32HashNode, __args: i32) {
        *(this as *mut HashNodeBaseU32HashNodePtr) =
            HashNodeBaseU32HashNodePtr::with_next(std::ptr::null_mut::<HashNodeBaseU32HashNodePtr>());
        (*this).__hash = __hash;
        allocator_traits::<AllocatorU32HashNode>::construct_u32(__na, Self::__get_value(this), __args);
    }
}

impl __bucket_list_deallocator<allocator<*mut HashNodeBaseI32HashNodePtr>> {
    #[inline]
    pub unsafe fn with_a(__a: allocator<*mut HashNodeBaseI32HashNodePtr>, __size: usize) -> Self {
        Self { __size, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const allocator<*mut HashNodeBaseI32HashNodePtr> {
        &raw const (*this).__size as *const allocator<*mut HashNodeBaseI32HashNodePtr>
    }
}

impl BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<*mut HashNodeBaseValueNode>> {
    #[inline]
    pub unsafe fn __alloc_const(this: *const Self) -> *const ZoneAllocator<*mut HashNodeBaseValueNode> {
        &raw const (*this).__alloc
    }
}

impl __hash_node_destructor<allocator<HashNodeI32Map>> {
    #[inline]
    pub unsafe fn call_i32(this: *mut Self, __p: *mut HashNodeI32Map) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<HashNodeI32Map>>::destroy_i32_pair(
                *(*this).__na,
                HashNodeI32Map::__get_value(__p),
            );
            __destroy_at::<HashNodeI32Map, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::<allocator<HashNodeI32Map>>::deallocate::<HashNodeI32Map>((*this).__na, __p, 1);
        }
    }
}

impl __hash_node_destructor<allocator<HashNodeCallProbabilities>> {
    #[inline]
    pub unsafe fn call_builtin(this: *mut Self, __p: *mut HashNodeCallProbabilities) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<HashNodeCallProbabilities>>::destroy_builtin(
                *(*this).__na,
                HashNodeCallProbabilities::__get_value(__p),
            );
            __destroy_at::<HashNodeCallProbabilities, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::<allocator<HashNodeCallProbabilities>>::deallocate::<HashNodeCallProbabilities>(
                (*this).__na,
                __p,
                1,
            );
        }
    }
}

impl __hash_node_destructor<allocator<HashNodeString>> {
    #[inline]
    pub unsafe fn call_instance_type(this: *mut Self, __p: *mut HashNodeString) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<HashNodeString>>::destroy_instance_type(
                *(*this).__na,
                HashNodeString::__get_value(__p),
            );
            __destroy_at::<HashNodeString, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::<allocator<HashNodeString>>::deallocate::<HashNodeString>((*this).__na, __p, 1);
        }
    }
}

impl __hash_node_destructor<AllocatorEphemeronHashTable> {
    #[inline]
    pub unsafe fn call_ephemeron_hash_table(
        this: *mut Self,
        __p: *mut __hash_node<HashValueTypeI32FlatHashSet, PairEphemeronHashTableTaggedConst>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<AllocatorEphemeronHashTable>::destroy_ephemeron_hash_table(
                *(*this).__na,
                __hash_node::<HashValueTypeI32FlatHashSet, PairEphemeronHashTableTaggedConst>::__get_value(__p),
            );
            __destroy_at::<__hash_node<HashValueTypeI32FlatHashSet, PairEphemeronHashTableTaggedConst>, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::<AllocatorEphemeronHashTable>::deallocate::<
                __hash_node<HashValueTypeI32FlatHashSet, PairEphemeronHashTableTaggedConst>,
            >((*this).__na, __p, 1);
        }
    }
}

impl __hash_node_destructor<allocator<HashNodeWeakScriptHandle>> {
    #[inline]
    pub unsafe fn call_native_module(this: *mut Self, __p: *mut HashNodeWeakScriptHandle) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<HashNodeWeakScriptHandle>>::destroy_pair::<*mut NativeModule, WeakScriptHandle>(
                *(*this).__na,
                HashNodeWeakScriptHandle::__get_value(__p),
            );
            __destroy_at::<HashNodeWeakScriptHandle, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::<allocator<HashNodeWeakScriptHandle>>::deallocate::<HashNodeWeakScriptHandle>(
                (*this).__na,
                __p,
                1,
            );
        }
    }
}

impl HashTableNodePtrValueNode {
    #[inline]
    pub unsafe fn __copy_construct_with_own_iter(
        this: *mut Self,
        mut __other_iter: *mut HashNodeBaseValueNode,
        mut __own_iter: *mut HashNodeBaseValueNode,
        mut __current_chash: usize,
    ) {
        let bucket_count = Self::bucket_count(this);
        while !__other_iter.is_null() {
            {
                rt::scoped!(
                    UniquePtrValueNodePtrTupleHashValueTypeHashNode,
                    new_node = Self::__construct_node_hash_2(
                        this,
                        HashNodeBaseValueNode::__hash(__other_iter),
                        __hash_node::<HashValueTypeNodePtrValueNode, PairValueNodePtrTupleConst>::__get_value(
                            HashNodeBaseValueNode::__upcast(__other_iter)
                        )
                    )
                );
                let new_chash = __constrain_hash_2(
                    HashNodeBaseValueNode::__hash(UniquePtrValueNodePtrTupleHashValueTypeHashNode::arrow(
                        &raw const new_node,
                    ) as *const HashNodeBaseValueNode),
                    bucket_count,
                );
                if new_chash != __current_chash {
                    *UniquePtrTuple::index(&raw const (*this).__bucket_list, new_chash) = __own_iter;
                    __current_chash = new_chash;
                }
                (*__own_iter).__next = UniquePtrValueNodePtrTupleHashValueTypeHashNode::release(&raw mut new_node)
                    as *mut HashNodeBaseValueNode;
                __own_iter = (*__own_iter).__next;
            }
            __other_iter = (*__other_iter).__next;
        }
    }

    #[inline]
    pub unsafe fn __copy_construct(this: *mut Self, mut __other_iter: *mut HashNodeBaseValueNode) {
        let mut own_iter = HashNodeBaseValueNode::__ptr(&raw mut (*this).__first_node);
        // If copying a node throws, the nodes that have already been constructed and linked into the
        // list have to be deallocated. When this is called from the copy constructor the enclosing
        // __hash_table is not fully constructed yet, so its destructor would not run to release them.
        // This is also reached from operator= when assigning into an empty table; there the table
        // stays alive, so we must leave it in a valid empty state: besides releasing the nodes we
        // clear the bucket pointers, which were made to point into the now-deallocated node list.
        let mut guard = rt::room!(__exception_guard_noexceptions<HashTableCopyConstructClosureValueNode>);
        __make_exception_guard::<
            __exception_guard_noexceptions<HashTableCopyConstructClosureValueNode>,
            HashTableCopyConstructClosureValueNode,
        >(&raw mut guard, HashTableCopyConstructClosureValueNode { this_: this, _of: std::marker::PhantomData });
        {
            rt::scoped!(
                UniquePtrValueNodePtrTupleHashValueTypeHashNode,
                new_node = Self::__construct_node_hash_2(
                    this,
                    HashNodeBaseValueNode::__hash(__other_iter),
                    __hash_node::<HashValueTypeNodePtrValueNode, PairValueNodePtrTupleConst>::__get_value(
                        HashNodeBaseValueNode::__upcast(__other_iter)
                    )
                )
            );
            (*own_iter).__next = UniquePtrValueNodePtrTupleHashValueTypeHashNode::release(&raw mut new_node)
                as *mut HashNodeBaseValueNode;
        }
        let current_chash =
            __constrain_hash_2(HashNodeBaseValueNode::__hash((*own_iter).__next), Self::bucket_count(this));
        *UniquePtrTuple::index(&raw const (*this).__bucket_list, current_chash) = own_iter;
        __other_iter = (*__other_iter).__next;
        own_iter = (*own_iter).__next;
        Self::__copy_construct_with_own_iter(this, __other_iter, own_iter, current_chash);
        __exception_guard_noexceptions::<HashTableCopyConstructClosureValueNode>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn max_load_factor_const(this: *const Self) -> f32 { (*this).__max_load_factor }

    #[inline]
    pub unsafe fn __assign_value(
        this: *mut Self,
        __lhs: *mut PairValueNodePtrTupleConst,
        __rhs: *mut PairValueNodePtrTupleConst,
    ) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        tuple_2::<*mut ValueNode, i32>::assign(&raw mut (*__lhs).first, &raw const (*__rhs).first);
        (*__lhs).second = (*__rhs).second;
    }

    pub unsafe fn construct_copy(this: *mut Self, __other: *const Self) {
        (*this).__bucket_list = UniquePtrTuple::with_mutrtcvoid(std::ptr::null_mut::<rt::c_void>(), &mut BucketListDeallocatorHashNodePtrHashNodeBasePtr::<ZoneAllocator<*mut HashNodeBaseValueNode>>::new(allocator_traits::<ZoneAllocator<*mut HashNodeBaseValueNode>>::select_on_container_copy_construction(*BucketListDeallocatorHashNodePtrHashNodeBasePtr::<ZoneAllocator<*mut HashNodeBaseValueNode>>::__alloc_const(UniquePtrTuple::get_deleter_const(&raw const (*__other).__bucket_list))), 0));
        (*this).__first_node = HashNodeBaseValueNode::new();
        (*this).__node_alloc = allocator_traits::<ZoneAllocatorValueNodePtrTupleHashValueTypeHashNode>::select_on_container_copy_construction(*Self::__node_alloc_const(__other));
        (*this).__size = 0;
        _ = *Self::hash_function_const(__other);
        (*this).__max_load_factor = (*__other).__max_load_factor;
        if Self::size_const(__other) == 0 {
            return;
        }
        let bucket_list_del = UniquePtrTuple::get_deleter(&raw mut (*this).__bucket_list);
        let bucket_count = Self::bucket_count(__other);
        UniquePtrTuple::reset_with_ptr_hash_node_ptr___hash_node_base_ptr_ptr(
            &raw mut (*this).__bucket_list,
            allocator_traits::<ZoneAllocator<*mut HashNodeBaseValueNode>>::allocate::<*mut HashNodeBaseValueNode>(
                BucketListDeallocatorHashNodePtrHashNodeBasePtr::<ZoneAllocator<*mut HashNodeBaseValueNode>>::__alloc(
                    bucket_list_del,
                ),
                bucket_count,
            ),
        );
        *BucketListDeallocatorHashNodePtrHashNodeBasePtr::<ZoneAllocator<*mut HashNodeBaseValueNode>>::size(
            bucket_list_del,
        ) = bucket_count;
        fill_n_hash_node_ptr___hash_node_base_ptr_ptr::<HashValueTypeNodePtrValueNode, PairValueNodePtrTupleConst>(
            UniquePtrTuple::get_2(&raw const (*this).__bucket_list),
            bucket_count,
            &std::ptr::null_mut::<rt::c_void>(),
        );
        Self::__copy_construct(this, (*__other).__first_node.__next);
        (*this).__size = Self::size_const(__other);
    }

    pub unsafe fn construct_move(this: *mut Self, __u: *mut Self) {
        (*this).__bucket_list = UniquePtrTuple::new_move(&raw mut (*__u).__bucket_list);
        (*this).__first_node = (*__u).__first_node;
        (*this).__node_alloc = (*__u).__node_alloc;
        (*this).__size = (*__u).__size;
        (*this).__max_load_factor = (*__u).__max_load_factor;
        if *Self::size(this) > 0 {
            *UniquePtrTuple::index(
                &raw const (*this).__bucket_list,
                __constrain_hash_2(
                    HashNodeBaseValueNode::__hash((*this).__first_node.__next),
                    Self::bucket_count(this),
                ),
            ) = HashNodeBaseValueNode::__ptr(&raw mut (*this).__first_node);
            (*__u).__first_node.__next = std::ptr::null_mut::<HashNodeBaseValueNode>();
            *Self::size(__u) = 0;
        }
    }

    pub unsafe fn assign(this: *mut Self, __other: *const Self) -> *mut Self {
        if this as *const Self == __other {
            return this;
        }
        UnorderedMapHasherI32ValueNode::assign(Self::hash_function(this), Self::hash_function_const(__other));
        UnorderedMapEqualI32ValueNode::assign(Self::key_eq(this), Self::key_eq_const(__other));
        *Self::max_load_factor(this) = Self::max_load_factor_const(__other);
        if Self::size_const(__other) == 0 {
            Self::clear(this);
            return this;
        }
        let bucket_count = Self::bucket_count(__other);
        if bucket_count != Self::bucket_count(this) {
            let bucket_list_del = UniquePtrTuple::get_deleter(&raw mut (*this).__bucket_list);
            UniquePtrTuple::reset_with_ptr_hash_node_ptr___hash_node_base_ptr_ptr(&raw mut (*this).__bucket_list, allocator_traits::<ZoneAllocator<*mut HashNodeBaseValueNode>>::allocate::<*mut HashNodeBaseValueNode>(BucketListDeallocatorHashNodePtrHashNodeBasePtr::<ZoneAllocator<*mut HashNodeBaseValueNode>>::__alloc(bucket_list_del), bucket_count));
            *BucketListDeallocatorHashNodePtrHashNodeBasePtr::<ZoneAllocator<*mut HashNodeBaseValueNode>>::size(
                bucket_list_del,
            ) = bucket_count;
        }
        fill_n_hash_node_ptr___hash_node_base_ptr_ptr::<HashValueTypeNodePtrValueNode, PairValueNodePtrTupleConst>(
            UniquePtrTuple::get_2(&raw const (*this).__bucket_list),
            bucket_count,
            &std::ptr::null_mut::<rt::c_void>(),
        );
        if (*this).__first_node.__next.is_null() {
            Self::__copy_construct(this, (*__other).__first_node.__next);
            (*this).__size = Self::size_const(__other);
            return this;
        }
        let mut other_iter = (*__other).__first_node.__next;
        let mut own_iter = HashNodeBaseValueNode::__ptr(&raw mut (*this).__first_node);
        let next = HashNodeBaseValueNode::__upcast((*own_iter).__next);
        Self::__assign_value(
            this,
            __hash_node::<HashValueTypeNodePtrValueNode, PairValueNodePtrTupleConst>::__get_value(next),
            __hash_node::<HashValueTypeNodePtrValueNode, PairValueNodePtrTupleConst>::__get_value(
                HashNodeBaseValueNode::__upcast(other_iter),
            ),
        );
        (*next).__hash = HashNodeBaseValueNode::__hash(other_iter);
        let mut current_chash = __constrain_hash_2(HashNodeBaseValueNode::__hash((*own_iter).__next), bucket_count);
        *UniquePtrTuple::index(&raw const (*this).__bucket_list, current_chash) = own_iter;
        other_iter = (*other_iter).__next;
        own_iter = (*own_iter).__next;
        // Go through the nodes of the incoming hash table and copy then into the destination hash table, reusing as many
        // existing nodes as posssible in the destination.
        while !other_iter.is_null() && !(*own_iter).__next.is_null() {
            let next_2 = HashNodeBaseValueNode::__upcast((*own_iter).__next);
            Self::__assign_value(
                this,
                __hash_node::<HashValueTypeNodePtrValueNode, PairValueNodePtrTupleConst>::__get_value(next_2),
                __hash_node::<HashValueTypeNodePtrValueNode, PairValueNodePtrTupleConst>::__get_value(
                    HashNodeBaseValueNode::__upcast(other_iter),
                ),
            );
            (*next_2).__hash = HashNodeBaseValueNode::__hash(other_iter);
            let new_chash = __constrain_hash_2((*next_2).__hash, bucket_count);
            if new_chash != current_chash {
                *UniquePtrTuple::index(&raw const (*this).__bucket_list, new_chash) = own_iter;
                current_chash = new_chash;
            }
            other_iter = (*other_iter).__next;
            own_iter = (*own_iter).__next;
        }
        // At this point we either have consumed the whole incoming hash table, or we don't have any more nodes to reuse in
        // the destination. Either continue with constructing new nodes, or deallocate the left over nodes.
        if !(*own_iter).__next.is_null() {
            (*own_iter).__next = std::ptr::null_mut::<HashNodeBaseValueNode>();
        } else {
            Self::__copy_construct_with_own_iter(this, other_iter, own_iter, current_chash);
        }
        (*this).__size = Self::size_const(__other);
        this
    }

    pub unsafe fn find_value_node(this: *mut Self, __k: *const tuple_2<*mut ValueNode, i32>) -> HashIteratorValueNode {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_value_node(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrTuple::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseValueNode::__hash(nd) == hash
                        || __constrain_hash_2(HashNodeBaseValueNode::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseValueNode::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_value_node(
                            __hash_node::<HashValueTypeNodePtrValueNode, PairValueNodePtrTupleConst>::__get_value(
                                HashNodeBaseValueNode::__upcast(nd),
                            ),
                            __k,
                        )
                    {
                        return HashIteratorValueNode::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableI32I32Allocator {
    #[inline]
    pub unsafe fn __node_alloc_const(this: *const Self) -> *const AllocatorI32HashNode {
        &raw const (*this).__bucket_list as *const AllocatorI32HashNode
    }

    #[inline]
    pub unsafe fn __emplace_unique_builtin_builtin(
        this: *mut Self,
        __args: *const Builtin,
    ) -> pair<HashIteratorI32HashNodePtr, bool> {
        __try_key_extraction_builtin_builtin(
            HashTableEmplaceUniqueClosureBuiltinBuiltin { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureBuiltinBuiltin_2 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_builtin_builtin_ref(
        this: *mut Self,
        __args: *mut Builtin,
    ) -> pair<HashIteratorI32HashNodePtr, bool> {
        __try_key_extraction_builtin_builtin_ref(
            HashTableEmplaceUniqueClosureBuiltinBuiltinRef { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureBuiltinBuiltinRef_2 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }

    pub unsafe fn construct_copy(this: *mut Self, __other: *const Self) {
        (*this).__bucket_list = UniquePtrI32HashNodePtrHashNodeBasePtrArray::with_mutrtcvoid(
            std::ptr::null_mut::<rt::c_void>(),
            &mut __bucket_list_deallocator::<allocator<*mut HashNodeBaseI32HashNodePtr>>::with_a(
                allocator_traits::<allocator<*mut HashNodeBaseI32HashNodePtr>>::select_on_container_copy_construction(
                    *__bucket_list_deallocator::<allocator<*mut HashNodeBaseI32HashNodePtr>>::__alloc_const(
                        UniquePtrI32HashNodePtrHashNodeBasePtrArray::get_deleter_const(
                            &raw const (*__other).__bucket_list,
                        ),
                    ),
                ),
                0,
            ),
        );
        (*this).__first_node = HashNodeBaseI32HashNodePtr::new();
        _ = allocator_traits::<AllocatorI32HashNode>::select_on_container_copy_construction(*Self::__node_alloc_const(
            __other,
        ));
        (*this).__size = 0;
        _ = *Self::hash_function_const(__other);
        (*this).__max_load_factor = (*__other).__max_load_factor;
        if Self::size_const(__other) == 0 {
            return;
        }
        let bucket_list_del = UniquePtrI32HashNodePtrHashNodeBasePtrArray::get_deleter(&raw mut (*this).__bucket_list);
        let bucket_count = Self::bucket_count(__other);
        UniquePtrI32HashNodePtrHashNodeBasePtrArray::reset_with_ptr(
            &raw mut (*this).__bucket_list,
            allocator_traits::<allocator<*mut HashNodeBaseI32HashNodePtr>>::allocate::<*mut HashNodeBaseI32HashNodePtr>(
                __bucket_list_deallocator::<allocator<*mut HashNodeBaseI32HashNodePtr>>::__alloc(bucket_list_del),
                bucket_count,
            ),
        );
        *__bucket_list_deallocator::<allocator<*mut HashNodeBaseI32HashNodePtr>>::size(bucket_list_del) = bucket_count;
        fill_n_hash_node_ptr___hash_node_base_ptr_ptr::<Builtin, Builtin>(
            UniquePtrI32HashNodePtrHashNodeBasePtrArray::get_2(&raw const (*this).__bucket_list),
            bucket_count,
            &std::ptr::null_mut::<rt::c_void>(),
        );
        Self::__copy_construct(this, (*__other).__first_node.__next);
        (*this).__size = Self::size_const(__other);
    }

    pub unsafe fn __move_assign_builtin(this: *mut Self, __u: *mut Self, p2: integral_constant<bool>) {
        Self::clear_2(this);
        UniquePtrI32HashNodePtrHashNodeBasePtrArray::reset_with_ptr(
            &raw mut (*this).__bucket_list,
            UniquePtrI32HashNodePtrHashNodeBasePtrArray::release(&raw mut (*__u).__bucket_list),
        );
        *__bucket_list_deallocator::<allocator<*mut HashNodeBaseI32HashNodePtr>>::size(
            UniquePtrI32HashNodePtrHashNodeBasePtrArray::get_deleter(&raw mut (*this).__bucket_list),
        ) = *__bucket_list_deallocator::<allocator<*mut HashNodeBaseI32HashNodePtr>>::size(
            UniquePtrI32HashNodePtrHashNodeBasePtrArray::get_deleter(&raw mut (*__u).__bucket_list),
        );
        *__bucket_list_deallocator::<allocator<*mut HashNodeBaseI32HashNodePtr>>::size(
            UniquePtrI32HashNodePtrHashNodeBasePtrArray::get_deleter(&raw mut (*__u).__bucket_list),
        ) = 0;
        Self::__move_assign_alloc(this, __u);
        *Self::size(this) = *Self::size(__u);
        hash::<i32>::assign_move_builtin(Self::hash_function(this), *Self::hash_function(__u));
        *Self::max_load_factor(this) = *Self::max_load_factor(__u);
        equal_to::<i32>::assign_move(Self::key_eq(this), *Self::key_eq(__u));
        (*this).__first_node.__next = (*__u).__first_node.__next;
        if *Self::size(this) > 0 {
            *UniquePtrI32HashNodePtrHashNodeBasePtrArray::index(
                &raw const (*this).__bucket_list,
                __constrain_hash_2(
                    HashNodeBaseI32HashNodePtr::__hash((*this).__first_node.__next),
                    Self::bucket_count(this),
                ),
            ) = HashNodeBaseI32HashNodePtr::__ptr(&raw mut (*this).__first_node);
            (*__u).__first_node.__next = std::ptr::null_mut::<HashNodeBaseI32HashNodePtr>();
            *Self::size(__u) = 0;
        }
    }

    pub unsafe fn find_i32_i32(this: *mut Self, __k: *const i32) -> HashIteratorI32HashNodePtr {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*(Self::hash_function(this) as *const __hash_impl<i32>)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrI32HashNodePtrHashNodeBasePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseI32HashNodePtr::__hash(nd) == hash
                        || __constrain_hash_2(HashNodeBaseI32HashNodePtr::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseI32HashNodePtr::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_5(
                            *__hash_node::<i32, i32>::__get_value(HashNodeBaseI32HashNodePtr::__upcast(nd)),
                            *__k,
                        )
                    {
                        return HashIteratorI32HashNodePtr::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn find_const_i32_i32(this: *const Self, __k: *const i32) -> HashConstIteratorI32HashNodePtr {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash = (*(Self::hash_function_const(this) as *const __hash_impl<i32>)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrI32HashNodePtrHashNodeBasePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == HashNodeBaseI32HashNodePtr::__hash(nd)
                        || __constrain_hash_2(HashNodeBaseI32HashNodePtr::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseI32HashNodePtr::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call_5(
                            *__hash_node::<i32, i32>::__get_value(HashNodeBaseI32HashNodePtr::__upcast(nd)),
                            *__k,
                        )
                    {
                        return HashConstIteratorI32HashNodePtr::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_const(this)
    }

    pub unsafe fn find_const_builtin_builtin(
        this: *const Self,
        __k: *const Builtin,
    ) -> HashConstIteratorI32HashNodePtr {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash = (*(Self::hash_function_const(this) as *const __hash_impl_2<Builtin>)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrI32HashNodePtrHashNodeBasePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == HashNodeBaseI32HashNodePtr::__hash(nd)
                        || __constrain_hash_2(HashNodeBaseI32HashNodePtr::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseI32HashNodePtr::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call_5(
                            *__hash_node::<i32, i32>::__get_value(HashNodeBaseI32HashNodePtr::__upcast(nd)),
                            *__k,
                        )
                    {
                        return HashConstIteratorI32HashNodePtr::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_const(this)
    }

    #[inline]
    pub unsafe fn __count_unique_builtin_builtin(this: *const Self, __k: *const Builtin) -> usize {
        ne_hash_const_iterator::<Builtin, Builtin>(Self::find_const_builtin_builtin(this, __k), Self::end_const(this))
            as usize
    }
}

impl HashTableDebugSideTable {
    #[inline]
    pub unsafe fn __emplace_unique_wasm_code(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple<*const *const WasmCode>,
        __args_3: *mut tuple_5,
    ) -> PairWasmCodePtrHashValueTypeHashNodePtrHashIterator {
        __try_key_extraction_wasm_code(
            HashTableEmplaceUniqueClosureWasmCodePtrTuple { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureWasmCodePtrTuple_2 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    /// Prepare the container for an insertion of the value __value with the hash
    /// __hash. This does a lookup into the container to see if __value is already
    /// present, and performs a rehash if necessary. Returns a pointer to the
    /// existing element if it exists, otherwise nullptr.
    ///
    /// Note that this function does forward exceptions if key_eq() throws, and never
    /// mutates __value or actually inserts into the map.
    pub unsafe fn __node_insert_unique_prepare_debug_side_table(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<*const WasmCode, UniquePtrDebugSideTable>,
    ) -> *mut __hash_node_base<*mut HashNodeDebugSideTable> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayWasmCode::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeDebugSideTable>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeDebugSideTable>::__hash(ndptr), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeDebugSideTable>::__hash(ndptr) == __hash
                        && (*Self::key_eq(this)).call_debug_side_table(
                            *HashNodeDebugSideTable::__get_value(
                                __hash_node_base::<*mut HashNodeDebugSideTable>::__upcast(ndptr),
                            ),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size(this)).wrapping_add(1) as f32 / *Self::max_load_factor(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeDebugSideTable>>()
    }

    pub unsafe fn __node_insert_unique_debug_side_table(
        this: *mut Self,
        __nd: *mut HashNodeDebugSideTable,
    ) -> PairWasmCodePtrHashValueTypeHashNodePtrHashIterator {
        (*__nd).__hash = (*Self::hash_function(this)).call(*HashNodeDebugSideTable::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare_debug_side_table(
            this,
            __hash_node_base::<*mut HashNodeDebugSideTable>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeDebugSideTable>,
            ),
            HashNodeDebugSideTable::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeDebugSideTable>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeDebugSideTable>,
            );
            inserted = true;
        }
        PairWasmCodePtrHashValueTypeHashNodePtrHashIterator::with_u1(
            __hash_iterator::<*mut HashNodeDebugSideTable>::with_node(existing_node),
            inserted,
        )
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: *mut *mut WasmCode,
        __args_2: *mut UniquePtrDebugSideTable,
    ) -> UniquePtrWasmCodePtrHashValueTypeHashNodeDebugSideTable {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrWasmCodePtrHashValueTypeHashNodeDebugSideTable::with_p_move(
            allocator_traits::<allocator<HashNodeDebugSideTable>>::allocate::<HashNodeDebugSideTable>(na, 1),
            __hash_node_destructor::<allocator<HashNodeDebugSideTable>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_2::<
            __hash_value_type<*const WasmCode, UniquePtrDebugSideTable>,
            *const WasmCode,
            UniquePtrDebugSideTable,
            *mut WasmCode,
            *mut UniquePtrDebugSideTable,
            *mut *mut WasmCode,
            UniquePtrDebugSideTable,
        >(
            UniquePtrWasmCodePtrHashValueTypeHashNodeDebugSideTable::deref(&raw const h),
            /* hash = */ 0,
            *na,
            *__args,
            __args_2,
        );
        (*UniquePtrWasmCodePtrHashValueTypeHashNodeDebugSideTable::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrWasmCodePtrHashValueTypeHashNodeDebugSideTable::arrow(&raw const h)).__hash =
            (*Self::hash_function(this)).call(*HashNodeDebugSideTable::__get_value(
                UniquePtrWasmCodePtrHashValueTypeHashNodeDebugSideTable::arrow(&raw const h),
            ));
        core::mem::forget(_h);
        h
    }
}

impl HashTableUsizeVoid {
    #[inline]
    pub unsafe fn __emplace_unique_void(
        this: *mut Self,
        __args: *mut pair<*const rt::c_void, usize>,
    ) -> PairVoidPtrHashValueTypeHashNodePtrHashIterator_2 {
        __try_key_extraction_void(
            HashTableEmplaceUniqueClosureVoidPtrHashValueTypeUsize_2 { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureVoidPtrHashValueTypeUsize_3 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }
}

impl HashTableI32UnorderedMapUniquePtr {
    #[inline]
    pub unsafe fn __emplace_unique_i32_tuple_i32(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple<*const i32>,
        __args_3: *mut tuple_5,
    ) -> PairI32HashValueTypeHashNodePtrHashIterator_4 {
        __try_key_extraction_i32_piecewise_construct_t(
            HashTableEmplaceUniqueClosureI32TupleI32UnorderedMapUniquePtr {
                this_: this,
                _of: std::marker::PhantomData,
            },
            HashTableEmplaceUniqueClosureI32TupleI32UnorderedMapUniquePtr_2 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl HashTableUsizeI32 {
    #[inline]
    pub unsafe fn __emplace_unique_usize(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut usize,
    ) -> PairI32HashValueTypeHashNodePtrHashIterator_9 {
        __try_key_extraction_i32_i32(
            HashTableEmplaceUniqueClosureUsizeI32 { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureUsizeI32_2 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }
}

impl HashTableU32U32 {
    #[inline]
    pub unsafe fn __emplace_unique_u32_move_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple<*mut u32>,
        __args_3: *mut tuple_5,
    ) -> PairU32HashValueTypeHashNodePtrHashIterator_4 {
        __try_key_extraction_u32(
            HashTableEmplaceUniqueClosureU32MoveTupleU32 { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureU32MoveTupleU32_2 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl HashTableI8ArrayUniquePtr {
    #[inline]
    pub unsafe fn __emplace_unique_usize_tuple_usize(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple<*const usize>,
        __args_3: *mut tuple_5,
    ) -> PairUsizeHashValueTypeHashNodePtrHashIterator_3 {
        __try_key_extraction_usize_usize_tuple(
            HashTableEmplaceUniqueClosureUsizeTupleI8 { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureUsizeTupleI8_2 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_usize___hash_value_type(
        this: *mut Self,
        __args: *mut pair<usize, UniquePtrI8Array>,
    ) -> PairUsizeHashValueTypeHashNodePtrHashIterator_3 {
        __try_key_extraction_usize_emplace_unique_closure(
            HashTableEmplaceUniqueClosureUsizeHashValueTypeI8 { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureUsizeHashValueTypeI8_2 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }
}

impl HashTableContext {
    #[inline]
    pub unsafe fn __emplace_unique_usize_ref_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple<*mut usize>,
        __args_3: *mut TupleContextLocalMove,
    ) -> pair<HashIteratorUsizeHashValueTypeHashNodePtr_3, bool> {
        __try_key_extraction_usize_usize_ref_tuple(
            HashTableEmplaceUniqueClosureUsizeRefTuple { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureUsizeRefTuple_2 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __erase_unique_usize(this: *mut Self, __k: *const usize) -> usize {
        let i = Self::find_usize_2(this, __k);
        if eq::<HashValueTypeContext, PairUsizeConstContext>(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, HashConstIteratorUsizeHashValueTypeHashNodePtr_2::from___hash_node(i));
        1
    }
}

impl HashTableNativeModuleInfo {
    #[inline]
    pub unsafe fn __emplace_unique_native_module(
        this: *mut Self,
        __args: *mut pair<*mut NativeModule, UniquePtrNativeModuleInfo>,
    ) -> PairNativeModulePtrHashValueTypeHashNodePtrHashIterator {
        __try_key_extraction_native_module(
            HashTableEmplaceUniqueClosureNativeModulePtrHashValueType { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureNativeModulePtrHashValueType_2 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }
}

impl HashTableU32 {
    #[inline]
    pub unsafe fn __emplace_unique_u32_i32(
        this: *mut Self,
        __args: *mut i32,
    ) -> pair<HashIteratorU32HashNodePtr, bool> {
        __try_key_extraction_emplace_unique_closure_6::<
            HashTableEmplaceUniqueClosureU32I32,
            HashTableEmplaceUniqueClosureU32I32_2,
            i32,
            HashIteratorU32HashNodePtr,
        >(
            HashTableEmplaceUniqueClosureU32I32 { this_: this, _of: std::marker::PhantomData },
            HashTableEmplaceUniqueClosureU32I32_2 { this_: this, _of: std::marker::PhantomData },
            *__args,
        )
    }

    pub unsafe fn __node_insert_unique_prepare_u32(
        this: *mut Self,
        __hash: usize,
        __value: *mut u32,
    ) -> *mut HashNodeBaseU32HashNodePtr {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr =
                *UniquePtrU32HashNodePtrHashNodeBasePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (HashNodeBaseU32HashNodePtr::__hash(ndptr) == __hash
                        || __constrain_hash_2(HashNodeBaseU32HashNodePtr::__hash(ndptr), bc) == chash)
                {
                    if HashNodeBaseU32HashNodePtr::__hash(ndptr) == __hash
                        && (*Self::key_eq(this)).call_5(
                            *__hash_node::<u32, u32>::__get_value(HashNodeBaseU32HashNodePtr::__upcast(ndptr)),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size(this)).wrapping_add(1) as f32 / *Self::max_load_factor(this),
                ))),
            );
        }
        std::ptr::null_mut::<HashNodeBaseU32HashNodePtr>()
    }

    pub unsafe fn __node_insert_unique_u32(
        this: *mut Self,
        __nd: *mut __hash_node<u32, u32>,
    ) -> pair<HashIteratorU32HashNodePtr, bool> {
        (*__nd).__hash =
            (*(Self::hash_function(this) as *const __hash_impl<u32>)).call(*__hash_node::<u32, u32>::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare_u32(
            this,
            HashNodeBaseU32HashNodePtr::__hash(__nd as *const HashNodeBaseU32HashNodePtr),
            __hash_node::<u32, u32>::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = HashNodeBaseU32HashNodePtr::__ptr(__nd as *mut HashNodeBaseU32HashNodePtr);
            inserted = true;
        }
        pair::with_u1(HashIteratorU32HashNodePtr::with_node(existing_node), inserted)
    }

    pub unsafe fn find_const_u32_u32(this: *const Self, __k: *const u32) -> HashConstIteratorU32HashNodePtr {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash = (*(Self::hash_function_const(this) as *const __hash_impl<u32>)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrU32HashNodePtrHashNodeBasePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == HashNodeBaseU32HashNodePtr::__hash(nd)
                        || __constrain_hash_2(HashNodeBaseU32HashNodePtr::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseU32HashNodePtr::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call_5(
                            *__hash_node::<u32, u32>::__get_value(HashNodeBaseU32HashNodePtr::__upcast(nd)),
                            *__k,
                        )
                    {
                        return HashConstIteratorU32HashNodePtr::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_const(this)
    }

    pub unsafe fn __construct_node(this: *mut Self, __args: i32) -> UniquePtrU32HashNode {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrU32HashNode::with_p_move(
            allocator_traits::<AllocatorU32HashNode>::allocate::<__hash_node<u32, u32>>(na, 1),
            __hash_node_destructor::<AllocatorU32HashNode>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_u32___hash_node_allocator_ref(
            UniquePtrU32HashNode::deref(&raw const h),
            /* hash = */ 0,
            *na,
            __args,
        );
        (*UniquePtrU32HashNode::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrU32HashNode::arrow(&raw const h)).__hash = (*(Self::hash_function(this) as *const __hash_impl<u32>))
            .call(*__hash_node::<u32, u32>::__get_value(UniquePtrU32HashNode::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }
}

impl HashTableEmplaceUniqueClosureMemoryChunkPtr {
    #[inline]
    pub unsafe fn call_memory_chunk(
        this: *const Self,
        __key: *const *const MemoryChunk,
        __args2: *mut *const MemoryChunk,
    ) -> pair<HashIteratorMemoryChunk, bool> {
        let hash = (*HashTableMemoryChunk::hash_function((*this).this_)).call(*__key);
        let mut bc = HashTableMemoryChunk::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseMemoryChunk>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrMemoryChunkPtrHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseMemoryChunk::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseMemoryChunk::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseMemoryChunk::__hash(nd) == hash
                            && (*HashTableMemoryChunk::key_eq((*this).this_)).call_3(
                                *__hash_node::<*const MemoryChunk, *const MemoryChunk>::__get_value(
                                    HashNodeBaseMemoryChunk::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrMemoryChunkPtrHashNode,
                    h = HashTableMemoryChunk::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableMemoryChunk::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableMemoryChunk::max_load_factor((*this).this_)
                {
                    HashTableMemoryChunk::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableMemoryChunk::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableMemoryChunk::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableMemoryChunk::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrMemoryChunkPtrHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseMemoryChunk::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrMemoryChunkPtrHashNode::arrow(&raw const h) as *mut HashNodeBaseMemoryChunk)).__next =
                        (*pn).__next;
                    (*pn).__next = HashNodeBaseMemoryChunk::__ptr(
                        UniquePtrMemoryChunkPtrHashNode::get(&raw const h) as *mut HashNodeBaseMemoryChunk
                    );
                    // fix up __bucket_list_
                    *UniquePtrMemoryChunkPtrHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrMemoryChunkPtrHashNode::arrow(&raw const h) as *mut HashNodeBaseMemoryChunk))
                        .__next
                        .is_null()
                    {
                        *UniquePtrMemoryChunkPtrHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseMemoryChunk::__hash(
                                    (*(UniquePtrMemoryChunkPtrHashNode::arrow(&raw const h)
                                        as *mut HashNodeBaseMemoryChunk))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseMemoryChunk::__ptr(
                            UniquePtrMemoryChunkPtrHashNode::get(&raw const h) as *mut HashNodeBaseMemoryChunk
                        );
                    }
                } else {
                    (*(UniquePtrMemoryChunkPtrHashNode::arrow(&raw const h) as *mut HashNodeBaseMemoryChunk)).__next =
                        (*pn).__next;
                    (*pn).__next = UniquePtrMemoryChunkPtrHashNode::get(&raw const h) as *mut HashNodeBaseMemoryChunk;
                }
                nd = UniquePtrMemoryChunkPtrHashNode::release(&raw mut h) as *mut HashNodeBaseMemoryChunk;
                // increment size
                let p = HashTableMemoryChunk::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorMemoryChunk::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureCompilationDependency {
    #[inline]
    pub unsafe fn call_compilation_dependency(
        this: *const Self,
        __key: *const *const CompilationDependency,
        __args2: *const *const CompilationDependency,
    ) -> pair<HashIteratorCompilationDependency, bool> {
        let hash =
            CompilationDependencyHash::call(HashTableCompilationDependency::hash_function((*this).this_), *__key);
        let mut bc = HashTableCompilationDependency::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseCompilationDependency>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrCompilationDependencyPtrHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseCompilationDependency::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseCompilationDependency::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseCompilationDependency::__hash(nd) == hash
                            && CompilationDependencyEqual::call(
                                HashTableCompilationDependency::key_eq((*this).this_),
                                *__hash_node::<*const CompilationDependency, *const CompilationDependency>::__get_value(
                                    HashNodeBaseCompilationDependency::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrCompilationDependencyPtrHashNode,
                    h = HashTableCompilationDependency::__construct_node_hash((*this).this_, hash, __args2)
                );
                if (*HashTableCompilationDependency::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableCompilationDependency::max_load_factor((*this).this_)
                {
                    HashTableCompilationDependency::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableCompilationDependency::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableCompilationDependency::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableCompilationDependency::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrCompilationDependencyPtrHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseCompilationDependency::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*UniquePtrCompilationDependencyPtrHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseCompilationDependency::__ptr(
                        UniquePtrCompilationDependencyPtrHashNode::get(&raw const h)
                            as *mut HashNodeBaseCompilationDependency,
                    );
                    // fix up __bucket_list_
                    *UniquePtrCompilationDependencyPtrHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*UniquePtrCompilationDependencyPtrHashNode::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrCompilationDependencyPtrHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseCompilationDependency::__hash(
                                    (*UniquePtrCompilationDependencyPtrHashNode::arrow(&raw const h)).base.__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseCompilationDependency::__ptr(UniquePtrCompilationDependencyPtrHashNode::get(
                            &raw const h,
                        )
                            as *mut HashNodeBaseCompilationDependency);
                    }
                } else {
                    (*UniquePtrCompilationDependencyPtrHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrCompilationDependencyPtrHashNode::get(&raw const h)
                        as *mut HashNodeBaseCompilationDependency;
                }
                nd = UniquePtrCompilationDependencyPtrHashNode::release(&raw mut h)
                    as *mut HashNodeBaseCompilationDependency;
                // increment size
                let p = HashTableCompilationDependency::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorCompilationDependency::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureOperation {
    #[inline]
    pub unsafe fn call_operation(
        this: *const Self,
        __key: *const *const Operation,
        __args2: *mut *const Operation,
    ) -> pair<HashIteratorOperation, bool> {
        let hash = (*HashTableOperation::hash_function((*this).this_)).call_2::<Operation>(*__key);
        let mut bc = HashTableOperation::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseOperation>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrOperationPtrHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseOperation::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseOperation::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseOperation::__hash(nd) == hash
                            && (*HashTableOperation::key_eq((*this).this_)).call_3(
                                *__hash_node::<*const Operation, *const Operation>::__get_value(
                                    HashNodeBaseOperation::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrOperationPtrHashNode,
                    h = HashTableOperation::__construct_node_hash_move((*this).this_, hash, __args2)
                );
                if (*HashTableOperation::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableOperation::max_load_factor((*this).this_)
                {
                    HashTableOperation::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableOperation::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableOperation::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableOperation::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrOperationPtrHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseOperation::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*UniquePtrOperationPtrHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseOperation::__ptr(
                        UniquePtrOperationPtrHashNode::get(&raw const h) as *mut HashNodeBaseOperation
                    );
                    // fix up __bucket_list_
                    *UniquePtrOperationPtrHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*UniquePtrOperationPtrHashNode::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrOperationPtrHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseOperation::__hash(
                                    (*UniquePtrOperationPtrHashNode::arrow(&raw const h)).base.__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseOperation::__ptr(
                            UniquePtrOperationPtrHashNode::get(&raw const h) as *mut HashNodeBaseOperation
                        );
                    }
                } else {
                    (*UniquePtrOperationPtrHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrOperationPtrHashNode::get(&raw const h) as *mut HashNodeBaseOperation;
                }
                nd = UniquePtrOperationPtrHashNode::release(&raw mut h) as *mut HashNodeBaseOperation;
                // increment size
                let p = HashTableOperation::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorOperation::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureBuiltinBuiltin {
    #[inline]
    pub unsafe fn call_i32_2(
        this: *const Self,
        __key: *const i32,
        __args2: *const i32,
    ) -> pair<HashIteratorI32HashNodePtr, bool> {
        let hash = (*(HashTableI32I32Allocator::hash_function((*this).this_) as *const __hash_impl<i32>)).call(*__key);
        let mut bc = HashTableI32I32Allocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseI32HashNodePtr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrI32HashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseI32HashNodePtr::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseI32HashNodePtr::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseI32HashNodePtr::__hash(nd) == hash
                            && (*HashTableI32I32Allocator::key_eq((*this).this_)).call_5(
                                *__hash_node::<i32, i32>::__get_value(HashNodeBaseI32HashNodePtr::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrI32HashNode,
                    h = HashTableI32I32Allocator::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableI32I32Allocator::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32I32Allocator::max_load_factor((*this).this_)
                {
                    HashTableI32I32Allocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32I32Allocator::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32I32Allocator::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32I32Allocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrI32HashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseI32HashNodePtr::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrI32HashNode::arrow(&raw const h) as *mut HashNodeBaseI32HashNodePtr)).__next =
                        (*pn).__next;
                    (*pn).__next = HashNodeBaseI32HashNodePtr::__ptr(
                        UniquePtrI32HashNode::get(&raw const h) as *mut HashNodeBaseI32HashNodePtr
                    );
                    // fix up __bucket_list_
                    *UniquePtrI32HashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrI32HashNode::arrow(&raw const h) as *mut HashNodeBaseI32HashNodePtr))
                        .__next
                        .is_null()
                    {
                        *UniquePtrI32HashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseI32HashNodePtr::__hash(
                                    (*(UniquePtrI32HashNode::arrow(&raw const h) as *mut HashNodeBaseI32HashNodePtr))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseI32HashNodePtr::__ptr(
                            UniquePtrI32HashNode::get(&raw const h) as *mut HashNodeBaseI32HashNodePtr
                        );
                    }
                } else {
                    (*(UniquePtrI32HashNode::arrow(&raw const h) as *mut HashNodeBaseI32HashNodePtr)).__next =
                        (*pn).__next;
                    (*pn).__next = UniquePtrI32HashNode::get(&raw const h) as *mut HashNodeBaseI32HashNodePtr;
                }
                nd = UniquePtrI32HashNode::release(&raw mut h) as *mut HashNodeBaseI32HashNodePtr;
                // increment size
                let p = HashTableI32I32Allocator::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorI32HashNodePtr::with_node(nd), inserted)
    }

    #[inline]
    pub unsafe fn call_builtin(
        this: *const Self,
        __key: *const Builtin,
        __args2: *const Builtin,
    ) -> pair<HashIteratorI32HashNodePtr, bool> {
        let hash =
            (*(HashTableI32I32Allocator::hash_function((*this).this_) as *const __hash_impl_2<Builtin>)).call(*__key);
        let mut bc = HashTableI32I32Allocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseI32HashNodePtr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrI32HashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseI32HashNodePtr::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseI32HashNodePtr::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseI32HashNodePtr::__hash(nd) == hash
                            && (*HashTableI32I32Allocator::key_eq((*this).this_)).call_5(
                                *__hash_node::<i32, i32>::__get_value(HashNodeBaseI32HashNodePtr::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrI32HashNode,
                    h = HashTableI32I32Allocator::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableI32I32Allocator::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32I32Allocator::max_load_factor((*this).this_)
                {
                    HashTableI32I32Allocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32I32Allocator::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32I32Allocator::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32I32Allocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrI32HashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseI32HashNodePtr::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrI32HashNode::arrow(&raw const h) as *mut HashNodeBaseI32HashNodePtr)).__next =
                        (*pn).__next;
                    (*pn).__next = HashNodeBaseI32HashNodePtr::__ptr(
                        UniquePtrI32HashNode::get(&raw const h) as *mut HashNodeBaseI32HashNodePtr
                    );
                    // fix up __bucket_list_
                    *UniquePtrI32HashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrI32HashNode::arrow(&raw const h) as *mut HashNodeBaseI32HashNodePtr))
                        .__next
                        .is_null()
                    {
                        *UniquePtrI32HashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseI32HashNodePtr::__hash(
                                    (*(UniquePtrI32HashNode::arrow(&raw const h) as *mut HashNodeBaseI32HashNodePtr))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseI32HashNodePtr::__ptr(
                            UniquePtrI32HashNode::get(&raw const h) as *mut HashNodeBaseI32HashNodePtr
                        );
                    }
                } else {
                    (*(UniquePtrI32HashNode::arrow(&raw const h) as *mut HashNodeBaseI32HashNodePtr)).__next =
                        (*pn).__next;
                    (*pn).__next = UniquePtrI32HashNode::get(&raw const h) as *mut HashNodeBaseI32HashNodePtr;
                }
                nd = UniquePtrI32HashNode::release(&raw mut h) as *mut HashNodeBaseI32HashNodePtr;
                // increment size
                let p = HashTableI32I32Allocator::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorI32HashNodePtr::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureWasmCodePtrTuple {
    #[inline]
    pub unsafe fn call_wasm_code(
        this: *const Self,
        __key: *const *const WasmCode,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple<*const *const WasmCode>,
        __args2_4: *mut tuple_5,
    ) -> PairWasmCodePtrHashValueTypeHashNodePtrHashIterator {
        let hash = (*HashTableDebugSideTable::hash_function((*this).this_)).call_x(*__key);
        let mut bc = HashTableDebugSideTable::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeDebugSideTable>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayWasmCode::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeDebugSideTable>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeDebugSideTable>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeDebugSideTable>::__hash(nd) == hash
                            && (*HashTableDebugSideTable::key_eq((*this).this_)).call_y_ptr_pair_2(
                                *HashNodeDebugSideTable::__get_value(
                                    __hash_node_base::<*mut HashNodeDebugSideTable>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrWasmCodePtrHashValueTypeHashNodeDebugSideTable,
                    h = HashTableDebugSideTable::__construct_node_hash_tuple_tuple_2::<*const *const WasmCode>(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_3,
                        __args2_4
                    )
                );
                if (*HashTableDebugSideTable::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableDebugSideTable::max_load_factor((*this).this_)
                {
                    HashTableDebugSideTable::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableDebugSideTable::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableDebugSideTable::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableDebugSideTable::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayWasmCode::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeDebugSideTable>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrWasmCodePtrHashValueTypeHashNodeDebugSideTable::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeDebugSideTable>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeDebugSideTable>::__ptr(
                        UniquePtrWasmCodePtrHashValueTypeHashNodeDebugSideTable::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeDebugSideTable>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayWasmCode::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrWasmCodePtrHashValueTypeHashNodeDebugSideTable::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeDebugSideTable>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayWasmCode::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeDebugSideTable>::__hash(
                                    (*(UniquePtrWasmCodePtrHashValueTypeHashNodeDebugSideTable::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeDebugSideTable>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeDebugSideTable>::__ptr(
                            UniquePtrWasmCodePtrHashValueTypeHashNodeDebugSideTable::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeDebugSideTable>,
                        );
                    }
                } else {
                    (*(UniquePtrWasmCodePtrHashValueTypeHashNodeDebugSideTable::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeDebugSideTable>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrWasmCodePtrHashValueTypeHashNodeDebugSideTable::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeDebugSideTable>;
                }
                nd = UniquePtrWasmCodePtrHashValueTypeHashNodeDebugSideTable::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeDebugSideTable>;
                // increment size
                let p = HashTableDebugSideTable::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairWasmCodePtrHashValueTypeHashNodePtrHashIterator::with_u1(
            __hash_iterator::<*mut HashNodeDebugSideTable>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureU8 {
    #[inline]
    pub unsafe fn call_u8(
        this: *const Self,
        __key: *const *const WasmCode,
        __args2: *mut *const WasmCode,
        __args2_3: *mut UniqueArray<u8>,
    ) -> pair<HashIteratorWasmCodePtrHashValueTypeHashNodePtr, bool> {
        let hash = (*HashTableU8::hash_function((*this).this_)).call_x(*__key);
        let mut bc = HashTableU8::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseWasmCodePtrHashValueTypeHashNodePtr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayWasmCode_2::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseWasmCodePtrHashValueTypeHashNodePtr::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseWasmCodePtrHashValueTypeHashNodePtr::__hash(nd), bc)
                                == chash)
                    {
                        if HashNodeBaseWasmCodePtrHashValueTypeHashNodePtr::__hash(nd) == hash
                            && (*HashTableU8::key_eq((*this).this_)).call_y_ptr_pair(
                                __hash_node::<HashValueTypeU8, PairWasmCodePtrConst>::__get_value(
                                    HashNodeBaseWasmCodePtrHashValueTypeHashNodePtr::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrWasmCodePtrHashValueTypeHashNodeU8,
                    h = HashTableU8::__construct_node_hash_move::<*const WasmCode>(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_3
                    )
                );
                if (*HashTableU8::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableU8::max_load_factor((*this).this_)
                {
                    HashTableU8::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableU8::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableU8::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableU8::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayWasmCode_2::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseWasmCodePtrHashValueTypeHashNodePtr::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrWasmCodePtrHashValueTypeHashNodeU8::arrow(&raw const h)
                        as *mut HashNodeBaseWasmCodePtrHashValueTypeHashNodePtr))
                        .__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseWasmCodePtrHashValueTypeHashNodePtr::__ptr(
                        UniquePtrWasmCodePtrHashValueTypeHashNodeU8::get(&raw const h)
                            as *mut HashNodeBaseWasmCodePtrHashValueTypeHashNodePtr,
                    );
                    // fix up __bucket_list_
                    *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayWasmCode_2::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrWasmCodePtrHashValueTypeHashNodeU8::arrow(&raw const h)
                        as *mut HashNodeBaseWasmCodePtrHashValueTypeHashNodePtr))
                        .__next
                        .is_null()
                    {
                        *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayWasmCode_2::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseWasmCodePtrHashValueTypeHashNodePtr::__hash(
                                    (*(UniquePtrWasmCodePtrHashValueTypeHashNodeU8::arrow(&raw const h)
                                        as *mut HashNodeBaseWasmCodePtrHashValueTypeHashNodePtr))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseWasmCodePtrHashValueTypeHashNodePtr::__ptr(
                            UniquePtrWasmCodePtrHashValueTypeHashNodeU8::get(&raw const h)
                                as *mut HashNodeBaseWasmCodePtrHashValueTypeHashNodePtr,
                        );
                    }
                } else {
                    (*(UniquePtrWasmCodePtrHashValueTypeHashNodeU8::arrow(&raw const h)
                        as *mut HashNodeBaseWasmCodePtrHashValueTypeHashNodePtr))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrWasmCodePtrHashValueTypeHashNodeU8::get(&raw const h)
                        as *mut HashNodeBaseWasmCodePtrHashValueTypeHashNodePtr;
                }
                nd = UniquePtrWasmCodePtrHashValueTypeHashNodeU8::release(&raw mut h)
                    as *mut HashNodeBaseWasmCodePtrHashValueTypeHashNodePtr;
                // increment size
                let p = HashTableU8::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorWasmCodePtrHashValueTypeHashNodePtr::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureVoidPtrPtrRef {
    #[inline]
    pub unsafe fn call_void_ptr_ptr_ref(
        this: *const Self,
        __key: *const *const rt::c_void,
        __args2: *mut *const rt::c_void,
        __args2_3: *mut *mut *const rt::c_void,
    ) -> PairVoidPtrHashValueTypeHashNodePtrHashIterator {
        let hash = (*HashTableVoidPtrPtr::hash_function((*this).this_)).call_x(*__key);
        let mut bc = HashTableVoidPtrPtr::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeVoidPtrPtr>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayPtrHashValueTypeHashNodePtrHashNodeBasePtr::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeVoidPtrPtr>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeVoidPtrPtr>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeVoidPtrPtr>::__hash(nd) == hash
                            && (*HashTableVoidPtrPtr::key_eq((*this).this_)).call_y_ptr_pair_2(
                                *HashNodeVoidPtrPtr::__get_value(
                                    __hash_node_base::<*mut HashNodeVoidPtrPtr>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrVoidPtrHashValueTypeHashNodeVoidPtrPtr,
                    h = HashTableVoidPtrPtr::__construct_node_hash_2::<
                        *const rt::c_void,
                        *mut *const rt::c_void,
                        *mut *const rt::c_void,
                        *mut *mut *const rt::c_void,
                    >((*this).this_, hash, *__args2, *__args2_3)
                );
                if (*HashTableVoidPtrPtr::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableVoidPtrPtr::max_load_factor((*this).this_)
                {
                    HashTableVoidPtrPtr::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableVoidPtrPtr::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableVoidPtrPtr::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableVoidPtrPtr::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayPtrHashValueTypeHashNodePtrHashNodeBasePtr::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeVoidPtrPtr>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrVoidPtrHashValueTypeHashNodeVoidPtrPtr::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeVoidPtrPtr>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeVoidPtrPtr>::__ptr(
                        UniquePtrVoidPtrHashValueTypeHashNodeVoidPtrPtr::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeVoidPtrPtr>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayPtrHashValueTypeHashNodePtrHashNodeBasePtr::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrVoidPtrHashValueTypeHashNodeVoidPtrPtr::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeVoidPtrPtr>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayPtrHashValueTypeHashNodePtrHashNodeBasePtr::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeVoidPtrPtr>::__hash((*(UniquePtrVoidPtrHashValueTypeHashNodeVoidPtrPtr::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeVoidPtrPtr>)).__next), bc)) = __hash_node_base::<*mut HashNodeVoidPtrPtr>::__ptr(UniquePtrVoidPtrHashValueTypeHashNodeVoidPtrPtr::get(&raw const h) as *mut __hash_node_base<*mut HashNodeVoidPtrPtr>);
                    }
                } else {
                    (*(UniquePtrVoidPtrHashValueTypeHashNodeVoidPtrPtr::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeVoidPtrPtr>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrVoidPtrHashValueTypeHashNodeVoidPtrPtr::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeVoidPtrPtr>;
                }
                nd = UniquePtrVoidPtrHashValueTypeHashNodeVoidPtrPtr::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeVoidPtrPtr>;
                // increment size
                let p = HashTableVoidPtrPtr::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairVoidPtrHashValueTypeHashNodePtrHashIterator::with_u1(
            __hash_iterator::<*mut HashNodeVoidPtrPtr>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureVoidPtrHashValueTypeBackingStore {
    #[inline]
    pub unsafe fn call_void(
        this: *const Self,
        __key: *const *const rt::c_void,
        __args2: *mut PairVoidPtrConstBackingStore,
    ) -> pair<HashIteratorVoidPtrHashValueTypeHashNodePtr, bool> {
        let hash = (*HashTableBackingStore::hash_function((*this).this_)).call_x(*__key);
        let mut bc = HashTableBackingStore::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseVoidPtrHashValueTypeHashNodePtr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayPtrHashValueTypeHashNodePtrHashNodeBasePtr_2::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseVoidPtrHashValueTypeHashNodePtr::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseVoidPtrHashValueTypeHashNodePtr::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseVoidPtrHashValueTypeHashNodePtr::__hash(nd) == hash
                            && (*HashTableBackingStore::key_eq((*this).this_)).call_y_ptr_pair(
                                __hash_node::<HashValueTypeBackingStore, PairVoidPtrConstBackingStore>::__get_value(
                                    HashNodeBaseVoidPtrHashValueTypeHashNodePtr::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrVoidPtrHashValueTypeHashNodeBackingStore,
                    h = HashTableBackingStore::__construct_node_hash_usize_move::<false>((*this).this_, hash, __args2)
                );
                if (*HashTableBackingStore::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableBackingStore::max_load_factor((*this).this_)
                {
                    HashTableBackingStore::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableBackingStore::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableBackingStore::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableBackingStore::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayPtrHashValueTypeHashNodePtrHashNodeBasePtr_2::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = HashNodeBaseVoidPtrHashValueTypeHashNodePtr::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrVoidPtrHashValueTypeHashNodeBackingStore::arrow(&raw const h)
                        as *mut HashNodeBaseVoidPtrHashValueTypeHashNodePtr))
                        .__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseVoidPtrHashValueTypeHashNodePtr::__ptr(
                        UniquePtrVoidPtrHashValueTypeHashNodeBackingStore::get(&raw const h)
                            as *mut HashNodeBaseVoidPtrHashValueTypeHashNodePtr,
                    );
                    // fix up __bucket_list_
                    *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayPtrHashValueTypeHashNodePtrHashNodeBasePtr_2::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrVoidPtrHashValueTypeHashNodeBackingStore::arrow(&raw const h)
                        as *mut HashNodeBaseVoidPtrHashValueTypeHashNodePtr))
                        .__next
                        .is_null()
                    {
                        *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayPtrHashValueTypeHashNodePtrHashNodeBasePtr_2::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(HashNodeBaseVoidPtrHashValueTypeHashNodePtr::__hash((*(UniquePtrVoidPtrHashValueTypeHashNodeBackingStore::arrow(&raw const h) as *mut HashNodeBaseVoidPtrHashValueTypeHashNodePtr)).__next), bc)) = HashNodeBaseVoidPtrHashValueTypeHashNodePtr::__ptr(UniquePtrVoidPtrHashValueTypeHashNodeBackingStore::get(&raw const h) as *mut HashNodeBaseVoidPtrHashValueTypeHashNodePtr);
                    }
                } else {
                    (*(UniquePtrVoidPtrHashValueTypeHashNodeBackingStore::arrow(&raw const h)
                        as *mut HashNodeBaseVoidPtrHashValueTypeHashNodePtr))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrVoidPtrHashValueTypeHashNodeBackingStore::get(&raw const h)
                        as *mut HashNodeBaseVoidPtrHashValueTypeHashNodePtr;
                }
                nd = UniquePtrVoidPtrHashValueTypeHashNodeBackingStore::release(&raw mut h)
                    as *mut HashNodeBaseVoidPtrHashValueTypeHashNodePtr;
                // increment size
                let p = HashTableBackingStore::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorVoidPtrHashValueTypeHashNodePtr::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureVoidPtrHashValueTypeUsize_2 {
    #[inline]
    pub unsafe fn call_void(
        this: *const Self,
        __key: *const *const rt::c_void,
        __args2: *mut pair<*const rt::c_void, usize>,
    ) -> PairVoidPtrHashValueTypeHashNodePtrHashIterator_2 {
        let hash = (*HashTableUsizeVoid::hash_function((*this).this_)).call_x(*__key);
        let mut bc = HashTableUsizeVoid::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeUsizeVoid>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayPtrHashValueTypeHashNodePtrHashNodeBasePtr_3::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeUsizeVoid>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeUsizeVoid>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeUsizeVoid>::__hash(nd) == hash
                            && (*HashTableUsizeVoid::key_eq((*this).this_)).call_y_ptr_pair_2(
                                *HashNodeUsizeVoid::__get_value(__hash_node_base::<*mut HashNodeUsizeVoid>::__upcast(
                                    nd,
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrVoidPtrHashValueTypeHashNodeUsize,
                    h = HashTableUsizeVoid::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableUsizeVoid::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableUsizeVoid::max_load_factor((*this).this_)
                {
                    HashTableUsizeVoid::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableUsizeVoid::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableUsizeVoid::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableUsizeVoid::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayPtrHashValueTypeHashNodePtrHashNodeBasePtr_3::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeUsizeVoid>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrVoidPtrHashValueTypeHashNodeUsize::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeUsizeVoid>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeUsizeVoid>::__ptr(
                        UniquePtrVoidPtrHashValueTypeHashNodeUsize::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeUsizeVoid>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayPtrHashValueTypeHashNodePtrHashNodeBasePtr_3::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrVoidPtrHashValueTypeHashNodeUsize::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeUsizeVoid>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayPtrHashValueTypeHashNodePtrHashNodeBasePtr_3::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeUsizeVoid>::__hash((*(UniquePtrVoidPtrHashValueTypeHashNodeUsize::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizeVoid>)).__next), bc)) = __hash_node_base::<*mut HashNodeUsizeVoid>::__ptr(UniquePtrVoidPtrHashValueTypeHashNodeUsize::get(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizeVoid>);
                    }
                } else {
                    (*(UniquePtrVoidPtrHashValueTypeHashNodeUsize::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeUsizeVoid>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrVoidPtrHashValueTypeHashNodeUsize::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeUsizeVoid>;
                }
                nd = UniquePtrVoidPtrHashValueTypeHashNodeUsize::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeUsizeVoid>;
                // increment size
                let p = HashTableUsizeVoid::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairVoidPtrHashValueTypeHashNodePtrHashIterator_2::with_u1(
            __hash_iterator::<*mut HashNodeUsizeVoid>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureI32TupleI32UnorderedMapUniquePtr {
    #[inline]
    pub unsafe fn call_i32_tuple(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple<*const i32>,
        __args2_4: *mut tuple_5,
    ) -> PairI32HashValueTypeHashNodePtrHashIterator_4 {
        let hash = (*HashTableI32UnorderedMapUniquePtr::hash_function((*this).this_)).call_x_i32(*__key);
        let mut bc = HashTableI32UnorderedMapUniquePtr::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeI32UnorderedMapUniquePtr>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_7::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeI32UnorderedMapUniquePtr>::__hash(nd) == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeI32UnorderedMapUniquePtr>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeI32UnorderedMapUniquePtr>::__hash(nd) == hash
                            && (*HashTableI32UnorderedMapUniquePtr::key_eq((*this).this_)).call_y_pair(
                                *HashNodeI32UnorderedMapUniquePtr::__get_value(__hash_node_base::<
                                    *mut HashNodeI32UnorderedMapUniquePtr,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrI32HashValueTypeHashNodeI32UnorderedMapUniquePtr,
                    h = HashTableI32UnorderedMapUniquePtr::__construct_node_hash_tuple_tuple_2::<*const i32>(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_3,
                        __args2_4
                    )
                );
                if (*HashTableI32UnorderedMapUniquePtr::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32UnorderedMapUniquePtr::max_load_factor((*this).this_)
                {
                    HashTableI32UnorderedMapUniquePtr::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32UnorderedMapUniquePtr::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32UnorderedMapUniquePtr::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32UnorderedMapUniquePtr::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_7::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeI32UnorderedMapUniquePtr>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrI32HashValueTypeHashNodeI32UnorderedMapUniquePtr::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32UnorderedMapUniquePtr>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeI32UnorderedMapUniquePtr>::__ptr(
                        UniquePtrI32HashValueTypeHashNodeI32UnorderedMapUniquePtr::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeI32UnorderedMapUniquePtr>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_7::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrI32HashValueTypeHashNodeI32UnorderedMapUniquePtr::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32UnorderedMapUniquePtr>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_7::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeI32UnorderedMapUniquePtr>::__hash((*(UniquePtrI32HashValueTypeHashNodeI32UnorderedMapUniquePtr::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeI32UnorderedMapUniquePtr>)).__next), bc)) = __hash_node_base::<*mut HashNodeI32UnorderedMapUniquePtr>::__ptr(UniquePtrI32HashValueTypeHashNodeI32UnorderedMapUniquePtr::get(&raw const h) as *mut __hash_node_base<*mut HashNodeI32UnorderedMapUniquePtr>);
                    }
                } else {
                    (*(UniquePtrI32HashValueTypeHashNodeI32UnorderedMapUniquePtr::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32UnorderedMapUniquePtr>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrI32HashValueTypeHashNodeI32UnorderedMapUniquePtr::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI32UnorderedMapUniquePtr>;
                }
                nd = UniquePtrI32HashValueTypeHashNodeI32UnorderedMapUniquePtr::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeI32UnorderedMapUniquePtr>;
                // increment size
                let p = HashTableI32UnorderedMapUniquePtr::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairI32HashValueTypeHashNodePtrHashIterator_4::with_u1(
            __hash_iterator::<*mut HashNodeI32UnorderedMapUniquePtr>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureI32HashValueTypeV8DebuggerBarrier {
    #[inline]
    pub unsafe fn call_i32_hash_value_type_v8_debugger_barrier(
        this: *const Self,
        __key: *const i32,
        __args2: *mut PairI32ConstV8DebuggerBarrier,
    ) -> pair<HashIteratorI32HashValueTypeHashNodePtr_5, bool> {
        let hash = (*HashTableV8DebuggerBarrier::hash_function((*this).this_)).call_x_i32(*__key);
        let mut bc = HashTableV8DebuggerBarrier::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseI32HashValueTypeHashNodePtr_5>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_13::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseI32HashValueTypeHashNodePtr_5::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseI32HashValueTypeHashNodePtr_5::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseI32HashValueTypeHashNodePtr_5::__hash(nd) == hash && (*HashTableV8DebuggerBarrier::key_eq((*this).this_)).call_y_pair_2(__hash_node::<HashValueTypeV8DebuggerBarrier, PairI32ConstV8DebuggerBarrier>::__get_value(HashNodeBaseI32HashValueTypeHashNodePtr_5::__upcast(nd)), *__key) {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrI32HashValueTypeHashNodeV8DebuggerBarrier,
                    h = HashTableV8DebuggerBarrier::__construct_node_hash_usize_move::<false>(
                        (*this).this_,
                        hash,
                        __args2
                    )
                );
                if (*HashTableV8DebuggerBarrier::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableV8DebuggerBarrier::max_load_factor((*this).this_)
                {
                    HashTableV8DebuggerBarrier::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableV8DebuggerBarrier::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableV8DebuggerBarrier::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableV8DebuggerBarrier::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_13::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = HashNodeBaseI32HashValueTypeHashNodePtr_5::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrI32HashValueTypeHashNodeV8DebuggerBarrier::arrow(&raw const h)
                        as *mut HashNodeBaseI32HashValueTypeHashNodePtr_5))
                        .__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseI32HashValueTypeHashNodePtr_5::__ptr(
                        UniquePtrI32HashValueTypeHashNodeV8DebuggerBarrier::get(&raw const h)
                            as *mut HashNodeBaseI32HashValueTypeHashNodePtr_5,
                    );
                    // fix up __bucket_list_
                    *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_13::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrI32HashValueTypeHashNodeV8DebuggerBarrier::arrow(&raw const h)
                        as *mut HashNodeBaseI32HashValueTypeHashNodePtr_5))
                        .__next
                        .is_null()
                    {
                        *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_13::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(HashNodeBaseI32HashValueTypeHashNodePtr_5::__hash((*(UniquePtrI32HashValueTypeHashNodeV8DebuggerBarrier::arrow(&raw const h) as *mut HashNodeBaseI32HashValueTypeHashNodePtr_5)).__next), bc)) = HashNodeBaseI32HashValueTypeHashNodePtr_5::__ptr(UniquePtrI32HashValueTypeHashNodeV8DebuggerBarrier::get(&raw const h) as *mut HashNodeBaseI32HashValueTypeHashNodePtr_5);
                    }
                } else {
                    (*(UniquePtrI32HashValueTypeHashNodeV8DebuggerBarrier::arrow(&raw const h)
                        as *mut HashNodeBaseI32HashValueTypeHashNodePtr_5))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrI32HashValueTypeHashNodeV8DebuggerBarrier::get(&raw const h)
                        as *mut HashNodeBaseI32HashValueTypeHashNodePtr_5;
                }
                nd = UniquePtrI32HashValueTypeHashNodeV8DebuggerBarrier::release(&raw mut h)
                    as *mut HashNodeBaseI32HashValueTypeHashNodePtr_5;
                // increment size
                let p = HashTableV8DebuggerBarrier::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorI32HashValueTypeHashNodePtr_5::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureUsizeI32 {
    #[inline]
    pub unsafe fn call_usize_2(
        this: *const Self,
        __key: *const i32,
        __args2: *mut i32,
        __args2_3: *mut usize,
    ) -> PairI32HashValueTypeHashNodePtrHashIterator_9 {
        let hash = (*HashTableUsizeI32::hash_function((*this).this_)).call_x_i32(*__key);
        let mut bc = HashTableUsizeI32::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeUsizeI32>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_14::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeUsizeI32>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeUsizeI32>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeUsizeI32>::__hash(nd) == hash
                            && (*HashTableUsizeI32::key_eq((*this).this_)).call_y_pair(
                                *HashNodeUsizeI32::__get_value(__hash_node_base::<*mut HashNodeUsizeI32>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrI32HashValueTypeHashNodeUsize,
                    h = HashTableUsizeI32::__construct_node_hash_2::<i32, usize, *mut i32, usize>(
                        (*this).this_,
                        hash,
                        *__args2,
                        *__args2_3
                    )
                );
                if (*HashTableUsizeI32::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableUsizeI32::max_load_factor((*this).this_)
                {
                    HashTableUsizeI32::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableUsizeI32::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableUsizeI32::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableUsizeI32::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_14::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeUsizeI32>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrI32HashValueTypeHashNodeUsize::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeUsizeI32>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeUsizeI32>::__ptr(
                        UniquePtrI32HashValueTypeHashNodeUsize::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeUsizeI32>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_14::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrI32HashValueTypeHashNodeUsize::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeUsizeI32>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_14::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeUsizeI32>::__hash((*(UniquePtrI32HashValueTypeHashNodeUsize::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizeI32>)).__next), bc)) = __hash_node_base::<*mut HashNodeUsizeI32>::__ptr(UniquePtrI32HashValueTypeHashNodeUsize::get(&raw const h) as *mut __hash_node_base<*mut HashNodeUsizeI32>);
                    }
                } else {
                    (*(UniquePtrI32HashValueTypeHashNodeUsize::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeUsizeI32>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrI32HashValueTypeHashNodeUsize::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeUsizeI32>;
                }
                nd = UniquePtrI32HashValueTypeHashNodeUsize::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeUsizeI32>;
                // increment size
                let p = HashTableUsizeI32::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairI32HashValueTypeHashNodePtrHashIterator_9::with_u1(
            __hash_iterator::<*mut HashNodeUsizeI32>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureI32HashValueTypeOpIndex {
    #[inline]
    pub unsafe fn call_i32_hash_value_type_op_index(
        this: *const Self,
        __key: *const i32,
        __args2: *mut PairI32ConstOpIndex_2,
    ) -> pair<HashIteratorI32HashValueTypeHashNodePtr_7, bool> {
        let hash =
            (*HashTableOpIndexSnapshotTableKeyDoublyThreadedList::hash_function((*this).this_)).call_x_i32_2(*__key);
        let mut bc = HashTableOpIndexSnapshotTableKeyDoublyThreadedList::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseI32HashValueTypeHashNodePtr_7>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseI32HashValueTypeHashNodePtr_7::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseI32HashValueTypeHashNodePtr_7::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseI32HashValueTypeHashNodePtr_7::__hash(nd) == hash
                            && (*HashTableOpIndexSnapshotTableKeyDoublyThreadedList::key_eq((*this).this_))
                                .call_y_pair_2(
                                    __hash_node::<HashValueTypeOpIndex, PairI32ConstOpIndex_2>::__get_value(
                                        HashNodeBaseI32HashValueTypeHashNodePtr_7::__upcast(nd),
                                    ),
                                    *__key,
                                )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrI32HashValueTypeHashNodeOpIndex,
                    h = HashTableOpIndexSnapshotTableKeyDoublyThreadedList::__construct_node_hash_pair(
                        (*this).this_,
                        hash,
                        __args2
                    )
                );
                if (*HashTableOpIndexSnapshotTableKeyDoublyThreadedList::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableOpIndexSnapshotTableKeyDoublyThreadedList::max_load_factor((*this).this_)
                {
                    HashTableOpIndexSnapshotTableKeyDoublyThreadedList::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableOpIndexSnapshotTableKeyDoublyThreadedList::size((*this).this_))
                                    .wrapping_add(1) as f32
                                    / *HashTableOpIndexSnapshotTableKeyDoublyThreadedList::max_load_factor(
                                        (*this).this_,
                                    ),
                            ),
                        )),
                    );
                    bc = HashTableOpIndexSnapshotTableKeyDoublyThreadedList::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = HashNodeBaseI32HashValueTypeHashNodePtr_7::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*UniquePtrI32HashValueTypeHashNodeOpIndex::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseI32HashValueTypeHashNodePtr_7::__ptr(
                        UniquePtrI32HashValueTypeHashNodeOpIndex::get(&raw const h)
                            as *mut HashNodeBaseI32HashValueTypeHashNodePtr_7,
                    );
                    // fix up __bucket_list_
                    *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*UniquePtrI32HashValueTypeHashNodeOpIndex::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(HashNodeBaseI32HashValueTypeHashNodePtr_7::__hash((*UniquePtrI32HashValueTypeHashNodeOpIndex::arrow(&raw const h)).base.__next), bc)) = HashNodeBaseI32HashValueTypeHashNodePtr_7::__ptr(UniquePtrI32HashValueTypeHashNodeOpIndex::get(&raw const h) as *mut HashNodeBaseI32HashValueTypeHashNodePtr_7);
                    }
                } else {
                    (*UniquePtrI32HashValueTypeHashNodeOpIndex::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrI32HashValueTypeHashNodeOpIndex::get(&raw const h)
                        as *mut HashNodeBaseI32HashValueTypeHashNodePtr_7;
                }
                nd = UniquePtrI32HashValueTypeHashNodeOpIndex::release(&raw mut h)
                    as *mut HashNodeBaseI32HashValueTypeHashNodePtr_7;
                // increment size
                let p = HashTableOpIndexSnapshotTableKeyDoublyThreadedList::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorI32HashValueTypeHashNodePtr_7::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureConstant {
    #[inline]
    pub unsafe fn call_constant(
        this: *const Self,
        __key: *const i32,
        __args2: *mut i32,
        __args2_3: *mut Constant,
    ) -> PairI32HashValueTypeHashNodePtrHashIterator_11 {
        let hash = (*HashTableConstant::hash_function((*this).this_)).call_x_i32_2(*__key);
        let mut bc = HashTableConstant::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeConstant>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_2::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeConstant>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeConstant>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeConstant>::__hash(nd) == hash
                            && (*HashTableConstant::key_eq((*this).this_)).call_y_pair_2(
                                HashNodeConstant::__get_value(__hash_node_base::<*mut HashNodeConstant>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrI32HashValueTypeHashNodeConstant,
                    h = HashTableConstant::__construct_node_hash_i32((*this).this_, hash, __args2, __args2_3)
                );
                if (*HashTableConstant::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableConstant::max_load_factor((*this).this_)
                {
                    HashTableConstant::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableConstant::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableConstant::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableConstant::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_2::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeConstant>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*UniquePtrI32HashValueTypeHashNodeConstant::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeConstant>::__ptr(
                        UniquePtrI32HashValueTypeHashNodeConstant::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeConstant>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_2::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*UniquePtrI32HashValueTypeHashNodeConstant::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_2::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeConstant>::__hash((*UniquePtrI32HashValueTypeHashNodeConstant::arrow(&raw const h)).base.__next), bc)) = __hash_node_base::<*mut HashNodeConstant>::__ptr(UniquePtrI32HashValueTypeHashNodeConstant::get(&raw const h) as *mut __hash_node_base<*mut HashNodeConstant>);
                    }
                } else {
                    (*UniquePtrI32HashValueTypeHashNodeConstant::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrI32HashValueTypeHashNodeConstant::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeConstant>;
                }
                nd = UniquePtrI32HashValueTypeHashNodeConstant::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeConstant>;
                // increment size
                let p = HashTableConstant::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairI32HashValueTypeHashNodePtrHashIterator_11::with_u1(
            __hash_iterator::<*mut HashNodeConstant>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureI32HashValueTypeV8DebuggerId {
    #[inline]
    pub unsafe fn call_i32_hash_value_type_v8_debugger_id(
        this: *const Self,
        __key: *const i32,
        __args2: *mut pair<i32, V8DebuggerId>,
    ) -> PairI32HashValueTypeHashNodePtrHashIterator_16 {
        let hash = (*HashTableV8DebuggerId::hash_function((*this).this_)).call_x_i32(*__key);
        let mut bc = HashTableV8DebuggerId::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeV8DebuggerId>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_22::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeV8DebuggerId>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeV8DebuggerId>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeV8DebuggerId>::__hash(nd) == hash
                            && (*HashTableV8DebuggerId::key_eq((*this).this_)).call_y_pair_2(
                                HashNodeV8DebuggerId::__get_value(
                                    __hash_node_base::<*mut HashNodeV8DebuggerId>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrI32HashValueTypeHashNodeV8DebuggerId,
                    h = HashTableV8DebuggerId::__construct_node_hash_usize_pair::<*mut pair<i32, V8DebuggerId>>(
                        (*this).this_,
                        hash,
                        __args2
                    )
                );
                if (*HashTableV8DebuggerId::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableV8DebuggerId::max_load_factor((*this).this_)
                {
                    HashTableV8DebuggerId::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableV8DebuggerId::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableV8DebuggerId::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableV8DebuggerId::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_22::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeV8DebuggerId>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrI32HashValueTypeHashNodeV8DebuggerId::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeV8DebuggerId>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeV8DebuggerId>::__ptr(
                        UniquePtrI32HashValueTypeHashNodeV8DebuggerId::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeV8DebuggerId>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_22::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrI32HashValueTypeHashNodeV8DebuggerId::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeV8DebuggerId>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_22::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeV8DebuggerId>::__hash((*(UniquePtrI32HashValueTypeHashNodeV8DebuggerId::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeV8DebuggerId>)).__next), bc)) = __hash_node_base::<*mut HashNodeV8DebuggerId>::__ptr(UniquePtrI32HashValueTypeHashNodeV8DebuggerId::get(&raw const h) as *mut __hash_node_base<*mut HashNodeV8DebuggerId>);
                    }
                } else {
                    (*(UniquePtrI32HashValueTypeHashNodeV8DebuggerId::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeV8DebuggerId>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrI32HashValueTypeHashNodeV8DebuggerId::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeV8DebuggerId>;
                }
                nd = UniquePtrI32HashValueTypeHashNodeV8DebuggerId::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeV8DebuggerId>;
                // increment size
                let p = HashTableV8DebuggerId::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairI32HashValueTypeHashNodePtrHashIterator_16::with_u1(
            __hash_iterator::<*mut HashNodeV8DebuggerId>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureIsizeTuple {
    #[inline]
    pub unsafe fn call_isize_tuple(
        this: *const Self,
        __key: *const isize,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple<*const isize>,
        __args2_4: *mut tuple_5,
    ) -> PairIsizeHashValueTypeHashNodePtrHashIterator {
        let hash = (*HashTableNodePtrIsizePairZoneAllocator::hash_function((*this).this_)).call_x_2(*__key);
        let mut bc = HashTableNodePtrIsizePairZoneAllocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeNodeIsize>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrIsizeHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeNodeIsize>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeNodeIsize>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeNodeIsize>::__hash(nd) == hash
                            && (*HashTableNodePtrIsizePairZoneAllocator::key_eq((*this).this_)).call_y_isize(
                                *HashNodeNodeIsize::__get_value(__hash_node_base::<*mut HashNodeNodeIsize>::__upcast(
                                    nd,
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrIsizeHashValueTypeHashNode,
                    h = HashTableNodePtrIsizePairZoneAllocator::__construct_node_hash_piecewise_construct_t::<
                        *const isize,
                    >((*this).this_, hash, __args2, __args2_3, __args2_4)
                );
                if (*HashTableNodePtrIsizePairZoneAllocator::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableNodePtrIsizePairZoneAllocator::max_load_factor((*this).this_)
                {
                    HashTableNodePtrIsizePairZoneAllocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableNodePtrIsizePairZoneAllocator::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableNodePtrIsizePairZoneAllocator::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableNodePtrIsizePairZoneAllocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrIsizeHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeNodeIsize>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*UniquePtrIsizeHashValueTypeHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeNodeIsize>::__ptr(
                        UniquePtrIsizeHashValueTypeHashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeNodeIsize>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrIsizeHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*UniquePtrIsizeHashValueTypeHashNode::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrIsizeHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeNodeIsize>::__hash(
                                    (*UniquePtrIsizeHashValueTypeHashNode::arrow(&raw const h)).base.__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeNodeIsize>::__ptr(
                            UniquePtrIsizeHashValueTypeHashNode::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeNodeIsize>,
                        );
                    }
                } else {
                    (*UniquePtrIsizeHashValueTypeHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrIsizeHashValueTypeHashNode::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeNodeIsize>;
                }
                nd = UniquePtrIsizeHashValueTypeHashNode::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeNodeIsize>;
                // increment size
                let p = HashTableNodePtrIsizePairZoneAllocator::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairIsizeHashValueTypeHashNodePtrHashIterator::with_u1(
            __hash_iterator::<*mut HashNodeNodeIsize>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureI32PairTuple {
    #[inline]
    pub unsafe fn call_i32_pair_tuple(
        this: *const Self,
        __key: *const pair<i32, i8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut TupleI32Pair,
        __args2_4: *mut tuple_5,
    ) -> pair<HashIteratorI32PairHashValueTypeHashNodePtr, bool> {
        let hash = (*HashTableNodePtrI32PairPairZoneAllocator::hash_function((*this).this_)).call_x_i32_pair(__key);
        let mut bc = HashTableNodePtrI32PairPairZoneAllocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseI32PairHashValueTypeHashNodePtr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrPairHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocatorI32::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseI32PairHashValueTypeHashNodePtr::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseI32PairHashValueTypeHashNodePtr::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseI32PairHashValueTypeHashNodePtr::__hash(nd) == hash
                            && (*HashTableNodePtrI32PairPairZoneAllocator::key_eq((*this).this_)).call_y_i32(
                                *__hash_node::<HashValueTypeNodePtrI32, PairI32PairConstNode>::__get_value(
                                    HashNodeBaseI32PairHashValueTypeHashNodePtr::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeZoneAllocatorHashNodeDestructor,
                    h = HashTableNodePtrI32PairPairZoneAllocator::__construct_node_hash_piecewise_construct_t::<
                        *const pair<i32, i8>,
                    >((*this).this_, hash, __args2, __args2_3, __args2_4)
                );
                if (*HashTableNodePtrI32PairPairZoneAllocator::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableNodePtrI32PairPairZoneAllocator::max_load_factor((*this).this_)
                {
                    HashTableNodePtrI32PairPairZoneAllocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableNodePtrI32PairPairZoneAllocator::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableNodePtrI32PairPairZoneAllocator::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableNodePtrI32PairPairZoneAllocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrPairHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocatorI32::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    );
                if pn.is_null() {
                    pn = HashNodeBaseI32PairHashValueTypeHashNodePtr::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeZoneAllocatorHashNodeDestructor::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseI32PairHashValueTypeHashNodePtr::__ptr(UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeZoneAllocatorHashNodeDestructor::get(&raw const h) as *mut HashNodeBaseI32PairHashValueTypeHashNodePtr);
                    // fix up __bucket_list_
                    *UniquePtrPairHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocatorI32::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeZoneAllocatorHashNodeDestructor::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrPairHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocatorI32::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(HashNodeBaseI32PairHashValueTypeHashNodePtr::__hash((*UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeZoneAllocatorHashNodeDestructor::arrow(&raw const h)).base.__next), bc)) = HashNodeBaseI32PairHashValueTypeHashNodePtr::__ptr(UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeZoneAllocatorHashNodeDestructor::get(&raw const h) as *mut HashNodeBaseI32PairHashValueTypeHashNodePtr);
                    }
                } else {
                    (*UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeZoneAllocatorHashNodeDestructor::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeZoneAllocatorHashNodeDestructor::get(&raw const h) as *mut HashNodeBaseI32PairHashValueTypeHashNodePtr;
                }
                nd = UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeZoneAllocatorHashNodeDestructor::release(&raw mut h) as *mut HashNodeBaseI32PairHashValueTypeHashNodePtr;
                // increment size
                let p = HashTableNodePtrI32PairPairZoneAllocator::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorI32PairHashValueTypeHashNodePtr::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureI32PairMoveTuple {
    #[inline]
    pub unsafe fn call_i32_pair_move_tuple(
        this: *const Self,
        __key: *const pair<i32, i32>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut TupleI32PairMove,
        __args2_4: *mut tuple_5,
    ) -> pair<HashIteratorI32PairHashValueTypeHashNodePtr_2, bool> {
        let hash = (*HashTableI32I32PairPairAllocator::hash_function((*this).this_)).call_x_i32_pair(__key);
        let mut bc = HashTableI32I32PairPairAllocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseI32PairHashValueTypeHashNodePtr_2>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrPairHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseI32PairHashValueTypeHashNodePtr_2::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseI32PairHashValueTypeHashNodePtr_2::__hash(nd), bc)
                                == chash)
                    {
                        if HashNodeBaseI32PairHashValueTypeHashNodePtr_2::__hash(nd) == hash
                            && (*HashTableI32I32PairPairAllocator::key_eq((*this).this_)).call_y_i32(
                                *__hash_node::<HashValueTypeI32I32, PairI32PairConstI32I32>::__get_value(
                                    HashNodeBaseI32PairHashValueTypeHashNodePtr_2::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeAllocatorHashNodeDestructor,
                    h = HashTableI32I32PairPairAllocator::__construct_node_hash_tuple_tuple::<*mut pair<i32, i32>>(
                        (*this).this_,
                        hash,
                        *__args2,
                        *__args2_3,
                        *__args2_4
                    )
                );
                if (*HashTableI32I32PairPairAllocator::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32I32PairPairAllocator::max_load_factor((*this).this_)
                {
                    HashTableI32I32PairPairAllocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32I32PairPairAllocator::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32I32PairPairAllocator::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32I32PairPairAllocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrPairHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseI32PairHashValueTypeHashNodePtr_2::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeAllocatorHashNodeDestructor::arrow(&raw const h) as *mut HashNodeBaseI32PairHashValueTypeHashNodePtr_2)).__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseI32PairHashValueTypeHashNodePtr_2::__ptr(UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeAllocatorHashNodeDestructor::get(&raw const h) as *mut HashNodeBaseI32PairHashValueTypeHashNodePtr_2);
                    // fix up __bucket_list_
                    *UniquePtrPairHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeAllocatorHashNodeDestructor::arrow(&raw const h) as *mut HashNodeBaseI32PairHashValueTypeHashNodePtr_2)).__next.is_null() {
                        *UniquePtrPairHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(HashNodeBaseI32PairHashValueTypeHashNodePtr_2::__hash((*(UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeAllocatorHashNodeDestructor::arrow(&raw const h) as *mut HashNodeBaseI32PairHashValueTypeHashNodePtr_2)).__next), bc)) = HashNodeBaseI32PairHashValueTypeHashNodePtr_2::__ptr(UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeAllocatorHashNodeDestructor::get(&raw const h) as *mut HashNodeBaseI32PairHashValueTypeHashNodePtr_2);
                    }
                } else {
                    (*(UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeAllocatorHashNodeDestructor::arrow(&raw const h) as *mut HashNodeBaseI32PairHashValueTypeHashNodePtr_2)).__next = (*pn).__next;
                    (*pn).__next = UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeAllocatorHashNodeDestructor::get(&raw const h) as *mut HashNodeBaseI32PairHashValueTypeHashNodePtr_2;
                }
                nd = UniquePtrI32PairHashValueTypeHashNodeI32PairHashValueTypeHashNodeAllocatorHashNodeDestructor::release(&raw mut h) as *mut HashNodeBaseI32PairHashValueTypeHashNodePtr_2;
                // increment size
                let p = HashTableI32I32PairPairAllocator::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorI32PairHashValueTypeHashNodePtr_2::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureIsizePairTuple {
    #[inline]
    pub unsafe fn call_isize_pair_tuple(
        this: *const Self,
        __key: *const pair<isize, i8>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut TupleIsize,
        __args2_4: *mut tuple_5,
    ) -> pair<HashIteratorIsizePairHashValueTypeHashNodePtr, bool> {
        let hash = (*HashTableNodePtrIsizePairPairZoneAllocator::hash_function((*this).this_)).call_x_isize(__key);
        let mut bc = HashTableNodePtrIsizePairPairZoneAllocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseIsizePairHashValueTypeHashNodePtr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd =
                    *UniquePtrPairHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocatorIsize::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseIsizePairHashValueTypeHashNodePtr::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseIsizePairHashValueTypeHashNodePtr::__hash(nd), bc)
                                == chash)
                    {
                        if HashNodeBaseIsizePairHashValueTypeHashNodePtr::__hash(nd) == hash
                            && (*HashTableNodePtrIsizePairPairZoneAllocator::key_eq((*this).this_)).call_y_isize_pair(
                                __hash_node::<HashValueTypeNodePtrIsize, PairIsizePairConstNode>::__get_value(
                                    HashNodeBaseIsizePairHashValueTypeHashNodePtr::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrIsizePairHashValueTypeHashNode,
                    h = HashTableNodePtrIsizePairPairZoneAllocator::__construct_node_hash_piecewise_construct_t::<
                        *const pair<isize, i8>,
                    >((*this).this_, hash, __args2, __args2_3, __args2_4)
                );
                if (*HashTableNodePtrIsizePairPairZoneAllocator::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableNodePtrIsizePairPairZoneAllocator::max_load_factor((*this).this_)
                {
                    HashTableNodePtrIsizePairPairZoneAllocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableNodePtrIsizePairPairZoneAllocator::size((*this).this_)).wrapping_add(1)
                                    as f32
                                    / *HashTableNodePtrIsizePairPairZoneAllocator::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableNodePtrIsizePairPairZoneAllocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn =
                    *UniquePtrPairHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocatorIsize::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    );
                if pn.is_null() {
                    pn = HashNodeBaseIsizePairHashValueTypeHashNodePtr::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*UniquePtrIsizePairHashValueTypeHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseIsizePairHashValueTypeHashNodePtr::__ptr(
                        UniquePtrIsizePairHashValueTypeHashNode::get(&raw const h)
                            as *mut HashNodeBaseIsizePairHashValueTypeHashNodePtr,
                    );
                    // fix up __bucket_list_
                    *UniquePtrPairHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocatorIsize::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*UniquePtrIsizePairHashValueTypeHashNode::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrPairHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocatorIsize::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(HashNodeBaseIsizePairHashValueTypeHashNodePtr::__hash((*UniquePtrIsizePairHashValueTypeHashNode::arrow(&raw const h)).base.__next), bc)) = HashNodeBaseIsizePairHashValueTypeHashNodePtr::__ptr(UniquePtrIsizePairHashValueTypeHashNode::get(&raw const h) as *mut HashNodeBaseIsizePairHashValueTypeHashNodePtr);
                    }
                } else {
                    (*UniquePtrIsizePairHashValueTypeHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrIsizePairHashValueTypeHashNode::get(&raw const h)
                        as *mut HashNodeBaseIsizePairHashValueTypeHashNodePtr;
                }
                nd = UniquePtrIsizePairHashValueTypeHashNode::release(&raw mut h)
                    as *mut HashNodeBaseIsizePairHashValueTypeHashNodePtr;
                // increment size
                let p = HashTableNodePtrIsizePairPairZoneAllocator::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorIsizePairHashValueTypeHashNodePtr::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureValueNodePtrTupleTuple {
    #[inline]
    pub unsafe fn call_value_node(
        this: *const Self,
        __key: *const tuple_2<*mut ValueNode, i32>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut TupleValueNodePtrTuple,
        __args2_4: *mut tuple_5,
    ) -> pair<HashIteratorValueNode, bool> {
        let hash = (*HashTableNodePtrValueNode::hash_function((*this).this_)).call_x_value_node(__key);
        let mut bc = HashTableNodePtrValueNode::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseValueNode>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrTuple::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseValueNode::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseValueNode::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseValueNode::__hash(nd) == hash
                            && (*HashTableNodePtrValueNode::key_eq((*this).this_)).call_y_value_node(
                                __hash_node::<HashValueTypeNodePtrValueNode, PairValueNodePtrTupleConst>::__get_value(
                                    HashNodeBaseValueNode::__upcast(nd),
                                ),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrValueNodePtrTupleHashValueTypeHashNode,
                    h = HashTableNodePtrValueNode::__construct_node_hash_piecewise_construct_t::<
                        *const tuple_2<*mut ValueNode, i32>,
                    >((*this).this_, hash, __args2, __args2_3, __args2_4)
                );
                if (*HashTableNodePtrValueNode::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableNodePtrValueNode::max_load_factor((*this).this_)
                {
                    HashTableNodePtrValueNode::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableNodePtrValueNode::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableNodePtrValueNode::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableNodePtrValueNode::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrTuple::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = HashNodeBaseValueNode::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*UniquePtrValueNodePtrTupleHashValueTypeHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseValueNode::__ptr(UniquePtrValueNodePtrTupleHashValueTypeHashNode::get(
                        &raw const h,
                    ) as *mut HashNodeBaseValueNode);
                    // fix up __bucket_list_
                    *UniquePtrTuple::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*UniquePtrValueNodePtrTupleHashValueTypeHashNode::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrTuple::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseValueNode::__hash(
                                    (*UniquePtrValueNodePtrTupleHashValueTypeHashNode::arrow(&raw const h)).base.__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseValueNode::__ptr(UniquePtrValueNodePtrTupleHashValueTypeHashNode::get(
                            &raw const h,
                        ) as *mut HashNodeBaseValueNode);
                    }
                } else {
                    (*UniquePtrValueNodePtrTupleHashValueTypeHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrValueNodePtrTupleHashValueTypeHashNode::get(&raw const h)
                        as *mut HashNodeBaseValueNode;
                }
                nd = UniquePtrValueNodePtrTupleHashValueTypeHashNode::release(&raw mut h) as *mut HashNodeBaseValueNode;
                // increment size
                let p = HashTableNodePtrValueNode::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorValueNode::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureU32HashValueTypeU32 {
    #[inline]
    pub unsafe fn call_u32___hash_value_type(
        this: *const Self,
        __key: *const u32,
        __args2: *mut pair<u32, u32>,
    ) -> PairU32HashValueTypeHashNodePtrHashIterator_4 {
        let hash = (*HashTableU32U32::hash_function((*this).this_)).call_x_u32(*__key);
        let mut bc = HashTableU32U32::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeU32U32>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_4::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeU32U32>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeU32U32>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeU32U32>::__hash(nd) == hash
                            && (*HashTableU32U32::key_eq((*this).this_)).call_y_pair_3(
                                *HashNodeU32U32::__get_value(__hash_node_base::<*mut HashNodeU32U32>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrU32HashValueTypeHashNodeU32,
                    h = HashTableU32U32::__construct_node_hash_usize_pair::<pair<u32, u32>>(
                        (*this).this_,
                        hash,
                        *__args2
                    )
                );
                if (*HashTableU32U32::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableU32U32::max_load_factor((*this).this_)
                {
                    HashTableU32U32::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableU32U32::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableU32U32::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableU32U32::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_4::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeU32U32>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrU32HashValueTypeHashNodeU32::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeU32U32>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeU32U32>::__ptr(
                        UniquePtrU32HashValueTypeHashNodeU32::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeU32U32>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_4::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrU32HashValueTypeHashNodeU32::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeU32U32>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_4::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeU32U32>::__hash((*(UniquePtrU32HashValueTypeHashNodeU32::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeU32U32>)).__next), bc)) = __hash_node_base::<*mut HashNodeU32U32>::__ptr(UniquePtrU32HashValueTypeHashNodeU32::get(&raw const h) as *mut __hash_node_base<*mut HashNodeU32U32>);
                    }
                } else {
                    (*(UniquePtrU32HashValueTypeHashNodeU32::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeU32U32>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrU32HashValueTypeHashNodeU32::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeU32U32>;
                }
                nd = UniquePtrU32HashValueTypeHashNodeU32::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeU32U32>;
                // increment size
                let p = HashTableU32U32::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairU32HashValueTypeHashNodePtrHashIterator_4::with_u1(
            __hash_iterator::<*mut HashNodeU32U32>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureFixedUInt16Array {
    #[inline]
    pub unsafe fn call_fixed_uint16_array(
        this: *const Self,
        __key: *const u32,
        __args2: *const u32,
        __args2_3: *mut HandleByteArrayFixedUInt16Array,
    ) -> PairU32HashValueTypeHashNodePtrHashIterator_7 {
        let hash = (*HashTableFixedUInt16Array::hash_function((*this).this_)).call_x_2(*__key);
        let mut bc = HashTableFixedUInt16Array::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeFixedUInt16Array>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_2::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeFixedUInt16Array>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeFixedUInt16Array>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeFixedUInt16Array>::__hash(nd) == hash
                            && (*HashTableFixedUInt16Array::key_eq((*this).this_)).call_y_pair_3(
                                *HashNodeFixedUInt16Array::__get_value(
                                    __hash_node_base::<*mut HashNodeFixedUInt16Array>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrU32HashValueTypeHashNodeFixedUInt16Array,
                    h = HashTableFixedUInt16Array::__construct_node_hash_usize::<
                        HandleByteArrayFixedUInt16Array,
                        HandleByteArrayFixedUInt16Array,
                    >((*this).this_, hash, __args2, __args2_3)
                );
                if (*HashTableFixedUInt16Array::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableFixedUInt16Array::max_load_factor((*this).this_)
                {
                    HashTableFixedUInt16Array::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableFixedUInt16Array::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableFixedUInt16Array::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableFixedUInt16Array::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_2::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeFixedUInt16Array>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*UniquePtrU32HashValueTypeHashNodeFixedUInt16Array::arrow(&raw const h)).base.__next =
                        (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeFixedUInt16Array>::__ptr(
                        UniquePtrU32HashValueTypeHashNodeFixedUInt16Array::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeFixedUInt16Array>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_2::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*UniquePtrU32HashValueTypeHashNodeFixedUInt16Array::arrow(&raw const h)).base.__next.is_null()
                    {
                        *UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_2::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeFixedUInt16Array>::__hash((*UniquePtrU32HashValueTypeHashNodeFixedUInt16Array::arrow(&raw const h)).base.__next), bc)) = __hash_node_base::<*mut HashNodeFixedUInt16Array>::__ptr(UniquePtrU32HashValueTypeHashNodeFixedUInt16Array::get(&raw const h) as *mut __hash_node_base<*mut HashNodeFixedUInt16Array>);
                    }
                } else {
                    (*UniquePtrU32HashValueTypeHashNodeFixedUInt16Array::arrow(&raw const h)).base.__next =
                        (*pn).__next;
                    (*pn).__next = UniquePtrU32HashValueTypeHashNodeFixedUInt16Array::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeFixedUInt16Array>;
                }
                nd = UniquePtrU32HashValueTypeHashNodeFixedUInt16Array::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeFixedUInt16Array>;
                // increment size
                let p = HashTableFixedUInt16Array::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairU32HashValueTypeHashNodePtrHashIterator_7::with_u1(
            __hash_iterator::<*mut HashNodeFixedUInt16Array>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureU32TupleCharacterRange {
    #[inline]
    pub unsafe fn call_u32(
        this: *const Self,
        __key: *const u32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple<*const u32>,
        __args2_4: *mut tuple_5,
    ) -> pair<HashIteratorU32HashValueTypeHashNodePtr, bool> {
        let hash = (*HashTableCharacterRange::hash_function((*this).this_)).call_x_2(*__key);
        let mut bc = HashTableCharacterRange::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseU32HashValueTypeHashNodePtr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_3::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseU32HashValueTypeHashNodePtr::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseU32HashValueTypeHashNodePtr::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseU32HashValueTypeHashNodePtr::__hash(nd) == hash
                            && (*HashTableCharacterRange::key_eq((*this).this_)).call_y_pair_3(
                                *__hash_node::<HashValueTypeCharacterRange, PairU32ConstCharacterRange>::__get_value(
                                    HashNodeBaseU32HashValueTypeHashNodePtr::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrU32HashValueTypeHashNodeCharacterRange,
                    h = HashTableCharacterRange::__construct_node_hash_piecewise_construct_t::<*const u32>(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_3,
                        __args2_4
                    )
                );
                if (*HashTableCharacterRange::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableCharacterRange::max_load_factor((*this).this_)
                {
                    HashTableCharacterRange::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableCharacterRange::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableCharacterRange::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableCharacterRange::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_3::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = HashNodeBaseU32HashValueTypeHashNodePtr::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*UniquePtrU32HashValueTypeHashNodeCharacterRange::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseU32HashValueTypeHashNodePtr::__ptr(
                        UniquePtrU32HashValueTypeHashNodeCharacterRange::get(&raw const h)
                            as *mut HashNodeBaseU32HashValueTypeHashNodePtr,
                    );
                    // fix up __bucket_list_
                    *UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_3::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*UniquePtrU32HashValueTypeHashNodeCharacterRange::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_3::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(HashNodeBaseU32HashValueTypeHashNodePtr::__hash((*UniquePtrU32HashValueTypeHashNodeCharacterRange::arrow(&raw const h)).base.__next), bc)) = HashNodeBaseU32HashValueTypeHashNodePtr::__ptr(UniquePtrU32HashValueTypeHashNodeCharacterRange::get(&raw const h) as *mut HashNodeBaseU32HashValueTypeHashNodePtr);
                    }
                } else {
                    (*UniquePtrU32HashValueTypeHashNodeCharacterRange::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrU32HashValueTypeHashNodeCharacterRange::get(&raw const h)
                        as *mut HashNodeBaseU32HashValueTypeHashNodePtr;
                }
                nd = UniquePtrU32HashValueTypeHashNodeCharacterRange::release(&raw mut h)
                    as *mut HashNodeBaseU32HashValueTypeHashNodePtr;
                // increment size
                let p = HashTableCharacterRange::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorU32HashValueTypeHashNodePtr::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureU32HashValueTypeVariableTrackerState {
    #[inline]
    pub unsafe fn call_u32___hash_value_type(
        this: *const Self,
        __key: *const u32,
        __args2: *mut pair<u32, VariableTrackerState>,
    ) -> PairU32HashValueTypeHashNodePtrHashIterator_8 {
        let hash = (*HashTableVariableTrackerState::hash_function((*this).this_)).call_x_2(*__key);
        let mut bc = HashTableVariableTrackerState::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeVariableTrackerState>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_4::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeVariableTrackerState>::__hash(nd) == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeVariableTrackerState>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeVariableTrackerState>::__hash(nd) == hash
                            && (*HashTableVariableTrackerState::key_eq((*this).this_)).call_y_u32(
                                HashNodeVariableTrackerState::__get_value(__hash_node_base::<
                                    *mut HashNodeVariableTrackerState,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrU32HashValueTypeHashNodeVariableTrackerState,
                    h = HashTableVariableTrackerState::__construct_node_hash_u32((*this).this_, hash, __args2)
                );
                if (*HashTableVariableTrackerState::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableVariableTrackerState::max_load_factor((*this).this_)
                {
                    HashTableVariableTrackerState::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableVariableTrackerState::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableVariableTrackerState::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableVariableTrackerState::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_4::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeVariableTrackerState>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*UniquePtrU32HashValueTypeHashNodeVariableTrackerState::arrow(&raw const h)).base.__next =
                        (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeVariableTrackerState>::__ptr(
                        UniquePtrU32HashValueTypeHashNodeVariableTrackerState::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeVariableTrackerState>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_4::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*UniquePtrU32HashValueTypeHashNodeVariableTrackerState::arrow(&raw const h))
                        .base
                        .__next
                        .is_null()
                    {
                        *UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_4::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeVariableTrackerState>::__hash((*UniquePtrU32HashValueTypeHashNodeVariableTrackerState::arrow(&raw const h)).base.__next), bc)) = __hash_node_base::<*mut HashNodeVariableTrackerState>::__ptr(UniquePtrU32HashValueTypeHashNodeVariableTrackerState::get(&raw const h) as *mut __hash_node_base<*mut HashNodeVariableTrackerState>);
                    }
                } else {
                    (*UniquePtrU32HashValueTypeHashNodeVariableTrackerState::arrow(&raw const h)).base.__next =
                        (*pn).__next;
                    (*pn).__next = UniquePtrU32HashValueTypeHashNodeVariableTrackerState::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeVariableTrackerState>;
                }
                nd = UniquePtrU32HashValueTypeHashNodeVariableTrackerState::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeVariableTrackerState>;
                // increment size
                let p = HashTableVariableTrackerState::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairU32HashValueTypeHashNodePtrHashIterator_8::with_u1(
            __hash_iterator::<*mut HashNodeVariableTrackerState>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureU32HashValueTypeVirtualObject {
    #[inline]
    pub unsafe fn call_u32___hash_value_type(
        this: *const Self,
        __key: *const u32,
        __args2: *mut pair<u32, *mut VirtualObject>,
    ) -> PairU32HashValueTypeHashNodePtrHashIterator_9 {
        let hash = (*HashTableVirtualObjectU32::hash_function((*this).this_)).call_x_2(*__key);
        let mut bc = HashTableVirtualObjectU32::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeVirtualObjectU32>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_5::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeVirtualObjectU32>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeVirtualObjectU32>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeVirtualObjectU32>::__hash(nd) == hash
                            && (*HashTableVirtualObjectU32::key_eq((*this).this_)).call_y_pair_3(
                                *HashNodeVirtualObjectU32::__get_value(
                                    __hash_node_base::<*mut HashNodeVirtualObjectU32>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrU32HashValueTypeHashNodeVirtualObject,
                    h = HashTableVirtualObjectU32::__construct_node_hash_u32((*this).this_, hash, __args2)
                );
                if (*HashTableVirtualObjectU32::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableVirtualObjectU32::max_load_factor((*this).this_)
                {
                    HashTableVirtualObjectU32::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableVirtualObjectU32::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableVirtualObjectU32::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableVirtualObjectU32::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_5::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeVirtualObjectU32>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*UniquePtrU32HashValueTypeHashNodeVirtualObject::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeVirtualObjectU32>::__ptr(
                        UniquePtrU32HashValueTypeHashNodeVirtualObject::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeVirtualObjectU32>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_5::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*UniquePtrU32HashValueTypeHashNodeVirtualObject::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_5::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(__hash_node_base::<*mut HashNodeVirtualObjectU32>::__hash((*UniquePtrU32HashValueTypeHashNodeVirtualObject::arrow(&raw const h)).base.__next), bc)) = __hash_node_base::<*mut HashNodeVirtualObjectU32>::__ptr(UniquePtrU32HashValueTypeHashNodeVirtualObject::get(&raw const h) as *mut __hash_node_base<*mut HashNodeVirtualObjectU32>);
                    }
                } else {
                    (*UniquePtrU32HashValueTypeHashNodeVirtualObject::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrU32HashValueTypeHashNodeVirtualObject::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeVirtualObjectU32>;
                }
                nd = UniquePtrU32HashValueTypeHashNodeVirtualObject::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeVirtualObjectU32>;
                // increment size
                let p = HashTableVirtualObjectU32::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairU32HashValueTypeHashNodePtrHashIterator_9::with_u1(
            __hash_iterator::<*mut HashNodeVirtualObjectU32>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureUsizeTupleI8 {
    #[inline]
    pub unsafe fn call_usize(
        this: *const Self,
        __key: *const usize,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple<*const usize>,
        __args2_4: *mut tuple_5,
    ) -> PairUsizeHashValueTypeHashNodePtrHashIterator_3 {
        let hash = (*HashTableI8ArrayUniquePtr::hash_function((*this).this_)).call_x_usize(*__key);
        let mut bc = HashTableI8ArrayUniquePtr::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeI8ArrayUniquePtr>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_4::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeI8ArrayUniquePtr>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeI8ArrayUniquePtr>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeI8ArrayUniquePtr>::__hash(nd) == hash
                            && (*HashTableI8ArrayUniquePtr::key_eq((*this).this_)).call_y_usize(
                                *HashNodeI8ArrayUniquePtr::__get_value(
                                    __hash_node_base::<*mut HashNodeI8ArrayUniquePtr>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrUsizeHashValueTypeHashNodeI8,
                    h = HashTableI8ArrayUniquePtr::__construct_node_hash_tuple_tuple_2::<*const usize>(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_3,
                        __args2_4
                    )
                );
                if (*HashTableI8ArrayUniquePtr::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI8ArrayUniquePtr::max_load_factor((*this).this_)
                {
                    HashTableI8ArrayUniquePtr::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI8ArrayUniquePtr::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI8ArrayUniquePtr::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI8ArrayUniquePtr::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_4::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeI8ArrayUniquePtr>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrUsizeHashValueTypeHashNodeI8::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI8ArrayUniquePtr>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeI8ArrayUniquePtr>::__ptr(
                        UniquePtrUsizeHashValueTypeHashNodeI8::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeI8ArrayUniquePtr>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_4::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrUsizeHashValueTypeHashNodeI8::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI8ArrayUniquePtr>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_4::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeI8ArrayUniquePtr>::__hash(
                                    (*(UniquePtrUsizeHashValueTypeHashNodeI8::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeI8ArrayUniquePtr>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeI8ArrayUniquePtr>::__ptr(
                            UniquePtrUsizeHashValueTypeHashNodeI8::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeI8ArrayUniquePtr>,
                        );
                    }
                } else {
                    (*(UniquePtrUsizeHashValueTypeHashNodeI8::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI8ArrayUniquePtr>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrUsizeHashValueTypeHashNodeI8::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI8ArrayUniquePtr>;
                }
                nd = UniquePtrUsizeHashValueTypeHashNodeI8::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeI8ArrayUniquePtr>;
                // increment size
                let p = HashTableI8ArrayUniquePtr::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairUsizeHashValueTypeHashNodePtrHashIterator_3::with_u1(
            __hash_iterator::<*mut HashNodeI8ArrayUniquePtr>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureUsizeHashValueTypeI8 {
    #[inline]
    pub unsafe fn call_usize___hash_value_type(
        this: *const Self,
        __key: *const usize,
        __args2: *mut pair<usize, UniquePtrI8Array>,
    ) -> PairUsizeHashValueTypeHashNodePtrHashIterator_3 {
        let hash = (*HashTableI8ArrayUniquePtr::hash_function((*this).this_)).call_x_usize(*__key);
        let mut bc = HashTableI8ArrayUniquePtr::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeI8ArrayUniquePtr>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_4::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeI8ArrayUniquePtr>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeI8ArrayUniquePtr>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeI8ArrayUniquePtr>::__hash(nd) == hash
                            && (*HashTableI8ArrayUniquePtr::key_eq((*this).this_)).call_y_usize(
                                *HashNodeI8ArrayUniquePtr::__get_value(
                                    __hash_node_base::<*mut HashNodeI8ArrayUniquePtr>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrUsizeHashValueTypeHashNodeI8,
                    h = HashTableI8ArrayUniquePtr::__construct_node_hash_usize_pair_2((*this).this_, hash, __args2)
                );
                if (*HashTableI8ArrayUniquePtr::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI8ArrayUniquePtr::max_load_factor((*this).this_)
                {
                    HashTableI8ArrayUniquePtr::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI8ArrayUniquePtr::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI8ArrayUniquePtr::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI8ArrayUniquePtr::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_4::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeI8ArrayUniquePtr>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrUsizeHashValueTypeHashNodeI8::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI8ArrayUniquePtr>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeI8ArrayUniquePtr>::__ptr(
                        UniquePtrUsizeHashValueTypeHashNodeI8::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeI8ArrayUniquePtr>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_4::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrUsizeHashValueTypeHashNodeI8::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI8ArrayUniquePtr>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_4::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeI8ArrayUniquePtr>::__hash(
                                    (*(UniquePtrUsizeHashValueTypeHashNodeI8::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeI8ArrayUniquePtr>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeI8ArrayUniquePtr>::__ptr(
                            UniquePtrUsizeHashValueTypeHashNodeI8::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeI8ArrayUniquePtr>,
                        );
                    }
                } else {
                    (*(UniquePtrUsizeHashValueTypeHashNodeI8::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI8ArrayUniquePtr>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrUsizeHashValueTypeHashNodeI8::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeI8ArrayUniquePtr>;
                }
                nd = UniquePtrUsizeHashValueTypeHashNodeI8::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeI8ArrayUniquePtr>;
                // increment size
                let p = HashTableI8ArrayUniquePtr::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairUsizeHashValueTypeHashNodePtrHashIterator_3::with_u1(
            __hash_iterator::<*mut HashNodeI8ArrayUniquePtr>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureU32Usize {
    #[inline]
    pub unsafe fn call_u32(
        this: *const Self,
        __key: *const usize,
        __args2: *mut usize,
        __args2_3: *mut u32,
    ) -> PairUsizeHashValueTypeHashNodePtrHashIterator_6 {
        let hash = (*HashTableU32ContextHash::hash_function((*this).this_)).call_x_usize_usize(*__key);
        let mut bc = HashTableU32ContextHash::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeU32Usize>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_8::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeU32Usize>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeU32Usize>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeU32Usize>::__hash(nd) == hash
                            && (*HashTableU32ContextHash::key_eq((*this).this_)).call_y_usize(
                                *HashNodeU32Usize::__get_value(__hash_node_base::<*mut HashNodeU32Usize>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrUsizeHashValueTypeHashNodeU32,
                    h = HashTableU32ContextHash::__construct_node_hash_2::<usize, u32, *mut usize, u32>(
                        (*this).this_,
                        hash,
                        *__args2,
                        *__args2_3
                    )
                );
                if (*HashTableU32ContextHash::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableU32ContextHash::max_load_factor((*this).this_)
                {
                    HashTableU32ContextHash::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableU32ContextHash::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableU32ContextHash::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableU32ContextHash::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_8::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeU32Usize>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrUsizeHashValueTypeHashNodeU32::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeU32Usize>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeU32Usize>::__ptr(
                        UniquePtrUsizeHashValueTypeHashNodeU32::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeU32Usize>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_8::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrUsizeHashValueTypeHashNodeU32::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeU32Usize>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_8::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeU32Usize>::__hash(
                                    (*(UniquePtrUsizeHashValueTypeHashNodeU32::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeU32Usize>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeU32Usize>::__ptr(
                            UniquePtrUsizeHashValueTypeHashNodeU32::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeU32Usize>,
                        );
                    }
                } else {
                    (*(UniquePtrUsizeHashValueTypeHashNodeU32::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeU32Usize>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrUsizeHashValueTypeHashNodeU32::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeU32Usize>;
                }
                nd = UniquePtrUsizeHashValueTypeHashNodeU32::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeU32Usize>;
                // increment size
                let p = HashTableU32ContextHash::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairUsizeHashValueTypeHashNodePtrHashIterator_6::with_u1(
            __hash_iterator::<*mut HashNodeU32Usize>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureVoidPtrUsize {
    #[inline]
    pub unsafe fn call_void_ptr(
        this: *const Self,
        __key: *const usize,
        __args2: *const usize,
        __args2_3: *const *mut rt::c_void,
    ) -> PairUsizeHashValueTypeHashNodePtrHashIterator_9 {
        let hash = (*HashTableVoidPtrUsize::hash_function((*this).this_)).call_x_usize(*__key);
        let mut bc = HashTableVoidPtrUsize::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeVoidPtrUsize>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_12::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeVoidPtrUsize>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeVoidPtrUsize>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeVoidPtrUsize>::__hash(nd) == hash
                            && (*HashTableVoidPtrUsize::key_eq((*this).this_)).call_y_usize(
                                *HashNodeVoidPtrUsize::__get_value(
                                    __hash_node_base::<*mut HashNodeVoidPtrUsize>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrUsizeHashValueTypeHashNodeVoid,
                    h = HashTableVoidPtrUsize::__construct_node_hash_2::<
                        usize,
                        *mut rt::c_void,
                        *const usize,
                        *const *mut rt::c_void,
                    >((*this).this_, hash, *__args2, *__args2_3)
                );
                if (*HashTableVoidPtrUsize::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableVoidPtrUsize::max_load_factor((*this).this_)
                {
                    HashTableVoidPtrUsize::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableVoidPtrUsize::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableVoidPtrUsize::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableVoidPtrUsize::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_12::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeVoidPtrUsize>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrUsizeHashValueTypeHashNodeVoid::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeVoidPtrUsize>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeVoidPtrUsize>::__ptr(
                        UniquePtrUsizeHashValueTypeHashNodeVoid::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeVoidPtrUsize>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_12::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrUsizeHashValueTypeHashNodeVoid::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeVoidPtrUsize>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_12::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeVoidPtrUsize>::__hash(
                                    (*(UniquePtrUsizeHashValueTypeHashNodeVoid::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeVoidPtrUsize>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeVoidPtrUsize>::__ptr(
                            UniquePtrUsizeHashValueTypeHashNodeVoid::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeVoidPtrUsize>,
                        );
                    }
                } else {
                    (*(UniquePtrUsizeHashValueTypeHashNodeVoid::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeVoidPtrUsize>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrUsizeHashValueTypeHashNodeVoid::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeVoidPtrUsize>;
                }
                nd = UniquePtrUsizeHashValueTypeHashNodeVoid::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeVoidPtrUsize>;
                // increment size
                let p = HashTableVoidPtrUsize::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairUsizeHashValueTypeHashNodePtrHashIterator_9::with_u1(
            __hash_iterator::<*mut HashNodeVoidPtrUsize>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureThreadId {
    #[inline]
    pub unsafe fn call_thread_id(
        this: *const Self,
        __key: *const ThreadId,
        __args2: *mut pair<ThreadId, *mut PerIsolateThreadData>,
    ) -> PairThreadIdHashValueTypeHashNodePtrHashIterator {
        let hash = (*HashTablePerIsolateThreadData::hash_function((*this).this_)).call_x_thread_id(*__key);
        let mut bc = HashTablePerIsolateThreadData::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodePerIsolateThreadData>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrThreadIdHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodePerIsolateThreadData>::__hash(nd) == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut HashNodePerIsolateThreadData>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut HashNodePerIsolateThreadData>::__hash(nd) == hash
                            && (*HashTablePerIsolateThreadData::key_eq((*this).this_)).call_y_thread_id(
                                *HashNodePerIsolateThreadData::__get_value(__hash_node_base::<
                                    *mut HashNodePerIsolateThreadData,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrThreadIdHashValueTypeHashNode,
                    h = HashTablePerIsolateThreadData::__construct_node_hash_usize_pair::<
                        pair<ThreadId, *mut PerIsolateThreadData>,
                    >((*this).this_, hash, *__args2)
                );
                if (*HashTablePerIsolateThreadData::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTablePerIsolateThreadData::max_load_factor((*this).this_)
                {
                    HashTablePerIsolateThreadData::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTablePerIsolateThreadData::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTablePerIsolateThreadData::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTablePerIsolateThreadData::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrThreadIdHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodePerIsolateThreadData>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrThreadIdHashValueTypeHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodePerIsolateThreadData>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodePerIsolateThreadData>::__ptr(
                        UniquePtrThreadIdHashValueTypeHashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodePerIsolateThreadData>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrThreadIdHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrThreadIdHashValueTypeHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodePerIsolateThreadData>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrThreadIdHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodePerIsolateThreadData>::__hash(
                                    (*(UniquePtrThreadIdHashValueTypeHashNode::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodePerIsolateThreadData>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodePerIsolateThreadData>::__ptr(
                            UniquePtrThreadIdHashValueTypeHashNode::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodePerIsolateThreadData>,
                        );
                    }
                } else {
                    (*(UniquePtrThreadIdHashValueTypeHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodePerIsolateThreadData>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrThreadIdHashValueTypeHashNode::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodePerIsolateThreadData>;
                }
                nd = UniquePtrThreadIdHashValueTypeHashNode::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodePerIsolateThreadData>;
                // increment size
                let p = HashTablePerIsolateThreadData::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairThreadIdHashValueTypeHashNodePtrHashIterator::with_u1(
            __hash_iterator::<*mut HashNodePerIsolateThreadData>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureHeapObjectTaggedUnorderedSetUniquePtr {
    #[inline]
    pub unsafe fn call_heap_object(
        this: *const Self,
        __key: *const *mut BasePage,
        __args2: *mut *mut BasePage,
        __args2_3: *mut UniquePtrHeapObjectTaggedUnorderedSet,
    ) -> PairBasePagePtrHashValueTypeHashNodePtrHashIterator {
        let hash =
            (*HashTableHeapObjectTaggedUnorderedSetUniquePtr::hash_function((*this).this_)).call_x_base_page(*__key);
        let mut bc = HashTableHeapObjectTaggedUnorderedSetUniquePtr::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeHeapObjectTaggedUnorderedSetUniquePtr>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayBasePage::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeHeapObjectTaggedUnorderedSetUniquePtr>::__hash(nd) == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeHeapObjectTaggedUnorderedSetUniquePtr>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeHeapObjectTaggedUnorderedSetUniquePtr>::__hash(nd) == hash
                            && (*HashTableHeapObjectTaggedUnorderedSetUniquePtr::key_eq((*this).this_)).call_y(
                                *HashNodeHeapObjectTaggedUnorderedSetUniquePtr::__get_value(__hash_node_base::<
                                    *mut HashNodeHeapObjectTaggedUnorderedSetUniquePtr,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrBasePagePtrHashValueTypeHashNode,
                    h = HashTableHeapObjectTaggedUnorderedSetUniquePtr::__construct_node_hash_move::<*mut BasePage>(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_3
                    )
                );
                if (*HashTableHeapObjectTaggedUnorderedSetUniquePtr::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableHeapObjectTaggedUnorderedSetUniquePtr::max_load_factor((*this).this_)
                {
                    HashTableHeapObjectTaggedUnorderedSetUniquePtr::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableHeapObjectTaggedUnorderedSetUniquePtr::size((*this).this_)).wrapping_add(1)
                                    as f32
                                    / *HashTableHeapObjectTaggedUnorderedSetUniquePtr::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableHeapObjectTaggedUnorderedSetUniquePtr::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayBasePage::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeHeapObjectTaggedUnorderedSetUniquePtr>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrBasePagePtrHashValueTypeHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeHeapObjectTaggedUnorderedSetUniquePtr>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeHeapObjectTaggedUnorderedSetUniquePtr>::__ptr(
                        UniquePtrBasePagePtrHashValueTypeHashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeHeapObjectTaggedUnorderedSetUniquePtr>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayBasePage::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrBasePagePtrHashValueTypeHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeHeapObjectTaggedUnorderedSetUniquePtr>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayBasePage::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeHeapObjectTaggedUnorderedSetUniquePtr>::__hash(
                                    (*(UniquePtrBasePagePtrHashValueTypeHashNode::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeHeapObjectTaggedUnorderedSetUniquePtr>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeHeapObjectTaggedUnorderedSetUniquePtr>::__ptr(
                            UniquePtrBasePagePtrHashValueTypeHashNode::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeHeapObjectTaggedUnorderedSetUniquePtr>,
                        );
                    }
                } else {
                    (*(UniquePtrBasePagePtrHashValueTypeHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeHeapObjectTaggedUnorderedSetUniquePtr>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrBasePagePtrHashValueTypeHashNode::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeHeapObjectTaggedUnorderedSetUniquePtr>;
                }
                nd = UniquePtrBasePagePtrHashValueTypeHashNode::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeHeapObjectTaggedUnorderedSetUniquePtr>;
                // increment size
                let p = HashTableHeapObjectTaggedUnorderedSetUniquePtr::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairBasePagePtrHashValueTypeHashNodePtrHashIterator::with_u1(
            __hash_iterator::<*mut HashNodeHeapObjectTaggedUnorderedSetUniquePtr>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureCallProbability {
    #[inline]
    pub unsafe fn call_call_probability(
        this: *const Self,
        __key: *const Builtin,
        __args2: *const Builtin,
        __args2_3: *mut CallProbability,
    ) -> PairBuiltinHashValueTypeHashNodePtrHashIterator_4 {
        let hash = (*HashTableCallProbability::hash_function((*this).this_)).call_x_builtin(*__key);
        let mut bc = HashTableCallProbability::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeCallProbability>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrBuiltinHashValueTypeHashNodePtrHashNodeBasePtrArray_4::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeCallProbability>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeCallProbability>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeCallProbability>::__hash(nd) == hash
                            && (*HashTableCallProbability::key_eq((*this).this_)).call_y_pair(
                                *HashNodeCallProbability::__get_value(
                                    __hash_node_base::<*mut HashNodeCallProbability>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrBuiltinHashValueTypeHashNodeCallProbability,
                    h = HashTableCallProbability::__construct_node_hash_2::<
                        Builtin,
                        CallProbability,
                        *const Builtin,
                        *mut CallProbability,
                    >((*this).this_, hash, *__args2, *__args2_3)
                );
                if (*HashTableCallProbability::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableCallProbability::max_load_factor((*this).this_)
                {
                    HashTableCallProbability::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableCallProbability::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableCallProbability::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableCallProbability::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrBuiltinHashValueTypeHashNodePtrHashNodeBasePtrArray_4::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn =
                        __hash_node_base::<*mut HashNodeCallProbability>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrBuiltinHashValueTypeHashNodeCallProbability::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeCallProbability>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeCallProbability>::__ptr(
                        UniquePtrBuiltinHashValueTypeHashNodeCallProbability::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeCallProbability>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrBuiltinHashValueTypeHashNodePtrHashNodeBasePtrArray_4::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrBuiltinHashValueTypeHashNodeCallProbability::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeCallProbability>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrBuiltinHashValueTypeHashNodePtrHashNodeBasePtrArray_4::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeCallProbability>::__hash(
                                    (*(UniquePtrBuiltinHashValueTypeHashNodeCallProbability::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeCallProbability>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeCallProbability>::__ptr(
                            UniquePtrBuiltinHashValueTypeHashNodeCallProbability::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeCallProbability>,
                        );
                    }
                } else {
                    (*(UniquePtrBuiltinHashValueTypeHashNodeCallProbability::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeCallProbability>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrBuiltinHashValueTypeHashNodeCallProbability::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeCallProbability>;
                }
                nd = UniquePtrBuiltinHashValueTypeHashNodeCallProbability::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeCallProbability>;
                // increment size
                let p = HashTableCallProbability::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairBuiltinHashValueTypeHashNodePtrHashIterator_4::with_u1(
            __hash_iterator::<*mut HashNodeCallProbability>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureCodeEntryAndPosition {
    #[inline]
    pub unsafe fn call_code_entry_and_position(
        this: *const Self,
        __key: *const CodeEntryAndPosition,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple<*mut CodeEntryAndPosition>,
        __args2_4: *mut tuple_5,
    ) -> PairCodeEntryAndPosition {
        let hash = (*HashTableProfileNode::hash_function((*this).this_)).call_x_code_entry_and_position(*__key);
        let mut bc = HashTableProfileNode::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeProfileNode>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrCodeEntryAndPositionHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeProfileNode>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeProfileNode>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeProfileNode>::__hash(nd) == hash
                            && (*HashTableProfileNode::key_eq((*this).this_)).call_y_code_entry_and_position(
                                HashNodeProfileNode::__get_value(
                                    __hash_node_base::<*mut HashNodeProfileNode>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrCodeEntryAndPositionHashValueTypeHashNode,
                    h = HashTableProfileNode::__construct_node_hash_tuple_tuple::<*mut CodeEntryAndPosition>(
                        (*this).this_,
                        hash,
                        *__args2,
                        *__args2_3,
                        *__args2_4
                    )
                );
                if (*HashTableProfileNode::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableProfileNode::max_load_factor((*this).this_)
                {
                    HashTableProfileNode::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableProfileNode::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableProfileNode::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableProfileNode::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrCodeEntryAndPositionHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeProfileNode>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrCodeEntryAndPositionHashValueTypeHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeProfileNode>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeProfileNode>::__ptr(
                        UniquePtrCodeEntryAndPositionHashValueTypeHashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeProfileNode>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrCodeEntryAndPositionHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrCodeEntryAndPositionHashValueTypeHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeProfileNode>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrCodeEntryAndPositionHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeProfileNode>::__hash(
                                    (*(UniquePtrCodeEntryAndPositionHashValueTypeHashNode::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeProfileNode>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeProfileNode>::__ptr(
                            UniquePtrCodeEntryAndPositionHashValueTypeHashNode::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeProfileNode>,
                        );
                    }
                } else {
                    (*(UniquePtrCodeEntryAndPositionHashValueTypeHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeProfileNode>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrCodeEntryAndPositionHashValueTypeHashNode::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeProfileNode>;
                }
                nd = UniquePtrCodeEntryAndPositionHashValueTypeHashNode::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeProfileNode>;
                // increment size
                let p = HashTableProfileNode::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairCodeEntryAndPosition::with_u1(__hash_iterator::<*mut HashNodeProfileNode>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureHeapObjectHandleTuple {
    #[inline]
    pub unsafe fn call_heap_object(
        this: *const Self,
        __key: *const Handle<HeapObject>,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple<*const Handle<HeapObject>>,
        __args2_4: *mut tuple_5,
    ) -> pair<HashIteratorHeapObjectHandleHashValueTypeHashNodePtr, bool> {
        let hash = (*HashTableUsizeHeapObject::hash_function((*this).this_)).call_x_heap_object_handle(*__key);
        let mut bc = HashTableUsizeHeapObject::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseHeapObjectHandleHashValueTypeHashNodePtr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrHandleHeapObject::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseHeapObjectHandleHashValueTypeHashNodePtr::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseHeapObjectHandleHashValueTypeHashNodePtr::__hash(nd), bc)
                                == chash)
                    {
                        if HashNodeBaseHeapObjectHandleHashValueTypeHashNodePtr::__hash(nd) == hash
                            && (*HashTableUsizeHeapObject::key_eq((*this).this_)).call_y_heap_object_handle(
                                *__hash_node::<HashValueTypeUsizeHeapObject, PairHeapObjectHandleConst>::__get_value(
                                    HashNodeBaseHeapObjectHandleHashValueTypeHashNodePtr::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrHeapObjectHandleHashValueTypeHashNode,
                    h = HashTableUsizeHeapObject::__construct_node_hash_tuple_tuple::<*const Handle<HeapObject>>(
                        (*this).this_,
                        hash,
                        *__args2,
                        *__args2_3,
                        *__args2_4
                    )
                );
                if (*HashTableUsizeHeapObject::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableUsizeHeapObject::max_load_factor((*this).this_)
                {
                    HashTableUsizeHeapObject::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableUsizeHeapObject::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableUsizeHeapObject::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableUsizeHeapObject::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrHandleHeapObject::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = HashNodeBaseHeapObjectHandleHashValueTypeHashNodePtr::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrHeapObjectHandleHashValueTypeHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseHeapObjectHandleHashValueTypeHashNodePtr))
                        .__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseHeapObjectHandleHashValueTypeHashNodePtr::__ptr(
                        UniquePtrHeapObjectHandleHashValueTypeHashNode::get(&raw const h)
                            as *mut HashNodeBaseHeapObjectHandleHashValueTypeHashNodePtr,
                    );
                    // fix up __bucket_list_
                    *UniquePtrHandleHeapObject::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrHeapObjectHandleHashValueTypeHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseHeapObjectHandleHashValueTypeHashNodePtr))
                        .__next
                        .is_null()
                    {
                        *UniquePtrHandleHeapObject::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseHeapObjectHandleHashValueTypeHashNodePtr::__hash(
                                    (*(UniquePtrHeapObjectHandleHashValueTypeHashNode::arrow(&raw const h)
                                        as *mut HashNodeBaseHeapObjectHandleHashValueTypeHashNodePtr))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseHeapObjectHandleHashValueTypeHashNodePtr::__ptr(
                            UniquePtrHeapObjectHandleHashValueTypeHashNode::get(&raw const h)
                                as *mut HashNodeBaseHeapObjectHandleHashValueTypeHashNodePtr,
                        );
                    }
                } else {
                    (*(UniquePtrHeapObjectHandleHashValueTypeHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseHeapObjectHandleHashValueTypeHashNodePtr))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrHeapObjectHandleHashValueTypeHashNode::get(&raw const h)
                        as *mut HashNodeBaseHeapObjectHandleHashValueTypeHashNodePtr;
                }
                nd = UniquePtrHeapObjectHandleHashValueTypeHashNode::release(&raw mut h)
                    as *mut HashNodeBaseHeapObjectHandleHashValueTypeHashNodePtr;
                // increment size
                let p = HashTableUsizeHeapObject::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorHeapObjectHandleHashValueTypeHashNodePtr::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureModuleHandleHashValueType {
    #[inline]
    pub unsafe fn call_module_handle_hash_value_type(
        this: *const Self,
        __key: *const Handle<Module>,
        __args2: *mut PairModuleHandleConst,
    ) -> pair<HashIteratorModuleHandleHashValueTypeHashNodePtr, bool> {
        let hash = (*HashTableUnorderedStringSet::hash_function((*this).this_)).call_x_module(*__key);
        let mut bc = HashTableUnorderedStringSet::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseModuleHandleHashValueTypeHashNodePtr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrHandleModule::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseModuleHandleHashValueTypeHashNodePtr::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseModuleHandleHashValueTypeHashNodePtr::__hash(nd), bc)
                                == chash)
                    {
                        if HashNodeBaseModuleHandleHashValueTypeHashNodePtr::__hash(nd) == hash
                            && (*HashTableUnorderedStringSet::key_eq((*this).this_)).call_y_module_handle(
                                *__hash_node::<HashValueTypeUnorderedStringSet, PairModuleHandleConst>::__get_value(
                                    HashNodeBaseModuleHandleHashValueTypeHashNodePtr::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrModuleHandleHashValueTypeHashNode,
                    h = HashTableUnorderedStringSet::__construct_node_hash_move((*this).this_, hash, __args2)
                );
                if (*HashTableUnorderedStringSet::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableUnorderedStringSet::max_load_factor((*this).this_)
                {
                    HashTableUnorderedStringSet::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableUnorderedStringSet::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableUnorderedStringSet::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableUnorderedStringSet::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrHandleModule::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn =
                        HashNodeBaseModuleHandleHashValueTypeHashNodePtr::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*UniquePtrModuleHandleHashValueTypeHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseModuleHandleHashValueTypeHashNodePtr::__ptr(
                        UniquePtrModuleHandleHashValueTypeHashNode::get(&raw const h)
                            as *mut HashNodeBaseModuleHandleHashValueTypeHashNodePtr,
                    );
                    // fix up __bucket_list_
                    *UniquePtrHandleModule::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*UniquePtrModuleHandleHashValueTypeHashNode::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrHandleModule::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseModuleHandleHashValueTypeHashNodePtr::__hash(
                                    (*UniquePtrModuleHandleHashValueTypeHashNode::arrow(&raw const h)).base.__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseModuleHandleHashValueTypeHashNodePtr::__ptr(
                            UniquePtrModuleHandleHashValueTypeHashNode::get(&raw const h)
                                as *mut HashNodeBaseModuleHandleHashValueTypeHashNodePtr,
                        );
                    }
                } else {
                    (*UniquePtrModuleHandleHashValueTypeHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrModuleHandleHashValueTypeHashNode::get(&raw const h)
                        as *mut HashNodeBaseModuleHandleHashValueTypeHashNodePtr;
                }
                nd = UniquePtrModuleHandleHashValueTypeHashNode::release(&raw mut h)
                    as *mut HashNodeBaseModuleHandleHashValueTypeHashNodePtr;
                // increment size
                let p = HashTableUnorderedStringSet::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorModuleHandleHashValueTypeHashNodePtr::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureStringHandleHashValueType {
    #[inline]
    pub unsafe fn call_string_handle_hash_value_type(
        this: *const Self,
        __key: *const Handle<String>,
        __args2: *mut PairStringHandleCell,
    ) -> pair<HashIteratorString_17, bool> {
        let hash = (*HashTableObjectHandleString::hash_function((*this).this_)).call_x_string(*__key);
        let mut bc = HashTableObjectHandleString::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseString_18>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrHandleString::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseString_18::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseString_18::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseString_18::__hash(nd) == hash
                            && (*HashTableObjectHandleString::key_eq((*this).this_)).call_y_string(
                                *__hash_node::<HashValueTypeObjectString, PairStringHandleConst>::__get_value(
                                    HashNodeBaseString_18::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrStringHandleHashValueTypeHashNode,
                    h = HashTableObjectHandleString::__construct_node_hash_string((*this).this_, hash, __args2)
                );
                if (*HashTableObjectHandleString::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableObjectHandleString::max_load_factor((*this).this_)
                {
                    HashTableObjectHandleString::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableObjectHandleString::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableObjectHandleString::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableObjectHandleString::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrHandleString::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = HashNodeBaseString_18::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*UniquePtrStringHandleHashValueTypeHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseString_18::__ptr(UniquePtrStringHandleHashValueTypeHashNode::get(
                        &raw const h,
                    ) as *mut HashNodeBaseString_18);
                    // fix up __bucket_list_
                    *UniquePtrHandleString::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*UniquePtrStringHandleHashValueTypeHashNode::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrHandleString::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseString_18::__hash(
                                    (*UniquePtrStringHandleHashValueTypeHashNode::arrow(&raw const h)).base.__next,
                                ),
                                bc,
                            ),
                        ) =
                            HashNodeBaseString_18::__ptr(UniquePtrStringHandleHashValueTypeHashNode::get(&raw const h)
                                as *mut HashNodeBaseString_18);
                    }
                } else {
                    (*UniquePtrStringHandleHashValueTypeHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next =
                        UniquePtrStringHandleHashValueTypeHashNode::get(&raw const h) as *mut HashNodeBaseString_18;
                }
                nd = UniquePtrStringHandleHashValueTypeHashNode::release(&raw mut h) as *mut HashNodeBaseString_18;
                // increment size
                let p = HashTableObjectHandleString::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorString_17::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureMemoryChunkPtrTuple {
    #[inline]
    pub unsafe fn call_memory_chunk(
        this: *const Self,
        __key: *const *mut MemoryChunk,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple<*const *mut MemoryChunk>,
        __args2_4: *mut tuple_5,
    ) -> PairMemoryChunk {
        let hash = (*HashTableUsizePairVector::hash_function((*this).this_)).call_x_memory_chunk(*__key);
        let mut bc = HashTableUsizePairVector::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeUsizePairVector>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayMemoryChunk::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeUsizePairVector>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeUsizePairVector>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeUsizePairVector>::__hash(nd) == hash
                            && (*HashTableUsizePairVector::key_eq((*this).this_)).call_y_ptr_pair_3(
                                HashNodeUsizePairVector::__get_value(
                                    __hash_node_base::<*mut HashNodeUsizePairVector>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrMemoryChunkPtrHashValueTypeHashNode,
                    h = HashTableUsizePairVector::__construct_node_hash_tuple_tuple_2::<*const *mut MemoryChunk>(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_3,
                        __args2_4
                    )
                );
                if (*HashTableUsizePairVector::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableUsizePairVector::max_load_factor((*this).this_)
                {
                    HashTableUsizePairVector::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableUsizePairVector::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableUsizePairVector::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableUsizePairVector::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayMemoryChunk::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn =
                        __hash_node_base::<*mut HashNodeUsizePairVector>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrMemoryChunkPtrHashValueTypeHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeUsizePairVector>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeUsizePairVector>::__ptr(
                        UniquePtrMemoryChunkPtrHashValueTypeHashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeUsizePairVector>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayMemoryChunk::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrMemoryChunkPtrHashValueTypeHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeUsizePairVector>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayMemoryChunk::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeUsizePairVector>::__hash(
                                    (*(UniquePtrMemoryChunkPtrHashValueTypeHashNode::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeUsizePairVector>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeUsizePairVector>::__ptr(
                            UniquePtrMemoryChunkPtrHashValueTypeHashNode::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeUsizePairVector>,
                        );
                    }
                } else {
                    (*(UniquePtrMemoryChunkPtrHashValueTypeHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeUsizePairVector>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrMemoryChunkPtrHashValueTypeHashNode::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeUsizePairVector>;
                }
                nd = UniquePtrMemoryChunkPtrHashValueTypeHashNode::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeUsizePairVector>;
                // increment size
                let p = HashTableUsizePairVector::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairMemoryChunk::with_u1(__hash_iterator::<*mut HashNodeUsizePairVector>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureMutablePagePtrMoveTuple {
    #[inline]
    pub unsafe fn call_mutable_page_ptr_move_tuple(
        this: *const Self,
        __key: *const *mut MutablePage,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple<*mut *mut MutablePage>,
        __args2_4: *mut tuple_5,
    ) -> PairMutablePagePtrHashValueTypeHashNodePtrHashIterator {
        let hash = (*HashTableIsizeMutablePage::hash_function((*this).this_)).call_x_mutable_page(*__key);
        let mut bc = HashTableIsizeMutablePage::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeIsize>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayMutablePage::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeIsize>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeIsize>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeIsize>::__hash(nd) == hash
                            && (*HashTableIsizeMutablePage::key_eq((*this).this_)).call_y(
                                *HashNodeIsize::__get_value(__hash_node_base::<*mut HashNodeIsize>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrMutablePageIsize,
                    h = HashTableIsizeMutablePage::__construct_node_hash_tuple_tuple::<*mut *mut MutablePage>(
                        (*this).this_,
                        hash,
                        *__args2,
                        *__args2_3,
                        *__args2_4
                    )
                );
                if (*HashTableIsizeMutablePage::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableIsizeMutablePage::max_load_factor((*this).this_)
                {
                    HashTableIsizeMutablePage::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableIsizeMutablePage::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableIsizeMutablePage::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableIsizeMutablePage::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayMutablePage::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeIsize>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrMutablePageIsize::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeIsize>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeIsize>::__ptr(UniquePtrMutablePageIsize::get(
                        &raw const h,
                    )
                        as *mut __hash_node_base<*mut HashNodeIsize>);
                    // fix up __bucket_list_
                    *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayMutablePage::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrMutablePageIsize::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeIsize>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayMutablePage::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeIsize>::__hash(
                                    (*(UniquePtrMutablePageIsize::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeIsize>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) =
                            __hash_node_base::<*mut HashNodeIsize>::__ptr(UniquePtrMutablePageIsize::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeIsize>);
                    }
                } else {
                    (*(UniquePtrMutablePageIsize::arrow(&raw const h) as *mut __hash_node_base<*mut HashNodeIsize>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        UniquePtrMutablePageIsize::get(&raw const h) as *mut __hash_node_base<*mut HashNodeIsize>;
                }
                nd = UniquePtrMutablePageIsize::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeIsize>;
                // increment size
                let p = HashTableIsizeMutablePage::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairMutablePagePtrHashValueTypeHashNodePtrHashIterator::with_u1(
            __hash_iterator::<*mut HashNodeIsize>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureMutablePagePtrTuple {
    #[inline]
    pub unsafe fn call_mutable_page_ptr_tuple(
        this: *const Self,
        __key: *const *mut MutablePage,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple<*const *mut MutablePage>,
        __args2_4: *mut tuple_5,
    ) -> PairMutablePagePtrHashValueTypeHashNodePtrHashIterator_2 {
        let hash = (*HashTableTypedSlots::hash_function((*this).this_)).call_x_mutable_page(*__key);
        let mut bc = HashTableTypedSlots::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeTypedSlots>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayMutablePage_2::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeTypedSlots>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeTypedSlots>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeTypedSlots>::__hash(nd) == hash
                            && (*HashTableTypedSlots::key_eq((*this).this_)).call_y(
                                *HashNodeTypedSlots::__get_value(
                                    __hash_node_base::<*mut HashNodeTypedSlots>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrMutablePageTypedSlots,
                    h = HashTableTypedSlots::__construct_node_hash_tuple_tuple_2::<*const *mut MutablePage>(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_3,
                        __args2_4
                    )
                );
                if (*HashTableTypedSlots::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableTypedSlots::max_load_factor((*this).this_)
                {
                    HashTableTypedSlots::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableTypedSlots::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableTypedSlots::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableTypedSlots::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayMutablePage_2::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeTypedSlots>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrMutablePageTypedSlots::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeTypedSlots>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeTypedSlots>::__ptr(
                        UniquePtrMutablePageTypedSlots::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeTypedSlots>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayMutablePage_2::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrMutablePageTypedSlots::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeTypedSlots>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayMutablePage_2::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeTypedSlots>::__hash(
                                    (*(UniquePtrMutablePageTypedSlots::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeTypedSlots>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeTypedSlots>::__ptr(UniquePtrMutablePageTypedSlots::get(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut HashNodeTypedSlots>);
                    }
                } else {
                    (*(UniquePtrMutablePageTypedSlots::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeTypedSlots>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrMutablePageTypedSlots::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeTypedSlots>;
                }
                nd = UniquePtrMutablePageTypedSlots::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeTypedSlots>;
                // increment size
                let p = HashTableTypedSlots::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairMutablePagePtrHashValueTypeHashNodePtrHashIterator_2::with_u1(
            __hash_iterator::<*mut HashNodeTypedSlots>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureModuleTypeIndex {
    #[inline]
    pub unsafe fn call_module_type_index(
        this: *const Self,
        __key: *const Signature<ValueType>,
        __args2: *const Signature<ValueType>,
        __args2_3: *mut ModuleTypeIndex,
    ) -> pair<HashIteratorFunctionSig, bool> {
        let hash = (*HashTableModuleTypeIndex::hash_function((*this).this_)).call_x_function_sig(__key);
        let mut bc = HashTableModuleTypeIndex::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseFunctionSig>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrSignature::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseFunctionSig::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseFunctionSig::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseFunctionSig::__hash(nd) == hash
                            && (*HashTableModuleTypeIndex::key_eq((*this).this_)).call_y_pair_4(
                                __hash_node::<HashValueTypeModuleTypeIndex, PairFunctionSigSignatureConst>::__get_value(
                                    HashNodeBaseFunctionSig::__upcast(nd),
                                ),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrFunctionSig,
                    h = HashTableModuleTypeIndex::__construct_node_hash_function_sig(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_3
                    )
                );
                if (*HashTableModuleTypeIndex::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableModuleTypeIndex::max_load_factor((*this).this_)
                {
                    HashTableModuleTypeIndex::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableModuleTypeIndex::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableModuleTypeIndex::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableModuleTypeIndex::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrSignature::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = HashNodeBaseFunctionSig::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*UniquePtrFunctionSig::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseFunctionSig::__ptr(
                        UniquePtrFunctionSig::get(&raw const h) as *mut HashNodeBaseFunctionSig
                    );
                    // fix up __bucket_list_
                    *UniquePtrSignature::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*UniquePtrFunctionSig::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrSignature::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseFunctionSig::__hash(
                                    (*UniquePtrFunctionSig::arrow(&raw const h)).base.__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseFunctionSig::__ptr(
                            UniquePtrFunctionSig::get(&raw const h) as *mut HashNodeBaseFunctionSig
                        );
                    }
                } else {
                    (*UniquePtrFunctionSig::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrFunctionSig::get(&raw const h) as *mut HashNodeBaseFunctionSig;
                }
                nd = UniquePtrFunctionSig::release(&raw mut h) as *mut HashNodeBaseFunctionSig;
                // increment size
                let p = HashTableModuleTypeIndex::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorFunctionSig::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureEphemeronHashTable {
    #[inline]
    pub unsafe fn call_ephemeron_hash_table(
        this: *const Self,
        __key: *const Tagged<EphemeronHashTable>,
        __args2: *mut PairEphemeronHashTableTaggedConst,
    ) -> pair<HashIteratorEphemeronHashTable, bool> {
        let hash = (*HashTableI32FlatHashSet::hash_function((*this).this_)).call_x_tagged(*__key);
        let mut bc = HashTableI32FlatHashSet::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseEphemeronHashTable>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayEphemeronHashTable::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseEphemeronHashTable::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseEphemeronHashTable::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseEphemeronHashTable::__hash(nd) == hash && (*HashTableI32FlatHashSet::key_eq((*this).this_)).call_y_ephemeron_hash_table(__hash_node::<HashValueTypeI32FlatHashSet, PairEphemeronHashTableTaggedConst>::__get_value(HashNodeBaseEphemeronHashTable::__upcast(nd)), *__key) {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrEphemeronHashTableTaggedHashValueTypeHashNode,
                    h = HashTableI32FlatHashSet::__construct_node_hash_usize_move::<true>((*this).this_, hash, __args2)
                );
                if (*HashTableI32FlatHashSet::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32FlatHashSet::max_load_factor((*this).this_)
                {
                    HashTableI32FlatHashSet::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32FlatHashSet::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32FlatHashSet::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32FlatHashSet::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayEphemeronHashTable::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseEphemeronHashTable::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrEphemeronHashTableTaggedHashValueTypeHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseEphemeronHashTable))
                        .__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseEphemeronHashTable::__ptr(
                        UniquePtrEphemeronHashTableTaggedHashValueTypeHashNode::get(&raw const h)
                            as *mut HashNodeBaseEphemeronHashTable,
                    );
                    // fix up __bucket_list_
                    *UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayEphemeronHashTable::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrEphemeronHashTableTaggedHashValueTypeHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseEphemeronHashTable))
                        .__next
                        .is_null()
                    {
                        *UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayEphemeronHashTable::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseEphemeronHashTable::__hash(
                                    (*(UniquePtrEphemeronHashTableTaggedHashValueTypeHashNode::arrow(&raw const h)
                                        as *mut HashNodeBaseEphemeronHashTable))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseEphemeronHashTable::__ptr(
                            UniquePtrEphemeronHashTableTaggedHashValueTypeHashNode::get(&raw const h)
                                as *mut HashNodeBaseEphemeronHashTable,
                        );
                    }
                } else {
                    (*(UniquePtrEphemeronHashTableTaggedHashValueTypeHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseEphemeronHashTable))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrEphemeronHashTableTaggedHashValueTypeHashNode::get(&raw const h)
                        as *mut HashNodeBaseEphemeronHashTable;
                }
                nd = UniquePtrEphemeronHashTableTaggedHashValueTypeHashNode::release(&raw mut h)
                    as *mut HashNodeBaseEphemeronHashTable;
                // increment size
                let p = HashTableI32FlatHashSet::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorEphemeronHashTable::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureI32FlatHashSet {
    #[inline]
    pub unsafe fn call_i32(
        this: *const Self,
        __key: *const Tagged<EphemeronHashTable>,
        __args2: *mut Tagged<EphemeronHashTable>,
        __args2_3: *mut FlatHashSetI32Allocator,
    ) -> pair<HashIteratorEphemeronHashTable, bool> {
        let hash = (*HashTableI32FlatHashSet::hash_function((*this).this_)).call_x_tagged(*__key);
        let mut bc = HashTableI32FlatHashSet::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseEphemeronHashTable>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayEphemeronHashTable::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseEphemeronHashTable::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseEphemeronHashTable::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseEphemeronHashTable::__hash(nd) == hash && (*HashTableI32FlatHashSet::key_eq((*this).this_)).call_y_ephemeron_hash_table(__hash_node::<HashValueTypeI32FlatHashSet, PairEphemeronHashTableTaggedConst>::__get_value(HashNodeBaseEphemeronHashTable::__upcast(nd)), *__key) {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrEphemeronHashTableTaggedHashValueTypeHashNode,
                    h = HashTableI32FlatHashSet::__construct_node_hash_move::<Tagged<EphemeronHashTable>>(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_3
                    )
                );
                if (*HashTableI32FlatHashSet::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32FlatHashSet::max_load_factor((*this).this_)
                {
                    HashTableI32FlatHashSet::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32FlatHashSet::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32FlatHashSet::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32FlatHashSet::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayEphemeronHashTable::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseEphemeronHashTable::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrEphemeronHashTableTaggedHashValueTypeHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseEphemeronHashTable))
                        .__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseEphemeronHashTable::__ptr(
                        UniquePtrEphemeronHashTableTaggedHashValueTypeHashNode::get(&raw const h)
                            as *mut HashNodeBaseEphemeronHashTable,
                    );
                    // fix up __bucket_list_
                    *UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayEphemeronHashTable::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrEphemeronHashTableTaggedHashValueTypeHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseEphemeronHashTable))
                        .__next
                        .is_null()
                    {
                        *UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayEphemeronHashTable::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseEphemeronHashTable::__hash(
                                    (*(UniquePtrEphemeronHashTableTaggedHashValueTypeHashNode::arrow(&raw const h)
                                        as *mut HashNodeBaseEphemeronHashTable))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseEphemeronHashTable::__ptr(
                            UniquePtrEphemeronHashTableTaggedHashValueTypeHashNode::get(&raw const h)
                                as *mut HashNodeBaseEphemeronHashTable,
                        );
                    }
                } else {
                    (*(UniquePtrEphemeronHashTableTaggedHashValueTypeHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseEphemeronHashTable))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrEphemeronHashTableTaggedHashValueTypeHashNode::get(&raw const h)
                        as *mut HashNodeBaseEphemeronHashTable;
                }
                nd = UniquePtrEphemeronHashTableTaggedHashValueTypeHashNode::release(&raw mut h)
                    as *mut HashNodeBaseEphemeronHashTable;
                // increment size
                let p = HashTableI32FlatHashSet::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorEphemeronHashTable::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureHeapObjectTaggedHashValueType {
    #[inline]
    pub unsafe fn call_heap_object_tagged_hash_value_type(
        this: *const Self,
        __key: *const TaggedHeapObject,
        __args2: *mut PairHeapObjectTaggedConstMap,
    ) -> pair<HashIteratorHeapObjectTaggedHashValueTypeHashNodePtr, bool> {
        let hash = (*HashTableMap::hash_function((*this).this_)).call_x_heap_object_tagged(*__key);
        let mut bc = HashTableMap::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseHeapObjectTaggedHashValueTypeHashNodePtr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayHeapObject_3::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseHeapObjectTaggedHashValueTypeHashNodePtr::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseHeapObjectTaggedHashValueTypeHashNodePtr::__hash(nd), bc)
                                == chash)
                    {
                        if HashNodeBaseHeapObjectTaggedHashValueTypeHashNodePtr::__hash(nd) == hash
                            && (*HashTableMap::key_eq((*this).this_)).call_y_heap_object_tagged(
                                *__hash_node::<HashValueTypeMap, PairHeapObjectTaggedConstMap>::__get_value(
                                    HashNodeBaseHeapObjectTaggedHashValueTypeHashNodePtr::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrHeapObjectTaggedHashValueTypeHashNodeMap,
                    h = HashTableMap::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableMap::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableMap::max_load_factor((*this).this_)
                {
                    HashTableMap::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableMap::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableMap::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableMap::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayHeapObject_3::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseHeapObjectTaggedHashValueTypeHashNodePtr::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrHeapObjectTaggedHashValueTypeHashNodeMap::arrow(&raw const h)
                        as *mut HashNodeBaseHeapObjectTaggedHashValueTypeHashNodePtr))
                        .__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseHeapObjectTaggedHashValueTypeHashNodePtr::__ptr(
                        UniquePtrHeapObjectTaggedHashValueTypeHashNodeMap::get(&raw const h)
                            as *mut HashNodeBaseHeapObjectTaggedHashValueTypeHashNodePtr,
                    );
                    // fix up __bucket_list_
                    *UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayHeapObject_3::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrHeapObjectTaggedHashValueTypeHashNodeMap::arrow(&raw const h)
                        as *mut HashNodeBaseHeapObjectTaggedHashValueTypeHashNodePtr))
                        .__next
                        .is_null()
                    {
                        *UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayHeapObject_3::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseHeapObjectTaggedHashValueTypeHashNodePtr::__hash(
                                    (*(UniquePtrHeapObjectTaggedHashValueTypeHashNodeMap::arrow(&raw const h)
                                        as *mut HashNodeBaseHeapObjectTaggedHashValueTypeHashNodePtr))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseHeapObjectTaggedHashValueTypeHashNodePtr::__ptr(
                            UniquePtrHeapObjectTaggedHashValueTypeHashNodeMap::get(&raw const h)
                                as *mut HashNodeBaseHeapObjectTaggedHashValueTypeHashNodePtr,
                        );
                    }
                } else {
                    (*(UniquePtrHeapObjectTaggedHashValueTypeHashNodeMap::arrow(&raw const h)
                        as *mut HashNodeBaseHeapObjectTaggedHashValueTypeHashNodePtr))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrHeapObjectTaggedHashValueTypeHashNodeMap::get(&raw const h)
                        as *mut HashNodeBaseHeapObjectTaggedHashValueTypeHashNodePtr;
                }
                nd = UniquePtrHeapObjectTaggedHashValueTypeHashNodeMap::release(&raw mut h)
                    as *mut HashNodeBaseHeapObjectTaggedHashValueTypeHashNodePtr;
                // increment size
                let p = HashTableMap::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorHeapObjectTaggedHashValueTypeHashNodePtr::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureMap {
    #[inline]
    pub unsafe fn call_map(
        this: *const Self,
        __key: *const Tagged<Map>,
        __args2: *mut PairMapTaggedConst,
    ) -> pair<HashIteratorMap, bool> {
        let hash = (*HashTableJSObjectFieldStats::hash_function((*this).this_)).call_x_tagged(*__key);
        let mut bc = HashTableJSObjectFieldStats::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseMap>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayMap::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseMap::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseMap::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseMap::__hash(nd) == hash
                            && (*HashTableJSObjectFieldStats::key_eq((*this).this_)).call_y_map(
                                *__hash_node::<HashValueTypeJSObjectFieldStats, PairMapTaggedConst>::__get_value(
                                    HashNodeBaseMap::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrMap,
                    h = HashTableJSObjectFieldStats::__construct_node_hash_usize_pair::<PairMapTaggedConst>(
                        (*this).this_,
                        hash,
                        *__args2
                    )
                );
                if (*HashTableJSObjectFieldStats::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableJSObjectFieldStats::max_load_factor((*this).this_)
                {
                    HashTableJSObjectFieldStats::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableJSObjectFieldStats::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableJSObjectFieldStats::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableJSObjectFieldStats::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayMap::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseMap::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrMap::arrow(&raw const h) as *mut HashNodeBaseMap)).__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseMap::__ptr(UniquePtrMap::get(&raw const h) as *mut HashNodeBaseMap);
                    // fix up __bucket_list_
                    *UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayMap::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrMap::arrow(&raw const h) as *mut HashNodeBaseMap)).__next.is_null() {
                        *UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayMap::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseMap::__hash(
                                    (*(UniquePtrMap::arrow(&raw const h) as *mut HashNodeBaseMap)).__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseMap::__ptr(UniquePtrMap::get(&raw const h) as *mut HashNodeBaseMap);
                    }
                } else {
                    (*(UniquePtrMap::arrow(&raw const h) as *mut HashNodeBaseMap)).__next = (*pn).__next;
                    (*pn).__next = UniquePtrMap::get(&raw const h) as *mut HashNodeBaseMap;
                }
                nd = UniquePtrMap::release(&raw mut h) as *mut HashNodeBaseMap;
                // increment size
                let p = HashTableJSObjectFieldStats::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorMap::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureFeedbackSource {
    #[inline]
    pub unsafe fn call_feedback_source(
        this: *const Self,
        __key: *const FeedbackSource,
        __args2: *mut pair<FeedbackSource, *const ProcessedFeedback>,
    ) -> PairFeedbackSourceHashValueTypeHashNodePtrHashIterator {
        let hash = (*HashTableProcessedFeedback::hash_function((*this).this_)).call_x_feedback_source(__key);
        let mut bc = HashTableProcessedFeedback::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeProcessedFeedback>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrFeedbackSourceHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeProcessedFeedback>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeProcessedFeedback>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeProcessedFeedback>::__hash(nd) == hash
                            && (*HashTableProcessedFeedback::key_eq((*this).this_)).call_y_feedback_source(
                                HashNodeProcessedFeedback::__get_value(__hash_node_base::<
                                    *mut HashNodeProcessedFeedback,
                                >::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrFeedbackSourceHashValueTypeHashNode,
                    h = HashTableProcessedFeedback::__construct_node_hash_2((*this).this_, hash, __args2)
                );
                if (*HashTableProcessedFeedback::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableProcessedFeedback::max_load_factor((*this).this_)
                {
                    HashTableProcessedFeedback::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableProcessedFeedback::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableProcessedFeedback::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableProcessedFeedback::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrFeedbackSourceHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeProcessedFeedback>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*UniquePtrFeedbackSourceHashValueTypeHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeProcessedFeedback>::__ptr(
                        UniquePtrFeedbackSourceHashValueTypeHashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeProcessedFeedback>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrFeedbackSourceHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*UniquePtrFeedbackSourceHashValueTypeHashNode::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrFeedbackSourceHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeProcessedFeedback>::__hash(
                                    (*UniquePtrFeedbackSourceHashValueTypeHashNode::arrow(&raw const h)).base.__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeProcessedFeedback>::__ptr(
                            UniquePtrFeedbackSourceHashValueTypeHashNode::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeProcessedFeedback>,
                        );
                    }
                } else {
                    (*UniquePtrFeedbackSourceHashValueTypeHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrFeedbackSourceHashValueTypeHashNode::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeProcessedFeedback>;
                }
                nd = UniquePtrFeedbackSourceHashValueTypeHashNode::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeProcessedFeedback>;
                // increment size
                let p = HashTableProcessedFeedback::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairFeedbackSourceHashValueTypeHashNodePtrHashIterator::with_u1(
            __hash_iterator::<*mut HashNodeProcessedFeedback>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureNodePtrZoneVector {
    #[inline]
    pub unsafe fn call_node(
        this: *const Self,
        __key: *const *mut Node,
        __args2: *mut *mut Node,
        __args2_3: *mut ZoneVector<*mut Node>,
    ) -> pair<HashIteratorNodePtrHashValueTypeHashNodePtr, bool> {
        let hash = (*HashTableNodePtrZoneVector::hash_function((*this).this_)).call_x_ptr::<Node>(*__key);
        let mut bc = HashTableNodePtrZoneVector::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseNodePtrHashValueTypeHashNodePtr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayNode_3::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseNodePtrHashValueTypeHashNodePtr::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseNodePtrHashValueTypeHashNodePtr::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseNodePtrHashValueTypeHashNodePtr::__hash(nd) == hash
                            && (*HashTableNodePtrZoneVector::key_eq((*this).this_)).call_y_ptr_pair_3(
                                __hash_node::<HashValueTypeNodePtrZoneVector, PairNodePtrConst>::__get_value(
                                    HashNodeBaseNodePtrHashValueTypeHashNodePtr::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrNodePtrHashValueTypeHashNodeNode,
                    h = HashTableNodePtrZoneVector::__construct_node_hash_ref((*this).this_, hash, __args2, __args2_3)
                );
                if (*HashTableNodePtrZoneVector::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableNodePtrZoneVector::max_load_factor((*this).this_)
                {
                    HashTableNodePtrZoneVector::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableNodePtrZoneVector::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableNodePtrZoneVector::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableNodePtrZoneVector::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayNode_3::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseNodePtrHashValueTypeHashNodePtr::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*UniquePtrNodePtrHashValueTypeHashNodeNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseNodePtrHashValueTypeHashNodePtr::__ptr(
                        UniquePtrNodePtrHashValueTypeHashNodeNode::get(&raw const h)
                            as *mut HashNodeBaseNodePtrHashValueTypeHashNodePtr,
                    );
                    // fix up __bucket_list_
                    *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayNode_3::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*UniquePtrNodePtrHashValueTypeHashNodeNode::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayNode_3::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseNodePtrHashValueTypeHashNodePtr::__hash(
                                    (*UniquePtrNodePtrHashValueTypeHashNodeNode::arrow(&raw const h)).base.__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseNodePtrHashValueTypeHashNodePtr::__ptr(
                            UniquePtrNodePtrHashValueTypeHashNodeNode::get(&raw const h)
                                as *mut HashNodeBaseNodePtrHashValueTypeHashNodePtr,
                        );
                    }
                } else {
                    (*UniquePtrNodePtrHashValueTypeHashNodeNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrNodePtrHashValueTypeHashNodeNode::get(&raw const h)
                        as *mut HashNodeBaseNodePtrHashValueTypeHashNodePtr;
                }
                nd = UniquePtrNodePtrHashValueTypeHashNodeNode::release(&raw mut h)
                    as *mut HashNodeBaseNodePtrHashValueTypeHashNodePtr;
                // increment size
                let p = HashTableNodePtrZoneVector::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorNodePtrHashValueTypeHashNodePtr::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosurePropertyAccessTarget {
    #[inline]
    pub unsafe fn call_property_access_target(
        this: *const Self,
        __key: *const PropertyAccessTarget,
        __args2: *mut pair<PropertyAccessTarget, PropertyAccessInfo>,
    ) -> PairPropertyAccessTargetHashValueTypeHashNodePtrHashIterator {
        let hash = (*HashTablePropertyAccessInfo::hash_function((*this).this_)).call_x_property_access_target(__key);
        let mut bc = HashTablePropertyAccessInfo::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodePropertyAccessInfo>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrPropertyAccessTargetHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodePropertyAccessInfo>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodePropertyAccessInfo>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodePropertyAccessInfo>::__hash(nd) == hash
                            && (*HashTablePropertyAccessInfo::key_eq((*this).this_)).call_y_property_access_target(
                                HashNodePropertyAccessInfo::__get_value(__hash_node_base::<
                                    *mut HashNodePropertyAccessInfo,
                                >::__upcast(nd)),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrPropertyAccessTargetHashValueTypeHashNode,
                    h = HashTablePropertyAccessInfo::__construct_node_hash_pair((*this).this_, hash, __args2)
                );
                if (*HashTablePropertyAccessInfo::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTablePropertyAccessInfo::max_load_factor((*this).this_)
                {
                    HashTablePropertyAccessInfo::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTablePropertyAccessInfo::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTablePropertyAccessInfo::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTablePropertyAccessInfo::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrPropertyAccessTargetHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodePropertyAccessInfo>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*UniquePtrPropertyAccessTargetHashValueTypeHashNode::arrow(&raw const h)).base.__next =
                        (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodePropertyAccessInfo>::__ptr(
                        UniquePtrPropertyAccessTargetHashValueTypeHashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodePropertyAccessInfo>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrPropertyAccessTargetHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*UniquePtrPropertyAccessTargetHashValueTypeHashNode::arrow(&raw const h)).base.__next.is_null()
                    {
                        *UniquePtrPropertyAccessTargetHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodePropertyAccessInfo>::__hash(
                                    (*UniquePtrPropertyAccessTargetHashValueTypeHashNode::arrow(&raw const h))
                                        .base
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodePropertyAccessInfo>::__ptr(
                            UniquePtrPropertyAccessTargetHashValueTypeHashNode::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodePropertyAccessInfo>,
                        );
                    }
                } else {
                    (*UniquePtrPropertyAccessTargetHashValueTypeHashNode::arrow(&raw const h)).base.__next =
                        (*pn).__next;
                    (*pn).__next = UniquePtrPropertyAccessTargetHashValueTypeHashNode::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodePropertyAccessInfo>;
                }
                nd = UniquePtrPropertyAccessTargetHashValueTypeHashNode::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodePropertyAccessInfo>;
                // increment size
                let p = HashTablePropertyAccessInfo::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairPropertyAccessTargetHashValueTypeHashNodePtrHashIterator::with_u1(
            __hash_iterator::<*mut HashNodePropertyAccessInfo>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureRpoNumber {
    #[inline]
    pub unsafe fn call_rpo_number(
        this: *const Self,
        __key: *const RpoNumber,
        __args2: *mut PairRpoNumberConst,
    ) -> pair<HashIteratorRpoNumber, bool> {
        let hash = (*HashTableGapJumpRecordRecord::hash_function((*this).this_)).call_x_rpo_number(*__key);
        let mut bc = HashTableGapJumpRecordRecord::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseRpoNumber>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrRpoNumberHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseRpoNumber::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseRpoNumber::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseRpoNumber::__hash(nd) == hash
                            && (*HashTableGapJumpRecordRecord::key_eq((*this).this_)).call_y_rpo_number(
                                __hash_node::<HashValueTypeGapJumpRecordRecord, PairRpoNumberConst>::__get_value(
                                    HashNodeBaseRpoNumber::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrRpoNumberHashValueTypeHashNode,
                    h = HashTableGapJumpRecordRecord::__construct_node_hash_pair((*this).this_, hash, __args2)
                );
                if (*HashTableGapJumpRecordRecord::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableGapJumpRecordRecord::max_load_factor((*this).this_)
                {
                    HashTableGapJumpRecordRecord::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableGapJumpRecordRecord::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableGapJumpRecordRecord::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableGapJumpRecordRecord::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrRpoNumberHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseRpoNumber::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*UniquePtrRpoNumberHashValueTypeHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseRpoNumber::__ptr(UniquePtrRpoNumberHashValueTypeHashNode::get(
                        &raw const h,
                    ) as *mut HashNodeBaseRpoNumber);
                    // fix up __bucket_list_
                    *UniquePtrRpoNumberHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*UniquePtrRpoNumberHashValueTypeHashNode::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrRpoNumberHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseRpoNumber::__hash(
                                    (*UniquePtrRpoNumberHashValueTypeHashNode::arrow(&raw const h)).base.__next,
                                ),
                                bc,
                            ),
                        ) =
                            HashNodeBaseRpoNumber::__ptr(UniquePtrRpoNumberHashValueTypeHashNode::get(&raw const h)
                                as *mut HashNodeBaseRpoNumber);
                    }
                } else {
                    (*UniquePtrRpoNumberHashValueTypeHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next =
                        UniquePtrRpoNumberHashValueTypeHashNode::get(&raw const h) as *mut HashNodeBaseRpoNumber;
                }
                nd = UniquePtrRpoNumberHashValueTypeHashNode::release(&raw mut h) as *mut HashNodeBaseRpoNumber;
                // increment size
                let p = HashTableGapJumpRecordRecord::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorRpoNumber::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureOpIndexHashValueType {
    #[inline]
    pub unsafe fn call_op_index_hash_value_type(
        this: *const Self,
        __key: *const OpIndex,
        __args2: *mut pair<OpIndex, BaseData>,
    ) -> PairOpIndexHashValueTypeHashNodePtrHashIterator_2 {
        let hash = (*HashTableBaseData::hash_function((*this).this_)).call_x_2(*__key);
        let mut bc = HashTableBaseData::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeBaseData>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrOpIndexHashValueTypeHashNodePtrHashNodeBasePtrArray_4::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeBaseData>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeBaseData>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeBaseData>::__hash(nd) == hash
                            && (*HashTableBaseData::key_eq((*this).this_)).call_y_op_index(
                                HashNodeBaseData::__get_value(__hash_node_base::<*mut HashNodeBaseData>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrOpIndexHashValueTypeHashNodeBaseData,
                    h = HashTableBaseData::__construct_node_hash_pair((*this).this_, hash, __args2)
                );
                if (*HashTableBaseData::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableBaseData::max_load_factor((*this).this_)
                {
                    HashTableBaseData::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableBaseData::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableBaseData::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableBaseData::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrOpIndexHashValueTypeHashNodePtrHashNodeBasePtrArray_4::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeBaseData>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*UniquePtrOpIndexHashValueTypeHashNodeBaseData::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeBaseData>::__ptr(
                        UniquePtrOpIndexHashValueTypeHashNodeBaseData::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeBaseData>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrOpIndexHashValueTypeHashNodePtrHashNodeBasePtrArray_4::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*UniquePtrOpIndexHashValueTypeHashNodeBaseData::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrOpIndexHashValueTypeHashNodePtrHashNodeBasePtrArray_4::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeBaseData>::__hash(
                                    (*UniquePtrOpIndexHashValueTypeHashNodeBaseData::arrow(&raw const h)).base.__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeBaseData>::__ptr(
                            UniquePtrOpIndexHashValueTypeHashNodeBaseData::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeBaseData>,
                        );
                    }
                } else {
                    (*UniquePtrOpIndexHashValueTypeHashNodeBaseData::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrOpIndexHashValueTypeHashNodeBaseData::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeBaseData>;
                }
                nd = UniquePtrOpIndexHashValueTypeHashNodeBaseData::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeBaseData>;
                // increment size
                let p = HashTableBaseData::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairOpIndexHashValueTypeHashNodePtrHashIterator_2::with_u1(
            __hash_iterator::<*mut HashNodeBaseData>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureWasmMemoryAddress {
    #[inline]
    pub unsafe fn call_wasm_memory_address(
        this: *const Self,
        __key: *const WasmMemoryAddress,
        __args2: *mut pair<WasmMemoryAddress, SnapshotTableKeyKeyDataOpIndex_2>,
    ) -> PairWasmMemoryAddressHashValueTypeHashNodePtrHashIterator {
        let hash = (*HashTableOpIndexSnapshotTableKey::hash_function((*this).this_)).call_x_3(__key);
        let mut bc = HashTableOpIndexSnapshotTableKey::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeOpIndexSnapshotTableKey>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrWasmMemoryAddressHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeOpIndexSnapshotTableKey>::__hash(nd) == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeOpIndexSnapshotTableKey>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeOpIndexSnapshotTableKey>::__hash(nd) == hash
                            && (*HashTableOpIndexSnapshotTableKey::key_eq((*this).this_)).call_y_wasm_memory_address(
                                HashNodeOpIndexSnapshotTableKey::__get_value(__hash_node_base::<
                                    *mut HashNodeOpIndexSnapshotTableKey,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrWasmMemoryAddressHashValueTypeHashNode,
                    h = HashTableOpIndexSnapshotTableKey::__construct_node_hash_2((*this).this_, hash, __args2)
                );
                if (*HashTableOpIndexSnapshotTableKey::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableOpIndexSnapshotTableKey::max_load_factor((*this).this_)
                {
                    HashTableOpIndexSnapshotTableKey::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableOpIndexSnapshotTableKey::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableOpIndexSnapshotTableKey::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableOpIndexSnapshotTableKey::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrWasmMemoryAddressHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeOpIndexSnapshotTableKey>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*UniquePtrWasmMemoryAddressHashValueTypeHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeOpIndexSnapshotTableKey>::__ptr(
                        UniquePtrWasmMemoryAddressHashValueTypeHashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeOpIndexSnapshotTableKey>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrWasmMemoryAddressHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*UniquePtrWasmMemoryAddressHashValueTypeHashNode::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrWasmMemoryAddressHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeOpIndexSnapshotTableKey>::__hash(
                                    (*UniquePtrWasmMemoryAddressHashValueTypeHashNode::arrow(&raw const h)).base.__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeOpIndexSnapshotTableKey>::__ptr(
                            UniquePtrWasmMemoryAddressHashValueTypeHashNode::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeOpIndexSnapshotTableKey>,
                        );
                    }
                } else {
                    (*UniquePtrWasmMemoryAddressHashValueTypeHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrWasmMemoryAddressHashValueTypeHashNode::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeOpIndexSnapshotTableKey>;
                }
                nd = UniquePtrWasmMemoryAddressHashValueTypeHashNode::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeOpIndexSnapshotTableKey>;
                // increment size
                let p = HashTableOpIndexSnapshotTableKey::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairWasmMemoryAddressHashValueTypeHashNodePtrHashIterator::with_u1(
            __hash_iterator::<*mut HashNodeOpIndexSnapshotTableKey>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureInlinedAllocationPtrHashValueType {
    #[inline]
    pub unsafe fn call_inlined_allocation(
        this: *const Self,
        __key: *const *mut InlinedAllocation,
        __args2: *mut pair<*mut InlinedAllocation, *mut ZoneUnorderedSetInlinedAllocation>,
    ) -> PairInlinedAllocationPtrHashValueTypeHashNodePtrHashIterator {
        let hash = (*HashTableInlinedAllocationPtrZoneUnorderedSetPtr::hash_function((*this).this_))
            .call_x_ptr::<InlinedAllocation>(*__key);
        let mut bc = HashTableInlinedAllocationPtrZoneUnorderedSetPtr::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeInlinedAllocation>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayInlinedAllocation::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeInlinedAllocation>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeInlinedAllocation>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeInlinedAllocation>::__hash(nd) == hash
                            && (*HashTableInlinedAllocationPtrZoneUnorderedSetPtr::key_eq((*this).this_)).call_y(
                                *HashNodeInlinedAllocation::__get_value(__hash_node_base::<
                                    *mut HashNodeInlinedAllocation,
                                >::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrInlinedAllocationPtrHashValueTypeHashNode,
                    h = HashTableInlinedAllocationPtrZoneUnorderedSetPtr::__construct_node_hash_move(
                        (*this).this_,
                        hash,
                        __args2
                    )
                );
                if (*HashTableInlinedAllocationPtrZoneUnorderedSetPtr::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableInlinedAllocationPtrZoneUnorderedSetPtr::max_load_factor((*this).this_)
                {
                    HashTableInlinedAllocationPtrZoneUnorderedSetPtr::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableInlinedAllocationPtrZoneUnorderedSetPtr::size((*this).this_)).wrapping_add(1)
                                    as f32
                                    / *HashTableInlinedAllocationPtrZoneUnorderedSetPtr::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableInlinedAllocationPtrZoneUnorderedSetPtr::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayInlinedAllocation::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeInlinedAllocation>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*UniquePtrInlinedAllocationPtrHashValueTypeHashNode::arrow(&raw const h)).base.__next =
                        (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeInlinedAllocation>::__ptr(
                        UniquePtrInlinedAllocationPtrHashValueTypeHashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeInlinedAllocation>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayInlinedAllocation::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*UniquePtrInlinedAllocationPtrHashValueTypeHashNode::arrow(&raw const h)).base.__next.is_null()
                    {
                        *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayInlinedAllocation::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeInlinedAllocation>::__hash(
                                    (*UniquePtrInlinedAllocationPtrHashValueTypeHashNode::arrow(&raw const h))
                                        .base
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeInlinedAllocation>::__ptr(
                            UniquePtrInlinedAllocationPtrHashValueTypeHashNode::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeInlinedAllocation>,
                        );
                    }
                } else {
                    (*UniquePtrInlinedAllocationPtrHashValueTypeHashNode::arrow(&raw const h)).base.__next =
                        (*pn).__next;
                    (*pn).__next = UniquePtrInlinedAllocationPtrHashValueTypeHashNode::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeInlinedAllocation>;
                }
                nd = UniquePtrInlinedAllocationPtrHashValueTypeHashNode::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeInlinedAllocation>;
                // increment size
                let p = HashTableInlinedAllocationPtrZoneUnorderedSetPtr::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairInlinedAllocationPtrHashValueTypeHashNodePtrHashIterator::with_u1(
            __hash_iterator::<*mut HashNodeInlinedAllocation>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureBytecode {
    #[inline]
    pub unsafe fn call_bytecode(
        this: *const Self,
        __key: *const Bytecode,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple<*const Bytecode>,
        __args2_4: *mut tuple_5,
    ) -> PairBytecode {
        let hash = (*HashTableBytecodeSequenceNode::hash_function((*this).this_)).call_x_bytecode(*__key);
        let mut bc = HashTableBytecodeSequenceNode::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeBytecodeSequenceNode>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrBytecodeHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeBytecodeSequenceNode>::__hash(nd) == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeBytecodeSequenceNode>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeBytecodeSequenceNode>::__hash(nd) == hash
                            && (*HashTableBytecodeSequenceNode::key_eq((*this).this_)).call_y_bytecode(
                                *HashNodeBytecodeSequenceNode::__get_value(__hash_node_base::<
                                    *mut HashNodeBytecodeSequenceNode,
                                >::__upcast(
                                    nd
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrBytecodeHashValueTypeHashNode,
                    h = HashTableBytecodeSequenceNode::__construct_node_hash_tuple_tuple_2::<*const Bytecode>(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_3,
                        __args2_4
                    )
                );
                if (*HashTableBytecodeSequenceNode::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableBytecodeSequenceNode::max_load_factor((*this).this_)
                {
                    HashTableBytecodeSequenceNode::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableBytecodeSequenceNode::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableBytecodeSequenceNode::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableBytecodeSequenceNode::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrBytecodeHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeBytecodeSequenceNode>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrBytecodeHashValueTypeHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeBytecodeSequenceNode>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeBytecodeSequenceNode>::__ptr(
                        UniquePtrBytecodeHashValueTypeHashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeBytecodeSequenceNode>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrBytecodeHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrBytecodeHashValueTypeHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeBytecodeSequenceNode>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrBytecodeHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeBytecodeSequenceNode>::__hash(
                                    (*(UniquePtrBytecodeHashValueTypeHashNode::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeBytecodeSequenceNode>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeBytecodeSequenceNode>::__ptr(
                            UniquePtrBytecodeHashValueTypeHashNode::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeBytecodeSequenceNode>,
                        );
                    }
                } else {
                    (*(UniquePtrBytecodeHashValueTypeHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeBytecodeSequenceNode>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrBytecodeHashValueTypeHashNode::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeBytecodeSequenceNode>;
                }
                nd = UniquePtrBytecodeHashValueTypeHashNode::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeBytecodeSequenceNode>;
                // increment size
                let p = HashTableBytecodeSequenceNode::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairBytecode::with_u1(__hash_iterator::<*mut HashNodeBytecodeSequenceNode>::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureImportWrapperCacheKey {
    #[inline]
    pub unsafe fn call_import_wrapper_cache_key(
        this: *const Self,
        __key: *const ImportWrapperCacheKey,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple<*const ImportWrapperCacheKey>,
        __args2_4: *mut tuple_5,
    ) -> pair<HashIteratorImportWrapperCacheKey, bool> {
        let hash = (*HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::hash_function((*this).this_))
            .call_x_import_wrapper_cache_key(__key);
        let mut bc = HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseImportWrapperCacheKey>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrImportWrapperCacheKeyHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseImportWrapperCacheKey::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseImportWrapperCacheKey::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseImportWrapperCacheKey::__hash(nd) == hash
                            && (*HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::key_eq((*this).this_))
                                .call_y_pair_4(
                                    __hash_node::<
                                        HashValueTypeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
                                        PairImportWrapperCacheKey,
                                    >::__get_value(
                                        HashNodeBaseImportWrapperCacheKey::__upcast(nd)
                                    ),
                                    __key,
                                )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrImportWrapperCacheKeyHashValueTypeHashNode,
                    h = HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::__construct_node_hash_tuple_tuple_2::<
                        *const ImportWrapperCacheKey,
                    >((*this).this_, hash, __args2, __args2_3, __args2_4)
                );
                if (*HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32
                        * *HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::max_load_factor((*this).this_)
                {
                    HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::size((*this).this_))
                                    .wrapping_add(1) as f32
                                    / *HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::max_load_factor(
                                        (*this).this_,
                                    ),
                            ),
                        )),
                    );
                    bc = HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrImportWrapperCacheKeyHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseImportWrapperCacheKey::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrImportWrapperCacheKeyHashValueTypeHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseImportWrapperCacheKey))
                        .__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseImportWrapperCacheKey::__ptr(
                        UniquePtrImportWrapperCacheKeyHashValueTypeHashNode::get(&raw const h)
                            as *mut HashNodeBaseImportWrapperCacheKey,
                    );
                    // fix up __bucket_list_
                    *UniquePtrImportWrapperCacheKeyHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrImportWrapperCacheKeyHashValueTypeHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseImportWrapperCacheKey))
                        .__next
                        .is_null()
                    {
                        *UniquePtrImportWrapperCacheKeyHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseImportWrapperCacheKey::__hash(
                                    (*(UniquePtrImportWrapperCacheKeyHashValueTypeHashNode::arrow(&raw const h)
                                        as *mut HashNodeBaseImportWrapperCacheKey))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseImportWrapperCacheKey::__ptr(
                            UniquePtrImportWrapperCacheKeyHashValueTypeHashNode::get(&raw const h)
                                as *mut HashNodeBaseImportWrapperCacheKey,
                        );
                    }
                } else {
                    (*(UniquePtrImportWrapperCacheKeyHashValueTypeHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseImportWrapperCacheKey))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrImportWrapperCacheKeyHashValueTypeHashNode::get(&raw const h)
                        as *mut HashNodeBaseImportWrapperCacheKey;
                }
                nd = UniquePtrImportWrapperCacheKeyHashValueTypeHashNode::release(&raw mut h)
                    as *mut HashNodeBaseImportWrapperCacheKey;
                // increment size
                let p = HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorImportWrapperCacheKey::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureNativeModulePtrHashValueType {
    #[inline]
    pub unsafe fn call_native_module(
        this: *const Self,
        __key: *const *mut NativeModule,
        __args2: *mut pair<*mut NativeModule, UniquePtrNativeModuleInfo>,
    ) -> PairNativeModulePtrHashValueTypeHashNodePtrHashIterator {
        let hash = (*HashTableNativeModuleInfo::hash_function((*this).this_)).call_x(*__key);
        let mut bc = HashTableNativeModuleInfo::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeNativeModuleInfo>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayNativeModule::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeNativeModuleInfo>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeNativeModuleInfo>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeNativeModuleInfo>::__hash(nd) == hash
                            && (*HashTableNativeModuleInfo::key_eq((*this).this_)).call_y(
                                *HashNodeNativeModuleInfo::__get_value(
                                    __hash_node_base::<*mut HashNodeNativeModuleInfo>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrNativeModulePtrHashValueTypeHashNodeNativeModuleInfo,
                    h = HashTableNativeModuleInfo::__construct_node_hash_usize_pair_2((*this).this_, hash, __args2)
                );
                if (*HashTableNativeModuleInfo::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableNativeModuleInfo::max_load_factor((*this).this_)
                {
                    HashTableNativeModuleInfo::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableNativeModuleInfo::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableNativeModuleInfo::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableNativeModuleInfo::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayNativeModule::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeNativeModuleInfo>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(UniquePtrNativeModulePtrHashValueTypeHashNodeNativeModuleInfo::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeNativeModuleInfo>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeNativeModuleInfo>::__ptr(
                        UniquePtrNativeModulePtrHashValueTypeHashNodeNativeModuleInfo::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeNativeModuleInfo>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayNativeModule::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrNativeModulePtrHashValueTypeHashNodeNativeModuleInfo::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeNativeModuleInfo>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayNativeModule::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeNativeModuleInfo>::__hash(
                                    (*(UniquePtrNativeModulePtrHashValueTypeHashNodeNativeModuleInfo::arrow(
                                        &raw const h,
                                    )
                                        as *mut __hash_node_base<*mut HashNodeNativeModuleInfo>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeNativeModuleInfo>::__ptr(
                            UniquePtrNativeModulePtrHashValueTypeHashNodeNativeModuleInfo::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeNativeModuleInfo>,
                        );
                    }
                } else {
                    (*(UniquePtrNativeModulePtrHashValueTypeHashNodeNativeModuleInfo::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeNativeModuleInfo>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrNativeModulePtrHashValueTypeHashNodeNativeModuleInfo::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeNativeModuleInfo>;
                }
                nd = UniquePtrNativeModulePtrHashValueTypeHashNodeNativeModuleInfo::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeNativeModuleInfo>;
                // increment size
                let p = HashTableNativeModuleInfo::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairNativeModulePtrHashValueTypeHashNodePtrHashIterator::with_u1(
            __hash_iterator::<*mut HashNodeNativeModuleInfo>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureStackEntryWrapperCacheKey {
    #[inline]
    pub unsafe fn call_stack_entry_wrapper_cache_key(
        this: *const Self,
        __key: *const StackEntryWrapperCacheKey,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple<*const StackEntryWrapperCacheKey>,
        __args2_4: *mut tuple_5,
    ) -> pair<HashIteratorStackEntryWrapperCacheKey, bool> {
        let hash = (*HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::hash_function((*this).this_))
            .call_x_stack_entry_wrapper_cache_key(__key);
        let mut bc = HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseStackEntryWrapperCacheKey>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrStackEntryWrapperCacheKeyHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseStackEntryWrapperCacheKey::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseStackEntryWrapperCacheKey::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseStackEntryWrapperCacheKey::__hash(nd) == hash
                            && (*HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::key_eq((*this).this_))
                                .call_y_stack_entry_wrapper_cache_key(
                                    __hash_node::<
                                        HashValueTypeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
                                        PairStackEntryWrapperCacheKey,
                                    >::__get_value(
                                        HashNodeBaseStackEntryWrapperCacheKey::__upcast(nd)
                                    ),
                                    *__key,
                                )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrStackEntryWrapperCacheKeyHashValueTypeHashNode,
                    h = HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::__construct_node_hash_tuple_tuple_2::<
                        *const StackEntryWrapperCacheKey,
                    >((*this).this_, hash, __args2, __args2_3, __args2_4)
                );
                if (*HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::size((*this).this_)).wrapping_add(1)
                    as f32
                    > bc as f32
                        * *HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::max_load_factor((*this).this_)
                {
                    HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::size((*this).this_))
                                    .wrapping_add(1) as f32
                                    / *HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::max_load_factor(
                                        (*this).this_,
                                    ),
                            ),
                        )),
                    );
                    bc = HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrStackEntryWrapperCacheKeyHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseStackEntryWrapperCacheKey::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrStackEntryWrapperCacheKeyHashValueTypeHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseStackEntryWrapperCacheKey))
                        .__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseStackEntryWrapperCacheKey::__ptr(
                        UniquePtrStackEntryWrapperCacheKeyHashValueTypeHashNode::get(&raw const h)
                            as *mut HashNodeBaseStackEntryWrapperCacheKey,
                    );
                    // fix up __bucket_list_
                    *UniquePtrStackEntryWrapperCacheKeyHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrStackEntryWrapperCacheKeyHashValueTypeHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseStackEntryWrapperCacheKey))
                        .__next
                        .is_null()
                    {
                        *UniquePtrStackEntryWrapperCacheKeyHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseStackEntryWrapperCacheKey::__hash(
                                    (*(UniquePtrStackEntryWrapperCacheKeyHashValueTypeHashNode::arrow(&raw const h)
                                        as *mut HashNodeBaseStackEntryWrapperCacheKey))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseStackEntryWrapperCacheKey::__ptr(
                            UniquePtrStackEntryWrapperCacheKeyHashValueTypeHashNode::get(&raw const h)
                                as *mut HashNodeBaseStackEntryWrapperCacheKey,
                        );
                    }
                } else {
                    (*(UniquePtrStackEntryWrapperCacheKeyHashValueTypeHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseStackEntryWrapperCacheKey))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrStackEntryWrapperCacheKeyHashValueTypeHashNode::get(&raw const h)
                        as *mut HashNodeBaseStackEntryWrapperCacheKey;
                }
                nd = UniquePtrStackEntryWrapperCacheKeyHashValueTypeHashNode::release(&raw mut h)
                    as *mut HashNodeBaseStackEntryWrapperCacheKey;
                // increment size
                let p = HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorStackEntryWrapperCacheKey::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureStackFrame {
    #[inline]
    pub unsafe fn call_stack_frame(
        this: *const Self,
        __key: *const CachedStackFrameKey,
        __args2: *mut CachedStackFrameKey,
        __args2_3: *mut shared_ptr<StackFrame>,
    ) -> pair<HashIteratorCachedStackFrameKey, bool> {
        let hash = (*HashTableStackFrame::hash_function((*this).this_)).call_x_cached_stack_frame_key(*__key);
        let mut bc = HashTableStackFrame::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseCachedStackFrameKey>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrCachedStackFrameKeyHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseCachedStackFrameKey::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseCachedStackFrameKey::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseCachedStackFrameKey::__hash(nd) == hash
                            && (*HashTableStackFrame::key_eq((*this).this_)).call_y_cached_stack_frame_key(
                                __hash_node::<HashValueTypeStackFrame, PairCachedStackFrameKeyConst>::__get_value(
                                    HashNodeBaseCachedStackFrameKey::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrCachedStackFrameKeyHashValueTypeHashNode,
                    h = HashTableStackFrame::__construct_node_hash_shared_ptr_ref(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_3
                    )
                );
                if (*HashTableStackFrame::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableStackFrame::max_load_factor((*this).this_)
                {
                    HashTableStackFrame::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableStackFrame::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableStackFrame::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableStackFrame::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrCachedStackFrameKeyHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseCachedStackFrameKey::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrCachedStackFrameKeyHashValueTypeHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseCachedStackFrameKey))
                        .__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseCachedStackFrameKey::__ptr(
                        UniquePtrCachedStackFrameKeyHashValueTypeHashNode::get(&raw const h)
                            as *mut HashNodeBaseCachedStackFrameKey,
                    );
                    // fix up __bucket_list_
                    *UniquePtrCachedStackFrameKeyHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrCachedStackFrameKeyHashValueTypeHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseCachedStackFrameKey))
                        .__next
                        .is_null()
                    {
                        *UniquePtrCachedStackFrameKeyHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseCachedStackFrameKey::__hash(
                                    (*(UniquePtrCachedStackFrameKeyHashValueTypeHashNode::arrow(&raw const h)
                                        as *mut HashNodeBaseCachedStackFrameKey))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseCachedStackFrameKey::__ptr(
                            UniquePtrCachedStackFrameKeyHashValueTypeHashNode::get(&raw const h)
                                as *mut HashNodeBaseCachedStackFrameKey,
                        );
                    }
                } else {
                    (*(UniquePtrCachedStackFrameKeyHashValueTypeHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseCachedStackFrameKey))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrCachedStackFrameKeyHashValueTypeHashNode::get(&raw const h)
                        as *mut HashNodeBaseCachedStackFrameKey;
                }
                nd = UniquePtrCachedStackFrameKeyHashValueTypeHashNode::release(&raw mut h)
                    as *mut HashNodeBaseCachedStackFrameKey;
                // increment size
                let p = HashTableStackFrame::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorCachedStackFrameKey::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureBuiltinBuiltinRef {
    #[inline]
    pub unsafe fn call_builtin(
        this: *const Self,
        __key: *const Builtin,
        __args2: *mut Builtin,
    ) -> pair<HashIteratorI32HashNodePtr, bool> {
        let hash =
            (*(HashTableI32I32Allocator::hash_function((*this).this_) as *const __hash_impl_2<Builtin>)).call(*__key);
        let mut bc = HashTableI32I32Allocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseI32HashNodePtr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrI32HashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseI32HashNodePtr::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseI32HashNodePtr::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseI32HashNodePtr::__hash(nd) == hash
                            && (*HashTableI32I32Allocator::key_eq((*this).this_)).call_5(
                                *__hash_node::<i32, i32>::__get_value(HashNodeBaseI32HashNodePtr::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrI32HashNode,
                    h = HashTableI32I32Allocator::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableI32I32Allocator::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableI32I32Allocator::max_load_factor((*this).this_)
                {
                    HashTableI32I32Allocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableI32I32Allocator::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableI32I32Allocator::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableI32I32Allocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrI32HashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseI32HashNodePtr::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrI32HashNode::arrow(&raw const h) as *mut HashNodeBaseI32HashNodePtr)).__next =
                        (*pn).__next;
                    (*pn).__next = HashNodeBaseI32HashNodePtr::__ptr(
                        UniquePtrI32HashNode::get(&raw const h) as *mut HashNodeBaseI32HashNodePtr
                    );
                    // fix up __bucket_list_
                    *UniquePtrI32HashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrI32HashNode::arrow(&raw const h) as *mut HashNodeBaseI32HashNodePtr))
                        .__next
                        .is_null()
                    {
                        *UniquePtrI32HashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseI32HashNodePtr::__hash(
                                    (*(UniquePtrI32HashNode::arrow(&raw const h) as *mut HashNodeBaseI32HashNodePtr))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseI32HashNodePtr::__ptr(
                            UniquePtrI32HashNode::get(&raw const h) as *mut HashNodeBaseI32HashNodePtr
                        );
                    }
                } else {
                    (*(UniquePtrI32HashNode::arrow(&raw const h) as *mut HashNodeBaseI32HashNodePtr)).__next =
                        (*pn).__next;
                    (*pn).__next = UniquePtrI32HashNode::get(&raw const h) as *mut HashNodeBaseI32HashNodePtr;
                }
                nd = UniquePtrI32HashNode::release(&raw mut h) as *mut HashNodeBaseI32HashNodePtr;
                // increment size
                let p = HashTableI32I32Allocator::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorI32HashNodePtr::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureCodeEntry {
    #[inline]
    pub unsafe fn call_code_entry(
        this: *const Self,
        __key: *const *mut CodeEntry,
        __args2: *const *mut CodeEntry,
    ) -> pair<HashIteratorCodeEntry, bool> {
        let hash = (*HashTableCodeEntry::hash_function((*this).this_)).call(*__key);
        let mut bc = HashTableCodeEntry::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseCodeEntry>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrCodeEntryPtrHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseCodeEntry::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseCodeEntry::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseCodeEntry::__hash(nd) == hash
                            && (*HashTableCodeEntry::key_eq((*this).this_)).call(
                                *__hash_node::<*mut CodeEntry, *mut CodeEntry>::__get_value(
                                    HashNodeBaseCodeEntry::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrCodeEntryPtrHashNode,
                    h = HashTableCodeEntry::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableCodeEntry::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableCodeEntry::max_load_factor((*this).this_)
                {
                    HashTableCodeEntry::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableCodeEntry::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableCodeEntry::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableCodeEntry::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrCodeEntryPtrHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseCodeEntry::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrCodeEntryPtrHashNode::arrow(&raw const h) as *mut HashNodeBaseCodeEntry)).__next =
                        (*pn).__next;
                    (*pn).__next = HashNodeBaseCodeEntry::__ptr(
                        UniquePtrCodeEntryPtrHashNode::get(&raw const h) as *mut HashNodeBaseCodeEntry
                    );
                    // fix up __bucket_list_
                    *UniquePtrCodeEntryPtrHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrCodeEntryPtrHashNode::arrow(&raw const h) as *mut HashNodeBaseCodeEntry))
                        .__next
                        .is_null()
                    {
                        *UniquePtrCodeEntryPtrHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseCodeEntry::__hash(
                                    (*(UniquePtrCodeEntryPtrHashNode::arrow(&raw const h)
                                        as *mut HashNodeBaseCodeEntry))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseCodeEntry::__ptr(
                            UniquePtrCodeEntryPtrHashNode::get(&raw const h) as *mut HashNodeBaseCodeEntry
                        );
                    }
                } else {
                    (*(UniquePtrCodeEntryPtrHashNode::arrow(&raw const h) as *mut HashNodeBaseCodeEntry)).__next =
                        (*pn).__next;
                    (*pn).__next = UniquePtrCodeEntryPtrHashNode::get(&raw const h) as *mut HashNodeBaseCodeEntry;
                }
                nd = UniquePtrCodeEntryPtrHashNode::release(&raw mut h) as *mut HashNodeBaseCodeEntry;
                // increment size
                let p = HashTableCodeEntry::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorCodeEntry::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureHeapObjectHandle {
    #[inline]
    pub unsafe fn call_heap_object_handle(
        this: *const Self,
        __key: *const Handle<HeapObject>,
        __args2: *const Handle<HeapObject>,
    ) -> PairHeapObjectHandleHashNodePtrHashIterator {
        let hash = (*HashTableHeapObjectHandle::hash_function((*this).this_)).call(*__key);
        let mut bc = HashTableHeapObjectHandle::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeHeapObject>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrHeapObjectHandleHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeHeapObject>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeHeapObject>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeHeapObject>::__hash(nd) == hash
                            && (*HashTableHeapObjectHandle::key_eq((*this).this_)).call(
                                *HashNodeHeapObject::__get_value(
                                    __hash_node_base::<*mut HashNodeHeapObject>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrHeapObjectHandleHashNode,
                    h = HashTableHeapObjectHandle::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableHeapObjectHandle::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableHeapObjectHandle::max_load_factor((*this).this_)
                {
                    HashTableHeapObjectHandle::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableHeapObjectHandle::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableHeapObjectHandle::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableHeapObjectHandle::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrHeapObjectHandleHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeHeapObject>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrHeapObjectHandleHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeHeapObject>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeHeapObject>::__ptr(
                        UniquePtrHeapObjectHandleHashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeHeapObject>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrHeapObjectHandleHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrHeapObjectHandleHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeHeapObject>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrHeapObjectHandleHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeHeapObject>::__hash(
                                    (*(UniquePtrHeapObjectHandleHashNode::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeHeapObject>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeHeapObject>::__ptr(UniquePtrHeapObjectHandleHashNode::get(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut HashNodeHeapObject>);
                    }
                } else {
                    (*(UniquePtrHeapObjectHandleHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeHeapObject>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrHeapObjectHandleHashNode::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeHeapObject>;
                }
                nd = UniquePtrHeapObjectHandleHashNode::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeHeapObject>;
                // increment size
                let p = HashTableHeapObjectHandle::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairHeapObjectHandleHashNodePtrHashIterator::with_u1(
            __hash_iterator::<*mut HashNodeHeapObject>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureStringHandleHandleHash {
    #[inline]
    pub unsafe fn call_string_handle(
        this: *const Self,
        __key: *const Handle<String>,
        __args2: *const Handle<String>,
    ) -> PairStringHandleHashNodePtrHashIterator {
        let hash = (*HashTableStringHandleHash::hash_function((*this).this_)).call(*__key);
        let mut bc = HashTableStringHandleHash::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeString_2>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrStringHandleHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeString_2>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeString_2>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeString_2>::__hash(nd) == hash
                            && (*HashTableStringHandleHash::key_eq((*this).this_)).call(
                                *HashNodeString_2::__get_value(__hash_node_base::<*mut HashNodeString_2>::__upcast(nd)),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrStringHandleHashNode,
                    h = HashTableStringHandleHash::__construct_node_hash((*this).this_, hash, __args2)
                );
                if (*HashTableStringHandleHash::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableStringHandleHash::max_load_factor((*this).this_)
                {
                    HashTableStringHandleHash::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableStringHandleHash::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableStringHandleHash::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableStringHandleHash::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrStringHandleHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeString_2>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*UniquePtrStringHandleHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeString_2>::__ptr(
                        UniquePtrStringHandleHashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeString_2>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrStringHandleHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*UniquePtrStringHandleHashNode::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrStringHandleHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeString_2>::__hash(
                                    (*UniquePtrStringHandleHashNode::arrow(&raw const h)).base.__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeString_2>::__ptr(UniquePtrStringHandleHashNode::get(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut HashNodeString_2>);
                    }
                } else {
                    (*UniquePtrStringHandleHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrStringHandleHashNode::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeString_2>;
                }
                nd = UniquePtrStringHandleHashNode::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeString_2>;
                // increment size
                let p = HashTableStringHandleHash::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairStringHandleHashNodePtrHashIterator::with_u1(
            __hash_iterator::<*mut HashNodeString_2>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureStringHandleStringHandleHash {
    #[inline]
    pub unsafe fn call_string_handle(
        this: *const Self,
        __key: *const Handle<String>,
        __args2: *const Handle<String>,
    ) -> PairStringHandleHashNodePtrHashIterator {
        let hash = (*HashTableStringStringHandleHash::hash_function((*this).this_))
            .call(DirectHandle::<String>::from_handle(*__key));
        let mut bc = HashTableStringStringHandleHash::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeString_2>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrStringHandleHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeString_2>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeString_2>::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeString_2>::__hash(nd) == hash
                            && (*HashTableStringStringHandleHash::key_eq((*this).this_)).call(
                                DirectHandle::<String>::from_handle(*HashNodeString_2::__get_value(
                                    __hash_node_base::<*mut HashNodeString_2>::__upcast(nd),
                                )),
                                DirectHandle::<String>::from_handle(*__key),
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrStringHandleHashNode,
                    h = HashTableStringStringHandleHash::__construct_node_hash((*this).this_, hash, __args2)
                );
                if (*HashTableStringStringHandleHash::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableStringStringHandleHash::max_load_factor((*this).this_)
                {
                    HashTableStringStringHandleHash::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableStringStringHandleHash::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableStringStringHandleHash::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableStringStringHandleHash::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrStringHandleHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeString_2>::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*UniquePtrStringHandleHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeString_2>::__ptr(
                        UniquePtrStringHandleHashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeString_2>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrStringHandleHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*UniquePtrStringHandleHashNode::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrStringHandleHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeString_2>::__hash(
                                    (*UniquePtrStringHandleHashNode::arrow(&raw const h)).base.__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeString_2>::__ptr(UniquePtrStringHandleHashNode::get(
                            &raw const h,
                        )
                            as *mut __hash_node_base<*mut HashNodeString_2>);
                    }
                } else {
                    (*UniquePtrStringHandleHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrStringHandleHashNode::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeString_2>;
                }
                nd = UniquePtrStringHandleHashNode::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeString_2>;
                // increment size
                let p = HashTableStringStringHandleHash::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairStringHandleHashNodePtrHashIterator::with_u1(
            __hash_iterator::<*mut HashNodeString_2>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureHeapObjectTaggedHeapObjectTaggedHeapObject {
    #[inline]
    pub unsafe fn call_heap_object_tagged(
        this: *const Self,
        __key: *const TaggedHeapObject,
        __args2: *const TaggedHeapObject,
    ) -> pair<HashIteratorHeapObjectTaggedHashNodePtr, bool> {
        let hash = (*HashTableHeapObjectTaggedHeapObjectTaggedEqualTo::hash_function((*this).this_))
            .call(TaggedObject::from_tagged_impl((*__key).base));
        let mut bc = HashTableHeapObjectTaggedHeapObjectTaggedEqualTo::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseHeapObjectTaggedHashNodePtr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrHeapObjectTaggedHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseHeapObjectTaggedHashNodePtr::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseHeapObjectTaggedHashNodePtr::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseHeapObjectTaggedHashNodePtr::__hash(nd) == hash
                            && (*HashTableHeapObjectTaggedHeapObjectTaggedEqualTo::key_eq((*this).this_))
                                .call_heap_object(
                                    *__hash_node::<TaggedHeapObject, TaggedHeapObject>::__get_value(
                                        HashNodeBaseHeapObjectTaggedHashNodePtr::__upcast(nd),
                                    ),
                                    *__key,
                                )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrHeapObjectTaggedHashNode,
                    h = HashTableHeapObjectTaggedHeapObjectTaggedEqualTo::__construct_node_hash(
                        (*this).this_,
                        hash,
                        *__args2
                    )
                );
                if (*HashTableHeapObjectTaggedHeapObjectTaggedEqualTo::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableHeapObjectTaggedHeapObjectTaggedEqualTo::max_load_factor((*this).this_)
                {
                    HashTableHeapObjectTaggedHeapObjectTaggedEqualTo::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableHeapObjectTaggedHeapObjectTaggedEqualTo::size((*this).this_)).wrapping_add(1)
                                    as f32
                                    / *HashTableHeapObjectTaggedHeapObjectTaggedEqualTo::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableHeapObjectTaggedHeapObjectTaggedEqualTo::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrHeapObjectTaggedHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseHeapObjectTaggedHashNodePtr::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrHeapObjectTaggedHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseHeapObjectTaggedHashNodePtr))
                        .__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseHeapObjectTaggedHashNodePtr::__ptr(
                        UniquePtrHeapObjectTaggedHashNode::get(&raw const h)
                            as *mut HashNodeBaseHeapObjectTaggedHashNodePtr,
                    );
                    // fix up __bucket_list_
                    *UniquePtrHeapObjectTaggedHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrHeapObjectTaggedHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseHeapObjectTaggedHashNodePtr))
                        .__next
                        .is_null()
                    {
                        *UniquePtrHeapObjectTaggedHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseHeapObjectTaggedHashNodePtr::__hash(
                                    (*(UniquePtrHeapObjectTaggedHashNode::arrow(&raw const h)
                                        as *mut HashNodeBaseHeapObjectTaggedHashNodePtr))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseHeapObjectTaggedHashNodePtr::__ptr(UniquePtrHeapObjectTaggedHashNode::get(
                            &raw const h,
                        )
                            as *mut HashNodeBaseHeapObjectTaggedHashNodePtr);
                    }
                } else {
                    (*(UniquePtrHeapObjectTaggedHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseHeapObjectTaggedHashNodePtr))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrHeapObjectTaggedHashNode::get(&raw const h)
                        as *mut HashNodeBaseHeapObjectTaggedHashNodePtr;
                }
                nd = UniquePtrHeapObjectTaggedHashNode::release(&raw mut h)
                    as *mut HashNodeBaseHeapObjectTaggedHashNodePtr;
                // increment size
                let p = HashTableHeapObjectTaggedHeapObjectTaggedEqualTo::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorHeapObjectTaggedHashNodePtr::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureHeapObjectTaggedHeapObjectTaggedKeyEqualSafe {
    #[inline]
    pub unsafe fn call_heap_object_tagged(
        this: *const Self,
        __key: *const TaggedHeapObject,
        __args2: *const TaggedHeapObject,
    ) -> pair<HashIteratorHeapObjectTaggedHashNodePtr, bool> {
        let hash = (*HashTableHeapObjectTaggedKeyEqualSafe::hash_function((*this).this_))
            .call(TaggedObject::from_tagged_impl((*__key).base));
        let mut bc = HashTableHeapObjectTaggedKeyEqualSafe::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseHeapObjectTaggedHashNodePtr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrHeapObjectTaggedHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseHeapObjectTaggedHashNodePtr::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseHeapObjectTaggedHashNodePtr::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseHeapObjectTaggedHashNodePtr::__hash(nd) == hash
                            && (*HashTableHeapObjectTaggedKeyEqualSafe::key_eq((*this).this_)).call(
                                TaggedObject::from_tagged_impl(
                                    (*__hash_node::<TaggedHeapObject, TaggedHeapObject>::__get_value(
                                        HashNodeBaseHeapObjectTaggedHashNodePtr::__upcast(nd),
                                    ))
                                    .base,
                                ),
                                TaggedObject::from_tagged_impl((*__key).base),
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrHeapObjectTaggedHashNode,
                    h = HashTableHeapObjectTaggedKeyEqualSafe::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableHeapObjectTaggedKeyEqualSafe::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableHeapObjectTaggedKeyEqualSafe::max_load_factor((*this).this_)
                {
                    HashTableHeapObjectTaggedKeyEqualSafe::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableHeapObjectTaggedKeyEqualSafe::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableHeapObjectTaggedKeyEqualSafe::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableHeapObjectTaggedKeyEqualSafe::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrHeapObjectTaggedHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseHeapObjectTaggedHashNodePtr::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrHeapObjectTaggedHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseHeapObjectTaggedHashNodePtr))
                        .__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseHeapObjectTaggedHashNodePtr::__ptr(
                        UniquePtrHeapObjectTaggedHashNode::get(&raw const h)
                            as *mut HashNodeBaseHeapObjectTaggedHashNodePtr,
                    );
                    // fix up __bucket_list_
                    *UniquePtrHeapObjectTaggedHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrHeapObjectTaggedHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseHeapObjectTaggedHashNodePtr))
                        .__next
                        .is_null()
                    {
                        *UniquePtrHeapObjectTaggedHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseHeapObjectTaggedHashNodePtr::__hash(
                                    (*(UniquePtrHeapObjectTaggedHashNode::arrow(&raw const h)
                                        as *mut HashNodeBaseHeapObjectTaggedHashNodePtr))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseHeapObjectTaggedHashNodePtr::__ptr(UniquePtrHeapObjectTaggedHashNode::get(
                            &raw const h,
                        )
                            as *mut HashNodeBaseHeapObjectTaggedHashNodePtr);
                    }
                } else {
                    (*(UniquePtrHeapObjectTaggedHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseHeapObjectTaggedHashNodePtr))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrHeapObjectTaggedHashNode::get(&raw const h)
                        as *mut HashNodeBaseHeapObjectTaggedHashNodePtr;
                }
                nd = UniquePtrHeapObjectTaggedHashNode::release(&raw mut h)
                    as *mut HashNodeBaseHeapObjectTaggedHashNodePtr;
                // increment size
                let p = HashTableHeapObjectTaggedKeyEqualSafe::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorHeapObjectTaggedHashNodePtr::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureHeapObjectTaggedHeapObjectTaggedRef {
    #[inline]
    pub unsafe fn call_heap_object_tagged(
        this: *const Self,
        __key: *const TaggedHeapObject,
        __args2: *mut TaggedHeapObject,
    ) -> pair<HashIteratorHeapObjectTaggedHashNodePtr, bool> {
        let hash = (*HashTableHeapObjectTaggedKeyEqualSafe::hash_function((*this).this_))
            .call(TaggedObject::from_tagged_impl((*__key).base));
        let mut bc = HashTableHeapObjectTaggedKeyEqualSafe::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseHeapObjectTaggedHashNodePtr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrHeapObjectTaggedHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseHeapObjectTaggedHashNodePtr::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseHeapObjectTaggedHashNodePtr::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseHeapObjectTaggedHashNodePtr::__hash(nd) == hash
                            && (*HashTableHeapObjectTaggedKeyEqualSafe::key_eq((*this).this_)).call(
                                TaggedObject::from_tagged_impl(
                                    (*__hash_node::<TaggedHeapObject, TaggedHeapObject>::__get_value(
                                        HashNodeBaseHeapObjectTaggedHashNodePtr::__upcast(nd),
                                    ))
                                    .base,
                                ),
                                TaggedObject::from_tagged_impl((*__key).base),
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrHeapObjectTaggedHashNode,
                    h = HashTableHeapObjectTaggedKeyEqualSafe::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableHeapObjectTaggedKeyEqualSafe::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableHeapObjectTaggedKeyEqualSafe::max_load_factor((*this).this_)
                {
                    HashTableHeapObjectTaggedKeyEqualSafe::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableHeapObjectTaggedKeyEqualSafe::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableHeapObjectTaggedKeyEqualSafe::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableHeapObjectTaggedKeyEqualSafe::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrHeapObjectTaggedHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseHeapObjectTaggedHashNodePtr::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrHeapObjectTaggedHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseHeapObjectTaggedHashNodePtr))
                        .__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseHeapObjectTaggedHashNodePtr::__ptr(
                        UniquePtrHeapObjectTaggedHashNode::get(&raw const h)
                            as *mut HashNodeBaseHeapObjectTaggedHashNodePtr,
                    );
                    // fix up __bucket_list_
                    *UniquePtrHeapObjectTaggedHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrHeapObjectTaggedHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseHeapObjectTaggedHashNodePtr))
                        .__next
                        .is_null()
                    {
                        *UniquePtrHeapObjectTaggedHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseHeapObjectTaggedHashNodePtr::__hash(
                                    (*(UniquePtrHeapObjectTaggedHashNode::arrow(&raw const h)
                                        as *mut HashNodeBaseHeapObjectTaggedHashNodePtr))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseHeapObjectTaggedHashNodePtr::__ptr(UniquePtrHeapObjectTaggedHashNode::get(
                            &raw const h,
                        )
                            as *mut HashNodeBaseHeapObjectTaggedHashNodePtr);
                    }
                } else {
                    (*(UniquePtrHeapObjectTaggedHashNode::arrow(&raw const h)
                        as *mut HashNodeBaseHeapObjectTaggedHashNodePtr))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrHeapObjectTaggedHashNode::get(&raw const h)
                        as *mut HashNodeBaseHeapObjectTaggedHashNodePtr;
                }
                nd = UniquePtrHeapObjectTaggedHashNode::release(&raw mut h)
                    as *mut HashNodeBaseHeapObjectTaggedHashNodePtr;
                // increment size
                let p = HashTableHeapObjectTaggedKeyEqualSafe::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorHeapObjectTaggedHashNodePtr::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureObject {
    #[inline]
    pub unsafe fn call_object(
        this: *const Self,
        __key: *const TaggedObject,
        __args2: *mut TaggedObject,
    ) -> pair<HashIteratorObject, bool> {
        let hash = (*HashTableObjectTagged::hash_function((*this).this_)).call(*__key);
        let mut bc = HashTableObjectTagged::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseObject>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrObjectTaggedHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseObject::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseObject::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseObject::__hash(nd) == hash
                            && (*HashTableObjectTagged::key_eq((*this).this_)).call_object(
                                *__hash_node::<TaggedObject, TaggedObject>::__get_value(HashNodeBaseObject::__upcast(
                                    nd,
                                )),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrObjectTaggedHashNode,
                    h = HashTableObjectTagged::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*HashTableObjectTagged::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableObjectTagged::max_load_factor((*this).this_)
                {
                    HashTableObjectTagged::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableObjectTagged::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableObjectTagged::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableObjectTagged::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrObjectTaggedHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseObject::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrObjectTaggedHashNode::arrow(&raw const h) as *mut HashNodeBaseObject)).__next =
                        (*pn).__next;
                    (*pn).__next = HashNodeBaseObject::__ptr(
                        UniquePtrObjectTaggedHashNode::get(&raw const h) as *mut HashNodeBaseObject
                    );
                    // fix up __bucket_list_
                    *UniquePtrObjectTaggedHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrObjectTaggedHashNode::arrow(&raw const h) as *mut HashNodeBaseObject))
                        .__next
                        .is_null()
                    {
                        *UniquePtrObjectTaggedHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseObject::__hash(
                                    (*(UniquePtrObjectTaggedHashNode::arrow(&raw const h) as *mut HashNodeBaseObject))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseObject::__ptr(
                            UniquePtrObjectTaggedHashNode::get(&raw const h) as *mut HashNodeBaseObject
                        );
                    }
                } else {
                    (*(UniquePtrObjectTaggedHashNode::arrow(&raw const h) as *mut HashNodeBaseObject)).__next =
                        (*pn).__next;
                    (*pn).__next = UniquePtrObjectTaggedHashNode::get(&raw const h) as *mut HashNodeBaseObject;
                }
                nd = UniquePtrObjectTaggedHashNode::release(&raw mut h) as *mut HashNodeBaseObject;
                // increment size
                let p = HashTableObjectTagged::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorObject::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureSourceTextModule {
    #[inline]
    pub unsafe fn call_source_text_module(
        this: *const Self,
        __key: *const Tagged<SourceTextModule>,
        __args2: *const Tagged<SourceTextModule>,
    ) -> PairSourceTextModuleTaggedHashNodePtrHashIterator {
        let hash = (*HashTableSourceTextModule::hash_function((*this).this_))
            .call(<Tagged<Module>>::from_tagged::<SourceTextModule>(*__key));
        let mut bc = HashTableSourceTextModule::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeSourceTextModule>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrSourceTextModuleTaggedHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeSourceTextModule>::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::<*mut HashNodeSourceTextModule>::__hash(nd), bc)
                                == chash)
                    {
                        if __hash_node_base::<*mut HashNodeSourceTextModule>::__hash(nd) == hash
                            && (*HashTableSourceTextModule::key_eq((*this).this_)).call_tagged(
                                *HashNodeSourceTextModule::__get_value(
                                    __hash_node_base::<*mut HashNodeSourceTextModule>::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrSourceTextModuleTaggedHashNode,
                    h = HashTableSourceTextModule::__construct_node_hash((*this).this_, hash, __args2)
                );
                if (*HashTableSourceTextModule::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableSourceTextModule::max_load_factor((*this).this_)
                {
                    HashTableSourceTextModule::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableSourceTextModule::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableSourceTextModule::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableSourceTextModule::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrSourceTextModuleTaggedHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeSourceTextModule>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*UniquePtrSourceTextModuleTaggedHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeSourceTextModule>::__ptr(
                        UniquePtrSourceTextModuleTaggedHashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut HashNodeSourceTextModule>,
                    );
                    // fix up __bucket_list_
                    *UniquePtrSourceTextModuleTaggedHashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*UniquePtrSourceTextModuleTaggedHashNode::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrSourceTextModuleTaggedHashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeSourceTextModule>::__hash(
                                    (*UniquePtrSourceTextModuleTaggedHashNode::arrow(&raw const h)).base.__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeSourceTextModule>::__ptr(
                            UniquePtrSourceTextModuleTaggedHashNode::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeSourceTextModule>,
                        );
                    }
                } else {
                    (*UniquePtrSourceTextModuleTaggedHashNode::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = UniquePtrSourceTextModuleTaggedHashNode::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeSourceTextModule>;
                }
                nd = UniquePtrSourceTextModuleTaggedHashNode::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeSourceTextModule>;
                // increment size
                let p = HashTableSourceTextModule::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairSourceTextModuleTaggedHashNodePtrHashIterator::with_u1(
            __hash_iterator::<*mut HashNodeSourceTextModule>::with_node(nd),
            inserted,
        )
    }
}

impl HashTableEmplaceUniqueClosureNodePtrNodeHashCode {
    #[inline]
    pub unsafe fn call_node(
        this: *const Self,
        __key: *const *mut Node,
        __args2: *const *mut Node,
    ) -> pair<HashIteratorNodePtrHashNodePtr, bool> {
        let hash = (*HashTableNode::hash_function((*this).this_)).call(*__key);
        let mut bc = HashTableNode::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseNodePtrHashNodePtr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrNodePtrHashNodePtrHashNodeBasePtrArrayHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseNodePtrHashNodePtr::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseNodePtrHashNodePtr::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseNodePtrHashNodePtr::__hash(nd) == hash
                            && (*HashTableNode::key_eq((*this).this_)).call(
                                *__hash_node::<*mut Node, *mut Node>::__get_value(
                                    HashNodeBaseNodePtrHashNodePtr::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrNodePtrHashNodeNodePtrHashNodeZoneAllocatorHashNodeDestructor,
                    h = HashTableNode::__construct_node_hash((*this).this_, hash, __args2)
                );
                if (*HashTableNode::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableNode::max_load_factor((*this).this_)
                {
                    HashTableNode::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableNode::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableNode::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableNode::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrNodePtrHashNodePtrHashNodeBasePtrArrayHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = HashNodeBaseNodePtrHashNodePtr::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*UniquePtrNodePtrHashNodeNodePtrHashNodeZoneAllocatorHashNodeDestructor::arrow(&raw const h))
                        .base
                        .__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseNodePtrHashNodePtr::__ptr(
                        UniquePtrNodePtrHashNodeNodePtrHashNodeZoneAllocatorHashNodeDestructor::get(&raw const h)
                            as *mut HashNodeBaseNodePtrHashNodePtr,
                    );
                    // fix up __bucket_list_
                    *UniquePtrNodePtrHashNodePtrHashNodeBasePtrArrayHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*UniquePtrNodePtrHashNodeNodePtrHashNodeZoneAllocatorHashNodeDestructor::arrow(&raw const h))
                        .base
                        .__next
                        .is_null()
                    {
                        *UniquePtrNodePtrHashNodePtrHashNodeBasePtrArrayHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(HashNodeBaseNodePtrHashNodePtr::__hash((*UniquePtrNodePtrHashNodeNodePtrHashNodeZoneAllocatorHashNodeDestructor::arrow(&raw const h)).base.__next), bc)) = HashNodeBaseNodePtrHashNodePtr::__ptr(UniquePtrNodePtrHashNodeNodePtrHashNodeZoneAllocatorHashNodeDestructor::get(&raw const h) as *mut HashNodeBaseNodePtrHashNodePtr);
                    }
                } else {
                    (*UniquePtrNodePtrHashNodeNodePtrHashNodeZoneAllocatorHashNodeDestructor::arrow(&raw const h))
                        .base
                        .__next = (*pn).__next;
                    (*pn).__next =
                        UniquePtrNodePtrHashNodeNodePtrHashNodeZoneAllocatorHashNodeDestructor::get(&raw const h)
                            as *mut HashNodeBaseNodePtrHashNodePtr;
                }
                nd = UniquePtrNodePtrHashNodeNodePtrHashNodeZoneAllocatorHashNodeDestructor::release(&raw mut h)
                    as *mut HashNodeBaseNodePtrHashNodePtr;
                // increment size
                let p = HashTableNode::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorNodePtrHashNodePtr::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureOpIndexOpIndexZoneAllocator {
    #[inline]
    pub unsafe fn call_op_index(
        this: *const Self,
        __key: *const OpIndex,
        __args2: *const OpIndex,
    ) -> pair<HashIteratorOpIndexHashNodePtr, bool> {
        let hash = (*HashTableOpIndexOpIndexZoneAllocator::hash_function((*this).this_)).call(*__key);
        let mut bc = HashTableOpIndexOpIndexZoneAllocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseOpIndexHashNodePtr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrOpIndexHashNodePtrHashNodeBasePtrArrayOpIndexHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseOpIndexHashNodePtr::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseOpIndexHashNodePtr::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseOpIndexHashNodePtr::__hash(nd) == hash
                            && (*HashTableOpIndexOpIndexZoneAllocator::key_eq((*this).this_)).call_op_index(
                                *__hash_node::<OpIndex, OpIndex>::__get_value(
                                    HashNodeBaseOpIndexHashNodePtr::__upcast(nd),
                                ),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrOpIndexHashNodeOpIndexHashNodeZoneAllocatorHashNodeDestructor,
                    h = HashTableOpIndexOpIndexZoneAllocator::__construct_node_hash((*this).this_, hash, __args2)
                );
                if (*HashTableOpIndexOpIndexZoneAllocator::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableOpIndexOpIndexZoneAllocator::max_load_factor((*this).this_)
                {
                    HashTableOpIndexOpIndexZoneAllocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableOpIndexOpIndexZoneAllocator::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableOpIndexOpIndexZoneAllocator::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableOpIndexOpIndexZoneAllocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrOpIndexHashNodePtrHashNodeBasePtrArrayOpIndexHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = HashNodeBaseOpIndexHashNodePtr::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*UniquePtrOpIndexHashNodeOpIndexHashNodeZoneAllocatorHashNodeDestructor::arrow(&raw const h))
                        .base
                        .__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseOpIndexHashNodePtr::__ptr(
                        UniquePtrOpIndexHashNodeOpIndexHashNodeZoneAllocatorHashNodeDestructor::get(&raw const h)
                            as *mut HashNodeBaseOpIndexHashNodePtr,
                    );
                    // fix up __bucket_list_
                    *UniquePtrOpIndexHashNodePtrHashNodeBasePtrArrayOpIndexHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*UniquePtrOpIndexHashNodeOpIndexHashNodeZoneAllocatorHashNodeDestructor::arrow(&raw const h))
                        .base
                        .__next
                        .is_null()
                    {
                        *UniquePtrOpIndexHashNodePtrHashNodeBasePtrArrayOpIndexHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator::index(&raw const (*(*this).this_).__bucket_list, __constrain_hash_2(HashNodeBaseOpIndexHashNodePtr::__hash((*UniquePtrOpIndexHashNodeOpIndexHashNodeZoneAllocatorHashNodeDestructor::arrow(&raw const h)).base.__next), bc)) = HashNodeBaseOpIndexHashNodePtr::__ptr(UniquePtrOpIndexHashNodeOpIndexHashNodeZoneAllocatorHashNodeDestructor::get(&raw const h) as *mut HashNodeBaseOpIndexHashNodePtr);
                    }
                } else {
                    (*UniquePtrOpIndexHashNodeOpIndexHashNodeZoneAllocatorHashNodeDestructor::arrow(&raw const h))
                        .base
                        .__next = (*pn).__next;
                    (*pn).__next =
                        UniquePtrOpIndexHashNodeOpIndexHashNodeZoneAllocatorHashNodeDestructor::get(&raw const h)
                            as *mut HashNodeBaseOpIndexHashNodePtr;
                }
                nd = UniquePtrOpIndexHashNodeOpIndexHashNodeZoneAllocatorHashNodeDestructor::release(&raw mut h)
                    as *mut HashNodeBaseOpIndexHashNodePtr;
                // increment size
                let p = HashTableOpIndexOpIndexZoneAllocator::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorOpIndexHashNodePtr::with_node(nd), inserted)
    }
}

impl HashTableEmplaceUniqueClosureString16 {
    #[inline]
    pub unsafe fn call_string16(
        this: *const Self,
        __key: *const String16,
        __args2: *const String16,
    ) -> pair<HashIteratorString16HashNodePtr, bool> {
        let hash = (*HashTableString16String16::hash_function((*this).this_)).call(__key);
        let mut bc = HashTableString16String16::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<HashNodeBaseString16HashNodePtr>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrString16HashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (HashNodeBaseString16HashNodePtr::__hash(nd) == hash
                            || __constrain_hash_2(HashNodeBaseString16HashNodePtr::__hash(nd), bc) == chash)
                    {
                        if HashNodeBaseString16HashNodePtr::__hash(nd) == hash
                            && (*HashTableString16String16::key_eq((*this).this_)).call_7(
                                __hash_node::<String16, String16>::__get_value(
                                    HashNodeBaseString16HashNodePtr::__upcast(nd),
                                ),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrString16HashNode,
                    h = HashTableString16String16::__construct_node_hash_usize_2::<*const String16>(
                        (*this).this_,
                        hash,
                        __args2
                    )
                );
                if (*HashTableString16String16::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableString16String16::max_load_factor((*this).this_)
                {
                    HashTableString16String16::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableString16String16::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableString16String16::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableString16String16::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrString16HashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*(*this).this_).__bucket_list,
                    chash,
                );
                if pn.is_null() {
                    pn = HashNodeBaseString16HashNodePtr::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrString16HashNode::arrow(&raw const h) as *mut HashNodeBaseString16HashNodePtr))
                        .__next = (*pn).__next;
                    (*pn).__next = HashNodeBaseString16HashNodePtr::__ptr(
                        UniquePtrString16HashNode::get(&raw const h) as *mut HashNodeBaseString16HashNodePtr
                    );
                    // fix up __bucket_list_
                    *UniquePtrString16HashNodePtrHashNodeBasePtrArray::index(
                        &raw const (*(*this).this_).__bucket_list,
                        chash,
                    ) = pn;
                    if !(*(UniquePtrString16HashNode::arrow(&raw const h) as *mut HashNodeBaseString16HashNodePtr))
                        .__next
                        .is_null()
                    {
                        *UniquePtrString16HashNodePtrHashNodeBasePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                HashNodeBaseString16HashNodePtr::__hash(
                                    (*(UniquePtrString16HashNode::arrow(&raw const h)
                                        as *mut HashNodeBaseString16HashNodePtr))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = HashNodeBaseString16HashNodePtr::__ptr(
                            UniquePtrString16HashNode::get(&raw const h) as *mut HashNodeBaseString16HashNodePtr
                        );
                    }
                } else {
                    (*(UniquePtrString16HashNode::arrow(&raw const h) as *mut HashNodeBaseString16HashNodePtr))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrString16HashNode::get(&raw const h) as *mut HashNodeBaseString16HashNodePtr;
                }
                nd = UniquePtrString16HashNode::release(&raw mut h) as *mut HashNodeBaseString16HashNodePtr;
                // increment size
                let p = HashTableString16String16::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(HashIteratorString16HashNodePtr::with_node(nd), inserted)
    }
}

impl HashTableCpuProfiler {
    #[inline]
    pub unsafe fn __rehash_multi(this: *mut Self, __n: usize) { Self::__rehash::<false>(this, __n); }

    /// Prepare the container for an insertion of the value __cp_val with the hash
    /// __cp_hash. This does a lookup into the container to see if __cp_value is
    /// already present, and performs a rehash if necessary. Returns a pointer to the
    /// last occurrence of __cp_val in the map.
    ///
    /// Note that this function does forward exceptions if key_eq() throws, and never
    /// mutates __value or actually inserts into the map.
    pub unsafe fn __node_insert_multi_prepare(
        this: *mut Self,
        __cp_hash: usize,
        __cp_val: *mut pair<*mut Isolate, *mut CpuProfiler>,
    ) -> *mut __hash_node_base<*mut HashNodeCpuProfiler> {
        let mut bc = Self::bucket_count(this);
        if (*Self::size(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor(this) || bc == 0 {
            Self::__rehash_multi(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size(this)).wrapping_add(1) as f32 / *Self::max_load_factor(this),
                ))),
            );
            bc = Self::bucket_count(this);
        }
        let chash = __constrain_hash_2(__cp_hash, bc);
        let mut pn = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayIsolate_2::index(
            &raw const (*this).__bucket_list,
            chash,
        );
        if !pn.is_null() {
            let mut found = false;
            while !(*pn).__next.is_null()
                && __constrain_hash_2(__hash_node_base::<*mut HashNodeCpuProfiler>::__hash((*pn).__next), bc) == chash
            {
                //      __found    key_eq()     action
                //      false       false       loop
                //      true        true        loop
                //      false       true        set __found to true
                //      true        false       break
                if found
                    != (__hash_node_base::<*mut HashNodeCpuProfiler>::__hash((*pn).__next) == __cp_hash
                        && (*Self::key_eq(this)).call_cpu_profiler(
                            *HashNodeCpuProfiler::__get_value(__hash_node_base::<*mut HashNodeCpuProfiler>::__upcast(
                                (*pn).__next,
                            )),
                            *__cp_val,
                        ))
                {
                    if !found {
                        found = true;
                    } else {
                        break;
                    }
                }
                pn = (*pn).__next;
            }
        }
        pn
    }

    /// Insert the node __cp into the container after __pn (which is the last node in
    /// the bucket that compares equal to __cp). Rehashing, and checking for
    /// uniqueness has already been performed (in __node_insert_multi_prepare), so
    /// all we need to do is update the bucket and size(). Assumes that __cp->__hash
    /// is up-to-date.
    pub unsafe fn __node_insert_multi_perform(
        this: *mut Self,
        __cp: *mut HashNodeCpuProfiler,
        mut __pn: *mut __hash_node_base<*mut HashNodeCpuProfiler>,
    ) {
        let bc = Self::bucket_count(this);
        let chash = __constrain_hash_2((*__cp).__hash, bc);
        if __pn.is_null() {
            __pn = __hash_node_base::<*mut HashNodeCpuProfiler>::__ptr(&raw mut (*this).__first_node);
            (*(__cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>)).__next = (*__pn).__next;
            (*__pn).__next = __hash_node_base::<*mut HashNodeCpuProfiler>::__ptr(
                __cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>,
            );
            // fix up __bucket_list_
            *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayIsolate_2::index(
                &raw const (*this).__bucket_list,
                chash,
            ) = __pn;
            if !(*(__cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>)).__next.is_null() {
                *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayIsolate_2::index(
                    &raw const (*this).__bucket_list,
                    __constrain_hash_2(
                        __hash_node_base::<*mut HashNodeCpuProfiler>::__hash(
                            (*(__cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>)).__next,
                        ),
                        bc,
                    ),
                ) = __hash_node_base::<*mut HashNodeCpuProfiler>::__ptr(
                    __cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>,
                );
            }
        } else {
            (*(__cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>)).__next = (*__pn).__next;
            (*__pn).__next = __hash_node_base::<*mut HashNodeCpuProfiler>::__ptr(
                __cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>,
            );
            if !(*(__cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>)).__next.is_null() {
                let nhash = __constrain_hash_2(
                    __hash_node_base::<*mut HashNodeCpuProfiler>::__hash(
                        (*(__cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>)).__next,
                    ),
                    bc,
                );
                if nhash != chash {
                    *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayIsolate_2::index(
                        &raw const (*this).__bucket_list,
                        nhash,
                    ) = __hash_node_base::<*mut HashNodeCpuProfiler>::__ptr(
                        __cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>,
                    );
                }
            }
        }
        let p = Self::size(this);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn __node_insert_multi(
        this: *mut Self,
        __cp: *mut HashNodeCpuProfiler,
    ) -> __hash_iterator<*mut HashNodeCpuProfiler> {
        (*__cp).__hash = (*Self::hash_function(this)).call(*HashNodeCpuProfiler::__get_value(__cp));
        let pn = Self::__node_insert_multi_prepare(
            this,
            __hash_node_base::<*mut HashNodeCpuProfiler>::__hash(
                __cp as *const __hash_node_base<*mut HashNodeCpuProfiler>,
            ),
            HashNodeCpuProfiler::__get_value(__cp),
        );
        Self::__node_insert_multi_perform(this, __cp, pn);
        __hash_iterator::with_node(__hash_node_base::<*mut HashNodeCpuProfiler>::__ptr(
            __cp as *mut __hash_node_base<*mut HashNodeCpuProfiler>,
        ))
    }

    pub unsafe fn __emplace_multi(
        this: *mut Self,
        __args: *mut Isolate,
        __args_2: *mut CpuProfiler,
    ) -> __hash_iterator<*mut HashNodeCpuProfiler> {
        rt::scoped!(
            UniquePtrIsolatePtrHashValueTypeHashNodeCpuProfiler,
            h = Self::__construct_node(this, __args, __args_2)
        );
        let r = Self::__node_insert_multi(this, UniquePtrIsolatePtrHashValueTypeHashNodeCpuProfiler::get(&raw const h));
        UniquePtrIsolatePtrHashValueTypeHashNodeCpuProfiler::release(&raw mut h);
        r
    }

    pub unsafe fn __do_rehash_no_unique_keys(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc = BucketListDeallocatorIsolate_2::__alloc(
            UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayIsolate_2::get_deleter(&raw mut (*this).__bucket_list),
        );
        UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayIsolate_2::reset_with_ptr(
            &raw mut (*this).__bucket_list,
            if __bucket_count > 0 {
                AllocatorTraitsIsolate_2::allocate::<*mut __hash_node_base<*mut HashNodeCpuProfiler>>(
                    ptr_alloc,
                    __bucket_count,
                )
            } else {
                std::ptr::null_mut::<*mut __hash_node_base<*mut HashNodeCpuProfiler>>()
            },
        );
        *BucketListDeallocatorIsolate_2::size(
            UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayIsolate_2::get_deleter(&raw mut (*this).__bucket_list),
        ) = __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayIsolate_2::index(
                &raw const (*this).__bucket_list,
                __i,
            ) = std::ptr::null_mut::<__hash_node_base<*mut HashNodeCpuProfiler>>();
        }
        let mut pp = __hash_node_base::<*mut HashNodeCpuProfiler>::__ptr(&raw mut (*this).__first_node);
        let mut cp = (*pp).__next;
        if cp.is_null() {
            return;
        }
        let mut chash = __constrain_hash_2(__hash_node_base::<*mut HashNodeCpuProfiler>::__hash(cp), __bucket_count);
        *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayIsolate_2::index(
            &raw const (*this).__bucket_list,
            chash,
        ) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next;
        while !cp.is_null() {
            chash = __constrain_hash_2(__hash_node_base::<*mut HashNodeCpuProfiler>::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayIsolate_2::index(
                &raw const (*this).__bucket_list,
                chash,
            ))
            .is_null()
            {
                *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayIsolate_2::index(
                    &raw const (*this).__bucket_list,
                    chash,
                ) = pp;
                pp = cp;
                phash = chash;
            } else {
                let mut np = cp;
                while !(*np).__next.is_null()
                    && (*Self::key_eq(this)).call_cpu_profiler(
                        *HashNodeCpuProfiler::__get_value(__hash_node_base::<*mut HashNodeCpuProfiler>::__upcast(cp)),
                        *HashNodeCpuProfiler::__get_value(__hash_node_base::<*mut HashNodeCpuProfiler>::__upcast(
                            (*np).__next,
                        )),
                    )
                {
                    np = (*np).__next;
                }
                (*pp).__next = (*np).__next;
                (*np).__next = (**UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayIsolate_2::index(
                    &raw const (*this).__bucket_list,
                    chash,
                ))
                .__next;
                (**UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayIsolate_2::index(
                    &raw const (*this).__bucket_list,
                    chash,
                ))
                .__next = cp;
            }
            cp = (*pp).__next;
        }
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: *mut Isolate,
        __args_2: *mut CpuProfiler,
    ) -> UniquePtrIsolatePtrHashValueTypeHashNodeCpuProfiler {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrIsolatePtrHashValueTypeHashNodeCpuProfiler::with_p_move(
            allocator_traits::<allocator<HashNodeCpuProfiler>>::allocate::<HashNodeCpuProfiler>(na, 1),
            __hash_node_destructor::<allocator<HashNodeCpuProfiler>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_2::<
            __hash_value_type<*mut Isolate, *mut CpuProfiler>,
            *mut Isolate,
            *mut CpuProfiler,
            *mut Isolate,
            *mut CpuProfiler,
            *mut *mut Isolate,
            *mut *mut CpuProfiler,
        >(
            UniquePtrIsolatePtrHashValueTypeHashNodeCpuProfiler::deref(&raw const h),
            /* hash = */ 0,
            *na,
            __args,
            __args_2,
        );
        (*UniquePtrIsolatePtrHashValueTypeHashNodeCpuProfiler::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrIsolatePtrHashValueTypeHashNodeCpuProfiler::arrow(&raw const h)).__hash =
            (*Self::hash_function(this)).call(*HashNodeCpuProfiler::__get_value(
                UniquePtrIsolatePtrHashValueTypeHashNodeCpuProfiler::arrow(&raw const h),
            ));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __equal_range_multi(
        this: *mut Self,
        __k: *const *mut Isolate,
    ) -> PairIsolatePtrHashValueTypeHashNodePtrHashIteratorIsolate {
        let i = Self::find(this, __k);
        let mut j = i;
        if ne::<__hash_value_type<*mut Isolate, *mut CpuProfiler>, pair<*mut Isolate, *mut CpuProfiler>>(
            i,
            Self::end(this),
        ) {
            let e = Self::end(this);
            loop {
                __hash_iterator::<*mut HashNodeCpuProfiler>::inc(&raw mut j);
                if !(ne::<__hash_value_type<*mut Isolate, *mut CpuProfiler>, pair<*mut Isolate, *mut CpuProfiler>>(
                    j, e,
                ) && (*Self::key_eq(this)).call_y(*j.deref(), *__k))
                {
                    break;
                }
            }
        }
        PairIsolatePtrHashValueTypeHashNodePtrHashIteratorIsolate::with_u1(i, j)
    }
}

impl HashTableI32Map {
    #[inline]
    pub unsafe fn __deallocate_node_i32(this: *mut Self, __nd: *mut HashNodeI32Map) {
        let alloc_ = Self::__node_alloc(this);
        allocator_traits::<allocator<HashNodeI32Map>>::destroy_i32_pair(*alloc_, HashNodeI32Map::__get_value(__nd));
        __destroy_at::<HashNodeI32Map, (), (), 0>(__nd);
        allocator_traits::<allocator<HashNodeI32Map>>::deallocate::<HashNodeI32Map>(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_i32(this: *mut Self, mut __np: *mut __hash_node_base<*mut HashNodeI32Map>) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_i32(this, __hash_node_base::<*mut HashNodeI32Map>::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn destroy_i32_map(this: *mut Self) {
        Self::__deallocate_node_list_i32(this, (*this).__first_node.__next);
        UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_2::destroy_2(&raw mut (*this).__bucket_list);
    }
}

impl HashTableCallProbabilities {
    #[inline]
    pub unsafe fn __deallocate_node_builtin(this: *mut Self, __nd: *mut HashNodeCallProbabilities) {
        let alloc_ = Self::__node_alloc(this);
        allocator_traits::<allocator<HashNodeCallProbabilities>>::destroy_builtin(
            *alloc_,
            HashNodeCallProbabilities::__get_value(__nd),
        );
        __destroy_at::<HashNodeCallProbabilities, (), (), 0>(__nd);
        allocator_traits::<allocator<HashNodeCallProbabilities>>::deallocate::<HashNodeCallProbabilities>(
            alloc_, __nd, 1,
        );
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_builtin(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut HashNodeCallProbabilities>,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_builtin(this, __hash_node_base::<*mut HashNodeCallProbabilities>::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn destroy_call_probabilities(this: *mut Self) {
        Self::__deallocate_node_list_builtin(this, (*this).__first_node.__next);
        UniquePtrBuiltinHashValueTypeHashNodePtrHashNodeBasePtrArray_2::destroy_2(&raw mut (*this).__bucket_list);
    }
}

impl HashTableI32FlatHashSet {
    #[inline]
    pub unsafe fn __deallocate_node_ephemeron_hash_table(
        this: *mut Self,
        __nd: *mut __hash_node<HashValueTypeI32FlatHashSet, PairEphemeronHashTableTaggedConst>,
    ) {
        let alloc_ = Self::__node_alloc(this);
        allocator_traits::<AllocatorEphemeronHashTable>::destroy_ephemeron_hash_table(
            *alloc_,
            __hash_node::<HashValueTypeI32FlatHashSet, PairEphemeronHashTableTaggedConst>::__get_value(__nd),
        );
        __destroy_at::<__hash_node<HashValueTypeI32FlatHashSet, PairEphemeronHashTableTaggedConst>, (), (), 0>(__nd);
        allocator_traits::<AllocatorEphemeronHashTable>::deallocate::<
            __hash_node<HashValueTypeI32FlatHashSet, PairEphemeronHashTableTaggedConst>,
        >(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_ephemeron_hash_table(
        this: *mut Self,
        mut __np: *mut HashNodeBaseEphemeronHashTable,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_ephemeron_hash_table(this, HashNodeBaseEphemeronHashTable::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn destroy_i32_flat_hash_set(this: *mut Self) {
        Self::__deallocate_node_list_ephemeron_hash_table(this, (*this).__first_node.__next);
        UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayEphemeronHashTable::destroy_2(
            &raw mut (*this).__bucket_list,
        );
    }

    pub unsafe fn clear_ephemeron_hash_table(this: *mut Self) {
        if *Self::size(this) > 0 {
            Self::__deallocate_node_list_ephemeron_hash_table(this, (*this).__first_node.__next);
            (*this).__first_node.__next = std::ptr::null_mut::<HashNodeBaseEphemeronHashTable>();
            let bc = Self::bucket_count(this);
            for __i in 0..bc {
                *UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayEphemeronHashTable::index(
                    &raw const (*this).__bucket_list,
                    __i,
                ) = std::ptr::null_mut::<HashNodeBaseEphemeronHashTable>();
            }
            *Self::size(this) = 0;
        }
    }

    pub unsafe fn find_ephemeron_hash_table(
        this: *mut Self,
        __k: *const Tagged<EphemeronHashTable>,
    ) -> HashIteratorEphemeronHashTable {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_tagged(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayEphemeronHashTable::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseEphemeronHashTable::__hash(nd) == hash
                        || __constrain_hash_2(HashNodeBaseEphemeronHashTable::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseEphemeronHashTable::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_ephemeron_hash_table(
                            __hash_node::<HashValueTypeI32FlatHashSet, PairEphemeronHashTableTaggedConst>::__get_value(
                                HashNodeBaseEphemeronHashTable::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return HashIteratorEphemeronHashTable::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableWeakScriptHandle {
    #[inline]
    pub unsafe fn __deallocate_node_native_module(this: *mut Self, __nd: *mut HashNodeWeakScriptHandle) {
        let alloc_ = Self::__node_alloc(this);
        allocator_traits::<allocator<HashNodeWeakScriptHandle>>::destroy_pair::<*mut NativeModule, WeakScriptHandle>(
            *alloc_,
            HashNodeWeakScriptHandle::__get_value(__nd),
        );
        __destroy_at::<HashNodeWeakScriptHandle, (), (), 0>(__nd);
        allocator_traits::<allocator<HashNodeWeakScriptHandle>>::deallocate::<HashNodeWeakScriptHandle>(
            alloc_, __nd, 1,
        );
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_native_module(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut HashNodeWeakScriptHandle>,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_native_module(
                this,
                __hash_node_base::<*mut HashNodeWeakScriptHandle>::__upcast(__np),
            );
            __np = next;
        }
    }

    pub unsafe fn destroy_weak_script_handle(this: *mut Self) {
        Self::__deallocate_node_list_native_module(this, (*this).__first_node.__next);
        UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayNativeModule_2::destroy_2(&raw mut (*this).__bucket_list);
    }
}

impl HashTableTraceStateObserver {
    #[inline]
    pub unsafe fn __assign_value_trace_state_observer(
        this: *mut Self,
        __lhs: *mut *mut TraceStateObserver,
        __rhs: *mut TraceStateObserver,
    ) {
        *__lhs = __rhs;
    }

    pub unsafe fn assign(this: *mut Self, __other: *const Self) -> *mut Self {
        if this as *const Self == __other {
            return this;
        }
        HashPtr::<*mut TraceStateObserver>::assign(Self::hash_function(this), *Self::hash_function_const(__other));
        equal_to::<*mut TraceStateObserver>::assign(Self::key_eq(this), *Self::key_eq_const(__other));
        *Self::max_load_factor(this) = Self::max_load_factor_const(__other);
        if Self::size_const(__other) == 0 {
            Self::clear_2(this);
            return this;
        }
        let bucket_count = Self::bucket_count(__other);
        if bucket_count != Self::bucket_count(this) {
            let bucket_list_del = UniquePtrTraceStateObserverPtrHashNodePtrHashNodeBasePtrArray::get_deleter(
                &raw mut (*this).__bucket_list,
            );
            UniquePtrTraceStateObserverPtrHashNodePtrHashNodeBasePtrArray::reset_with_ptr(
                &raw mut (*this).__bucket_list,
                allocator_traits::<allocator<*mut HashNodeBaseTraceStateObserver>>::allocate::<
                    *mut HashNodeBaseTraceStateObserver,
                >(
                    __bucket_list_deallocator::<allocator<*mut HashNodeBaseTraceStateObserver>>::__alloc(
                        bucket_list_del,
                    ),
                    bucket_count,
                ),
            );
            *__bucket_list_deallocator::<allocator<*mut HashNodeBaseTraceStateObserver>>::size(bucket_list_del) =
                bucket_count;
        }
        fill_n_hash_node_ptr___hash_node_base_ptr_ptr::<*mut TraceStateObserver, *mut TraceStateObserver>(
            UniquePtrTraceStateObserverPtrHashNodePtrHashNodeBasePtrArray::get_2(&raw const (*this).__bucket_list),
            bucket_count,
            &std::ptr::null_mut::<rt::c_void>(),
        );
        if (*this).__first_node.__next.is_null() {
            Self::__copy_construct(this, (*__other).__first_node.__next);
            (*this).__size = Self::size_const(__other);
            return this;
        }
        let mut other_iter = (*__other).__first_node.__next;
        let mut own_iter = HashNodeBaseTraceStateObserver::__ptr(&raw mut (*this).__first_node);
        let next = HashNodeBaseTraceStateObserver::__upcast((*own_iter).__next);
        Self::__assign_value_trace_state_observer(
            this,
            __hash_node::<*mut TraceStateObserver, *mut TraceStateObserver>::__get_value(next),
            *__hash_node::<*mut TraceStateObserver, *mut TraceStateObserver>::__get_value(
                HashNodeBaseTraceStateObserver::__upcast(other_iter),
            ),
        );
        (*next).__hash = HashNodeBaseTraceStateObserver::__hash(other_iter);
        let mut current_chash =
            __constrain_hash_2(HashNodeBaseTraceStateObserver::__hash((*own_iter).__next), bucket_count);
        *UniquePtrTraceStateObserverPtrHashNodePtrHashNodeBasePtrArray::index(
            &raw const (*this).__bucket_list,
            current_chash,
        ) = own_iter;
        other_iter = (*other_iter).__next;
        own_iter = (*own_iter).__next;
        // Go through the nodes of the incoming hash table and copy then into the destination hash table, reusing as many
        // existing nodes as posssible in the destination.
        while !other_iter.is_null() && !(*own_iter).__next.is_null() {
            let next_2 = HashNodeBaseTraceStateObserver::__upcast((*own_iter).__next);
            Self::__assign_value_trace_state_observer(
                this,
                __hash_node::<*mut TraceStateObserver, *mut TraceStateObserver>::__get_value(next_2),
                *__hash_node::<*mut TraceStateObserver, *mut TraceStateObserver>::__get_value(
                    HashNodeBaseTraceStateObserver::__upcast(other_iter),
                ),
            );
            (*next_2).__hash = HashNodeBaseTraceStateObserver::__hash(other_iter);
            let new_chash = __constrain_hash_2((*next_2).__hash, bucket_count);
            if new_chash != current_chash {
                *UniquePtrTraceStateObserverPtrHashNodePtrHashNodeBasePtrArray::index(
                    &raw const (*this).__bucket_list,
                    new_chash,
                ) = own_iter;
                current_chash = new_chash;
            }
            other_iter = (*other_iter).__next;
            own_iter = (*own_iter).__next;
        }
        // At this point we either have consumed the whole incoming hash table, or we don't have any more nodes to reuse in
        // the destination. Either continue with constructing new nodes, or deallocate the left over nodes.
        if !(*own_iter).__next.is_null() {
            Self::__deallocate_node_list(this, (*own_iter).__next);
            (*own_iter).__next = std::ptr::null_mut::<HashNodeBaseTraceStateObserver>();
        } else {
            Self::__copy_construct_with_own_iter(this, other_iter, own_iter, current_chash);
        }
        (*this).__size = Self::size_const(__other);
        this
    }
}

impl HashTableAbstractCode {
    #[inline]
    pub unsafe fn with_hf(
        __hf: *const EnumerateCompiledFunctionsClosure,
        __eql: *const equal_to<PairSharedFunctionInfoTagged>,
    ) -> Self {
        Self {
            __bucket_list: UniquePtrTaggedPairHashNodePtrHashNodeBasePtrArray::with_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
                &mut __bucket_list_deallocator::<allocator<*mut HashNodeBaseSharedFunctionInfo>>::new(),
            ),
            __first_node: HashNodeBaseSharedFunctionInfo::new(),
            __size: 0,
            __max_load_factor: 1.0,
            _of: std::marker::PhantomData,
        }
    }

    pub unsafe fn __node_insert_unique_prepare_abstract_code(
        this: *mut Self,
        __hash: usize,
        __value: *mut PairSharedFunctionInfoTagged,
    ) -> *mut HashNodeBaseSharedFunctionInfo {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr =
                *UniquePtrTaggedPairHashNodePtrHashNodeBasePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (HashNodeBaseSharedFunctionInfo::__hash(ndptr) == __hash
                        || __constrain_hash_2(HashNodeBaseSharedFunctionInfo::__hash(ndptr), bc) == chash)
                {
                    if HashNodeBaseSharedFunctionInfo::__hash(ndptr) == __hash
                        && (*Self::key_eq(this)).call_pair(
                            *__hash_node::<PairSharedFunctionInfoTagged, PairSharedFunctionInfoTagged>::__get_value(
                                HashNodeBaseSharedFunctionInfo::__upcast(ndptr),
                            ),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size(this)).wrapping_add(1) as f32 / *Self::max_load_factor(this),
                ))),
            );
        }
        std::ptr::null_mut::<HashNodeBaseSharedFunctionInfo>()
    }

    pub unsafe fn __node_insert_unique_abstract_code(
        this: *mut Self,
        __nd: *mut __hash_node<PairSharedFunctionInfoTagged, PairSharedFunctionInfoTagged>,
    ) -> pair<HashIteratorSharedFunctionInfo, bool> {
        (*__nd).__hash = EnumerateCompiledFunctionsClosure::call(
            Self::hash_function(this),
            *__hash_node::<PairSharedFunctionInfoTagged, PairSharedFunctionInfoTagged>::__get_value(__nd),
        );
        let mut existing_node = Self::__node_insert_unique_prepare_abstract_code(
            this,
            HashNodeBaseSharedFunctionInfo::__hash(__nd as *const HashNodeBaseSharedFunctionInfo),
            __hash_node::<PairSharedFunctionInfoTagged, PairSharedFunctionInfoTagged>::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = HashNodeBaseSharedFunctionInfo::__ptr(__nd as *mut HashNodeBaseSharedFunctionInfo);
            inserted = true;
        }
        pair::with_u1(HashIteratorSharedFunctionInfo::with_node(existing_node), inserted)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: Tagged<SharedFunctionInfo>,
        __args_2: Tagged<AbstractCode>,
    ) -> UniquePtrSharedFunctionInfo {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrSharedFunctionInfo::with_p_move(
            allocator_traits::<AllocatorSharedFunctionInfo>::allocate::<
                __hash_node<PairSharedFunctionInfoTagged, PairSharedFunctionInfoTagged>,
            >(na, 1),
            __hash_node_destructor::<AllocatorSharedFunctionInfo>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_2::<
            PairSharedFunctionInfoTagged,
            Tagged<SharedFunctionInfo>,
            Tagged<AbstractCode>,
            Tagged<SharedFunctionInfo>,
            Tagged<AbstractCode>,
            *mut Tagged<SharedFunctionInfo>,
            *mut Tagged<AbstractCode>,
        >(UniquePtrSharedFunctionInfo::deref(&raw const h), /* hash = */ 0, *na, __args, __args_2);
        (*UniquePtrSharedFunctionInfo::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrSharedFunctionInfo::arrow(&raw const h)).__hash = EnumerateCompiledFunctionsClosure::call(
            Self::hash_function(this),
            *__hash_node::<PairSharedFunctionInfoTagged, PairSharedFunctionInfoTagged>::__get_value(
                UniquePtrSharedFunctionInfo::arrow(&raw const h),
            ),
        );
        core::mem::forget(_h);
        h
    }
}

impl HashTableCodeEntry {
    pub unsafe fn __move_assign_code_entry(this: *mut Self, __u: *mut Self, p2: integral_constant<bool>) {
        Self::clear_2(this);
        UniquePtrCodeEntryPtrHashNodePtrHashNodeBasePtrArray::reset_with_ptr(
            &raw mut (*this).__bucket_list,
            UniquePtrCodeEntryPtrHashNodePtrHashNodeBasePtrArray::release(&raw mut (*__u).__bucket_list),
        );
        *__bucket_list_deallocator::<allocator<*mut HashNodeBaseCodeEntry>>::size(
            UniquePtrCodeEntryPtrHashNodePtrHashNodeBasePtrArray::get_deleter(&raw mut (*this).__bucket_list),
        ) = *__bucket_list_deallocator::<allocator<*mut HashNodeBaseCodeEntry>>::size(
            UniquePtrCodeEntryPtrHashNodePtrHashNodeBasePtrArray::get_deleter(&raw mut (*__u).__bucket_list),
        );
        *__bucket_list_deallocator::<allocator<*mut HashNodeBaseCodeEntry>>::size(
            UniquePtrCodeEntryPtrHashNodePtrHashNodeBasePtrArray::get_deleter(&raw mut (*__u).__bucket_list),
        ) = 0;
        Self::__move_assign_alloc(this, __u);
        *Self::size(this) = *Self::size(__u);
        *Self::max_load_factor(this) = *Self::max_load_factor(__u);
        (*this).__first_node.__next = (*__u).__first_node.__next;
        if *Self::size(this) > 0 {
            *UniquePtrCodeEntryPtrHashNodePtrHashNodeBasePtrArray::index(
                &raw const (*this).__bucket_list,
                __constrain_hash_2(
                    HashNodeBaseCodeEntry::__hash((*this).__first_node.__next),
                    Self::bucket_count(this),
                ),
            ) = HashNodeBaseCodeEntry::__ptr(&raw mut (*this).__first_node);
            (*__u).__first_node.__next = std::ptr::null_mut::<HashNodeBaseCodeEntry>();
            *Self::size(__u) = 0;
        }
    }

    pub unsafe fn find_code_entry(this: *mut Self, __k: *const *mut CodeEntry) -> HashIteratorCodeEntry {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd =
                *UniquePtrCodeEntryPtrHashNodePtrHashNodeBasePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseCodeEntry::__hash(nd) == hash
                        || __constrain_hash_2(HashNodeBaseCodeEntry::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseCodeEntry::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            *__hash_node::<*mut CodeEntry, *mut CodeEntry>::__get_value(
                                HashNodeBaseCodeEntry::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return HashIteratorCodeEntry::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableScript {
    pub unsafe fn clear_string16(this: *mut Self) {
        if *Self::size(this) > 0 {
            Self::__deallocate_node_list_hash_value_type___hash_node_ptr___hash_node_base_ptr_4(
                this,
                (*this).__first_node.__next,
            );
            (*this).__first_node.__next = std::ptr::null_mut::<__hash_node_base<*mut HashNodeScript>>();
            let bc = Self::bucket_count(this);
            for __i in 0..bc {
                *UniquePtrString16HashValueTypeHashNodePtrHashNodeBasePtrArray_2::index(
                    &raw const (*this).__bucket_list,
                    __i,
                ) = std::ptr::null_mut::<__hash_node_base<*mut HashNodeScript>>();
            }
            *Self::size(this) = 0;
        }
    }
}

impl HashTableU32Vector {
    pub unsafe fn __node_insert_unique_prepare_u32_vector(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<u32, VectorU32Allocator>,
    ) -> *mut __hash_node_base<*mut HashNodeU32Vector> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_2::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeU32Vector>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeU32Vector>::__hash(ndptr), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeU32Vector>::__hash(ndptr) == __hash
                        && (*Self::key_eq(this)).call_u32(
                            HashNodeU32Vector::__get_value(__hash_node_base::<*mut HashNodeU32Vector>::__upcast(ndptr)),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size(this)).wrapping_add(1) as f32 / *Self::max_load_factor(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeU32Vector>>()
    }

    pub unsafe fn __node_insert_unique_u32_vector(
        this: *mut Self,
        __nd: *mut HashNodeU32Vector,
    ) -> PairU32HashValueTypeHashNodePtrHashIterator_2 {
        (*__nd).__hash = (*Self::hash_function(this)).call_u32(HashNodeU32Vector::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare_u32_vector(
            this,
            __hash_node_base::<*mut HashNodeU32Vector>::__hash(__nd as *const __hash_node_base<*mut HashNodeU32Vector>),
            HashNodeU32Vector::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeU32Vector>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeU32Vector>,
            );
            inserted = true;
        }
        PairU32HashValueTypeHashNodePtrHashIterator_2::with_u1(
            __hash_iterator::<*mut HashNodeU32Vector>::with_node(existing_node),
            inserted,
        )
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: *const i32,
        __args_2: *mut VectorU32Allocator,
    ) -> UniquePtrU32HashValueTypeHashNodeU32Vector {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrU32HashValueTypeHashNodeU32Vector::with_p_move(
            allocator_traits::<allocator<HashNodeU32Vector>>::allocate::<HashNodeU32Vector>(na, 1),
            __hash_node_destructor::<allocator<HashNodeU32Vector>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_2::<
            __hash_value_type<u32, VectorU32Allocator>,
            u32,
            VectorU32Allocator,
            i32,
            *mut VectorU32Allocator,
            *const i32,
            VectorU32Allocator,
        >(
            UniquePtrU32HashValueTypeHashNodeU32Vector::deref(&raw const h), /* hash = */ 0, *na, *__args, __args_2
        );
        (*UniquePtrU32HashValueTypeHashNodeU32Vector::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrU32HashValueTypeHashNodeU32Vector::arrow(&raw const h)).__hash = (*Self::hash_function(this))
            .call_u32(HashNodeU32Vector::__get_value(UniquePtrU32HashValueTypeHashNodeU32Vector::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }
}

impl HashTableUsizePtr {
    pub unsafe fn __node_insert_unique_prepare_usize(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<u32, *mut usize>,
    ) -> *mut __hash_node_base<*mut HashNodeUsizePtr> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_5::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeUsizePtr>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeUsizePtr>::__hash(ndptr), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeUsizePtr>::__hash(ndptr) == __hash
                        && (*Self::key_eq(this)).call_usize(
                            *HashNodeUsizePtr::__get_value(__hash_node_base::<*mut HashNodeUsizePtr>::__upcast(ndptr)),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size(this)).wrapping_add(1) as f32 / *Self::max_load_factor(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeUsizePtr>>()
    }

    pub unsafe fn __node_insert_unique_usize(
        this: *mut Self,
        __nd: *mut HashNodeUsizePtr,
    ) -> PairU32HashValueTypeHashNodePtrHashIterator_5 {
        (*__nd).__hash = (*Self::hash_function(this)).call_u32(*HashNodeUsizePtr::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare_usize(
            this,
            __hash_node_base::<*mut HashNodeUsizePtr>::__hash(__nd as *const __hash_node_base<*mut HashNodeUsizePtr>),
            HashNodeUsizePtr::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node =
                __hash_node_base::<*mut HashNodeUsizePtr>::__ptr(__nd as *mut __hash_node_base<*mut HashNodeUsizePtr>);
            inserted = true;
        }
        PairU32HashValueTypeHashNodePtrHashIterator_5::with_u1(
            __hash_iterator::<*mut HashNodeUsizePtr>::with_node(existing_node),
            inserted,
        )
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: i32,
        __args_2: *mut usize,
    ) -> UniquePtrU32HashValueTypeHashNodeUsizePtr {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrU32HashValueTypeHashNodeUsizePtr::with_p_move(
            allocator_traits::<allocator<HashNodeUsizePtr>>::allocate::<HashNodeUsizePtr>(na, 1),
            __hash_node_destructor::<allocator<HashNodeUsizePtr>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_2::<
            __hash_value_type<u32, *mut usize>,
            u32,
            *mut usize,
            i32,
            *mut usize,
            i32,
            *mut *mut usize,
        >(UniquePtrU32HashValueTypeHashNodeUsizePtr::deref(&raw const h), /* hash = */ 0, *na, __args, __args_2);
        (*UniquePtrU32HashValueTypeHashNodeUsizePtr::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrU32HashValueTypeHashNodeUsizePtr::arrow(&raw const h)).__hash = (*Self::hash_function(this))
            .call_u32(*HashNodeUsizePtr::__get_value(UniquePtrU32HashValueTypeHashNodeUsizePtr::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }
}

impl HashTableNativeContextTagInfo {
    pub unsafe fn __node_insert_unique_prepare_native_context_tag_info(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<TaggedHeapObject, NativeContextTagInfo>,
    ) -> *mut __hash_node_base<*mut HashNodeNativeContextTagInfo> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayHeapObject_4::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeNativeContextTagInfo>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeNativeContextTagInfo>::__hash(ndptr), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeNativeContextTagInfo>::__hash(ndptr) == __hash
                        && (*Self::key_eq(this)).call_heap_object(
                            HashNodeNativeContextTagInfo::__get_value(__hash_node_base::<
                                *mut HashNodeNativeContextTagInfo,
                            >::__upcast(ndptr)),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size(this)).wrapping_add(1) as f32 / *Self::max_load_factor(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeNativeContextTagInfo>>()
    }

    pub unsafe fn __node_insert_unique_native_context_tag_info(
        this: *mut Self,
        __nd: *mut HashNodeNativeContextTagInfo,
    ) -> PairHeapObjectTaggedHashValueTypeHashNodePtrHashIterator_3 {
        (*__nd).__hash = (*Self::hash_function(this)).call_heap_object(HashNodeNativeContextTagInfo::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare_native_context_tag_info(
            this,
            __hash_node_base::<*mut HashNodeNativeContextTagInfo>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeNativeContextTagInfo>,
            ),
            HashNodeNativeContextTagInfo::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeNativeContextTagInfo>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeNativeContextTagInfo>,
            );
            inserted = true;
        }
        PairHeapObjectTaggedHashValueTypeHashNodePtrHashIterator_3::with_u1(
            __hash_iterator::<*mut HashNodeNativeContextTagInfo>::with_node(existing_node),
            inserted,
        )
    }

    pub unsafe fn find_heap_object_tagged_hash_value_type(
        this: *mut Self,
        __k: *const TaggedHeapObject,
    ) -> __hash_iterator<*mut HashNodeNativeContextTagInfo> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_heap_object_tagged(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayHeapObject_4::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeNativeContextTagInfo>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeNativeContextTagInfo>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeNativeContextTagInfo>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_heap_object_tagged(
                            HashNodeNativeContextTagInfo::__get_value(__hash_node_base::<
                                *mut HashNodeNativeContextTagInfo,
                            >::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: TaggedJSPrototype,
        __args_2: NativeContextTagInfo,
    ) -> UniquePtrHeapObjectTaggedHashValueTypeHashNodeNativeContextTagInfo {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrHeapObjectTaggedHashValueTypeHashNodeNativeContextTagInfo::with_p_move(
            allocator_traits::<allocator<HashNodeNativeContextTagInfo>>::allocate::<HashNodeNativeContextTagInfo>(
                na, 1,
            ),
            __hash_node_destructor::<allocator<HashNodeNativeContextTagInfo>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_2::<
            __hash_value_type<TaggedHeapObject, NativeContextTagInfo>,
            TaggedHeapObject,
            NativeContextTagInfo,
            TaggedJSPrototype,
            NativeContextTagInfo,
            TaggedJSPrototype,
            NativeContextTagInfo,
        >(
            UniquePtrHeapObjectTaggedHashValueTypeHashNodeNativeContextTagInfo::deref(&raw const h),
            /* hash = */ 0,
            *na,
            __args,
            __args_2,
        );
        (*UniquePtrHeapObjectTaggedHashValueTypeHashNodeNativeContextTagInfo::get_deleter(&raw mut h))
            .__value_constructed = true;
        (*UniquePtrHeapObjectTaggedHashValueTypeHashNodeNativeContextTagInfo::arrow(&raw const h)).__hash =
            (*Self::hash_function(this)).call_heap_object(HashNodeNativeContextTagInfo::__get_value(
                UniquePtrHeapObjectTaggedHashValueTypeHashNodeNativeContextTagInfo::arrow(&raw const h),
            ));
        core::mem::forget(_h);
        h
    }
}

impl HashTablePackNodePtr {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<OpIndex, *mut PackNode>,
    ) -> *mut __hash_node_base<*mut HashNodePackNode> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrOpIndexHashValueTypeHashNodePtrHashNodeBasePtrArray_3::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodePackNode>::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodePackNode>::__hash(ndptr), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodePackNode>::__hash(ndptr) == __hash
                        && (*Self::key_eq(this)).call_pack_node(
                            *HashNodePackNode::__get_value(__hash_node_base::<*mut HashNodePackNode>::__upcast(ndptr)),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size(this)).wrapping_add(1) as f32 / *Self::max_load_factor(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodePackNode>>()
    }

    pub unsafe fn __node_handle_merge_unique(this: *mut Self, __source: *mut Self) {
        let mut it = Self::begin(__source);
        while ne::<__hash_value_type<OpIndex, *mut PackNode>, pair<OpIndex, *mut PackNode>>(it, Self::end(__source)) {
            let src_ptr = __hash_node_base::<*mut HashNodePackNode>::__upcast(it.__node);
            let hash = (*Self::hash_function(this)).call_op_index(*HashNodePackNode::__get_value(src_ptr));
            let existing_node = Self::__node_insert_unique_prepare(this, hash, HashNodePackNode::__get_value(src_ptr));
            let prev_iter = __hash_iterator::<*mut HashNodePackNode>::post_inc(&raw mut it, 0);
            if existing_node.is_null() {
                UniquePtrOpIndexHashValueTypeHashNodePackNodePtr::release(
                    &mut rt::scoped(Self::remove(
                        __source,
                        __hash_const_iterator::<*mut HashNodePackNode>::from___hash_node(prev_iter),
                    ))
                    .0,
                );
                (*src_ptr).__hash = hash;
                Self::__node_insert_unique_perform(this, src_ptr);
            }
        }
    }

    pub unsafe fn find_op_index_hash_value_type(
        this: *mut Self,
        __k: *const OpIndex,
    ) -> __hash_iterator<*mut HashNodePackNode> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_2(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrOpIndexHashValueTypeHashNodePtrHashNodeBasePtrArray_3::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodePackNode>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodePackNode>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodePackNode>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_op_index_2(
                            *HashNodePackNode::__get_value(__hash_node_base::<*mut HashNodePackNode>::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableOpIndexOpIndexZoneAllocator {
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut OpIndex,
    ) -> *mut HashNodeBaseOpIndexHashNodePtr {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrOpIndexHashNodePtrHashNodeBasePtrArrayOpIndexHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (HashNodeBaseOpIndexHashNodePtr::__hash(ndptr) == __hash
                        || __constrain_hash_2(HashNodeBaseOpIndexHashNodePtr::__hash(ndptr), bc) == chash)
                {
                    if HashNodeBaseOpIndexHashNodePtr::__hash(ndptr) == __hash
                        && (*Self::key_eq(this)).call_op_index(
                            *__hash_node::<OpIndex, OpIndex>::__get_value(HashNodeBaseOpIndexHashNodePtr::__upcast(
                                ndptr,
                            )),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size(this)).wrapping_add(1) as f32 / *Self::max_load_factor(this),
                ))),
            );
        }
        std::ptr::null_mut::<HashNodeBaseOpIndexHashNodePtr>()
    }

    pub unsafe fn __node_handle_merge_unique(this: *mut Self, __source: *mut Self) {
        let mut it = Self::begin(__source);
        while ne::<OpIndex, OpIndex>(it, Self::end(__source)) {
            let src_ptr = HashNodeBaseOpIndexHashNodePtr::__upcast(it.__node);
            let hash = (*Self::hash_function(this)).call(*__hash_node::<OpIndex, OpIndex>::__get_value(src_ptr));
            let existing_node =
                Self::__node_insert_unique_prepare(this, hash, __hash_node::<OpIndex, OpIndex>::__get_value(src_ptr));
            let prev_iter = HashIteratorOpIndexHashNodePtr::post_inc(&raw mut it, 0);
            if existing_node.is_null() {
                UniquePtrOpIndexHashNodeOpIndexHashNodeZoneAllocatorHashNodeDestructor::release(
                    &mut rt::scoped(Self::remove(
                        __source,
                        HashConstIteratorOpIndexHashNodePtr::from___hash_node(prev_iter),
                    ))
                    .0,
                );
                (*src_ptr).__hash = hash;
                Self::__node_insert_unique_perform(this, src_ptr);
            }
        }
    }

    pub unsafe fn find_const_op_index(this: *const Self, __k: *const OpIndex) -> HashConstIteratorOpIndexHashNodePtr {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash = (*Self::hash_function_const(this)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrOpIndexHashNodePtrHashNodeBasePtrArrayOpIndexHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == HashNodeBaseOpIndexHashNodePtr::__hash(nd)
                        || __constrain_hash_2(HashNodeBaseOpIndexHashNodePtr::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseOpIndexHashNodePtr::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call_op_index(
                            *__hash_node::<OpIndex, OpIndex>::__get_value(HashNodeBaseOpIndexHashNodePtr::__upcast(nd)),
                            *__k,
                        )
                    {
                        return HashConstIteratorOpIndexHashNodePtr::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_const(this)
    }
}

impl HashTableMemoryChunk {
    pub unsafe fn find_memory_chunk(this: *mut Self, __k: *const *const MemoryChunk) -> HashIteratorMemoryChunk {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd =
                *UniquePtrMemoryChunkPtrHashNodePtrHashNodeBasePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseMemoryChunk::__hash(nd) == hash
                        || __constrain_hash_2(HashNodeBaseMemoryChunk::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseMemoryChunk::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_3(
                            *__hash_node::<*const MemoryChunk, *const MemoryChunk>::__get_value(
                                HashNodeBaseMemoryChunk::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return HashIteratorMemoryChunk::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn find_const_memory_chunk(
        this: *const Self,
        __k: *const *const MemoryChunk,
    ) -> HashConstIteratorMemoryChunk {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash = (*Self::hash_function_const(this)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd =
                *UniquePtrMemoryChunkPtrHashNodePtrHashNodeBasePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == HashNodeBaseMemoryChunk::__hash(nd)
                        || __constrain_hash_2(HashNodeBaseMemoryChunk::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseMemoryChunk::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call_3(
                            *__hash_node::<*const MemoryChunk, *const MemoryChunk>::__get_value(
                                HashNodeBaseMemoryChunk::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return HashConstIteratorMemoryChunk::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_const(this)
    }
}

impl HashTableOpIndexSnapshotTableKeyDoublyThreadedList {
    pub unsafe fn find_i32___hash_value_type(
        this: *mut Self,
        __k: *const i32,
    ) -> HashIteratorI32HashValueTypeHashNodePtr_7 {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_i32_2(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseI32HashValueTypeHashNodePtr_7::__hash(nd) == hash
                        || __constrain_hash_2(HashNodeBaseI32HashValueTypeHashNodePtr_7::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseI32HashValueTypeHashNodePtr_7::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_pair_2(
                            __hash_node::<HashValueTypeOpIndex, PairI32ConstOpIndex_2>::__get_value(
                                HashNodeBaseI32HashValueTypeHashNodePtr_7::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return HashIteratorI32HashValueTypeHashNodePtr_7::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableVariableTrackerState {
    pub unsafe fn find_u32___hash_value_type(
        this: *mut Self,
        __k: *const u32,
    ) -> __hash_iterator<*mut HashNodeVariableTrackerState> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_2(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_4::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeVariableTrackerState>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeVariableTrackerState>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeVariableTrackerState>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_u32(
                            HashNodeVariableTrackerState::__get_value(__hash_node_base::<
                                *mut HashNodeVariableTrackerState,
                            >::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn find_const_u32___hash_value_type(
        this: *const Self,
        __k: *const u32,
    ) -> __hash_const_iterator<*mut HashNodeVariableTrackerState> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash = (*Self::hash_function_const(this)).call_x_2(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_4::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut HashNodeVariableTrackerState>::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeVariableTrackerState>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeVariableTrackerState>::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call_y_u32(
                            HashNodeVariableTrackerState::__get_value(__hash_node_base::<
                                *mut HashNodeVariableTrackerState,
                            >::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_const(this)
    }

    pub unsafe fn __construct_node_hash_u32(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair<u32, VariableTrackerState>,
    ) -> UniquePtrU32HashValueTypeHashNodeVariableTrackerState {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrU32HashValueTypeHashNodeVariableTrackerState::with_p_move(
            allocator_traits::<ZoneAllocator<HashNodeVariableTrackerState>>::allocate::<HashNodeVariableTrackerState>(
                na, 1,
            ),
            __hash_node_destructor::<ZoneAllocator<HashNodeVariableTrackerState>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_ref_hash_value_type___hash_node::<
            u32,
            VariableTrackerState,
            *mut ZoneAllocator<HashNodeVariableTrackerState>,
            *mut pair<u32, VariableTrackerState>,
            ZoneAllocator<HashNodeVariableTrackerState>,
        >(
            UniquePtrU32HashValueTypeHashNodeVariableTrackerState::deref(&raw const h),
            /* hash = */ __hash,
            na,
            __args,
        );
        (*UniquePtrU32HashValueTypeHashNodeVariableTrackerState::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableFunctionTypeFeedback {
    pub unsafe fn find_u32___hash_value_type(
        this: *mut Self,
        __k: *const u32,
    ) -> __hash_iterator<*mut HashNodeFunctionTypeFeedback> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_u32(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrU32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrAllocatorBucketListDeallocator_8::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeFunctionTypeFeedback>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeFunctionTypeFeedback>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeFunctionTypeFeedback>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_u32(
                            HashNodeFunctionTypeFeedback::__get_value(__hash_node_base::<
                                *mut HashNodeFunctionTypeFeedback,
                            >::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableU32JSDispatchHandle {
    pub unsafe fn find_js_dispatch_handle(
        this: *mut Self,
        __k: *const StrongAlias<JSDispatchHandleAliasTag, u32>,
    ) -> HashIteratorJSDispatchHandle {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_js_dispatch_handle(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrStrongAlias::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseJSDispatchHandle::__hash(nd) == hash
                        || __constrain_hash_2(HashNodeBaseJSDispatchHandle::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseJSDispatchHandle::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_js_dispatch_handle(
                            *__hash_node::<HashValueTypeU32, PairJSDispatchHandleStrongAliasConst>::__get_value(
                                HashNodeBaseJSDispatchHandle::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return HashIteratorJSDispatchHandle::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __construct_node_hash_js_dispatch_handle(
        this: *mut Self,
        __hash: usize,
        __args: piecewise_construct_t,
        __args_3: TupleJSDispatchHandle,
        __args_4: tuple<*mut u32>,
    ) -> UniquePtrJSDispatchHandle {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrJSDispatchHandle::with_p_move(
            allocator_traits::<AllocatorJSDispatchHandleHashValueTypeHashNode>::allocate::<
                __hash_node<HashValueTypeU32, PairJSDispatchHandleStrongAliasConst>,
            >(na, 1),
            __hash_node_destructor::<AllocatorJSDispatchHandleHashValueTypeHashNode>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_hash_value_type___hash_node_ptr_move_tuple::<
            StrongAlias<JSDispatchHandleAliasTag, u32>,
            u32,
            *const StrongAlias<JSDispatchHandleAliasTag, u32>,
            tuple<*mut u32>,
        >(UniquePtrJSDispatchHandle::deref(&raw const h), /* hash = */ __hash, *na, __args, __args_3, __args_4);
        (*UniquePtrJSDispatchHandle::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTablePerIsolateThreadData {
    pub unsafe fn find_thread_id(
        this: *mut Self,
        __k: *const ThreadId,
    ) -> __hash_iterator<*mut HashNodePerIsolateThreadData> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_thread_id(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrThreadIdHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodePerIsolateThreadData>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodePerIsolateThreadData>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodePerIsolateThreadData>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_thread_id(
                            *HashNodePerIsolateThreadData::__get_value(__hash_node_base::<
                                *mut HashNodePerIsolateThreadData,
                            >::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableHeapObjectTaggedUnorderedSetUniquePtr {
    pub unsafe fn find_base_page(
        this: *mut Self,
        __k: *const *mut BasePage,
    ) -> __hash_iterator<*mut HashNodeHeapObjectTaggedUnorderedSetUniquePtr> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_base_page(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayBasePage::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeHeapObjectTaggedUnorderedSetUniquePtr>::__hash(nd) == hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut HashNodeHeapObjectTaggedUnorderedSetUniquePtr>::__hash(nd),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut HashNodeHeapObjectTaggedUnorderedSetUniquePtr>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y(
                            *HashNodeHeapObjectTaggedUnorderedSetUniquePtr::__get_value(__hash_node_base::<
                                *mut HashNodeHeapObjectTaggedUnorderedSetUniquePtr,
                            >::__upcast(
                                nd
                            )),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableU32Builtin {
    pub unsafe fn find_builtin_hash_value_type(
        this: *mut Self,
        __k: *const Builtin,
    ) -> __hash_iterator<*mut HashNodeU32Builtin> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_builtin(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrBuiltinHashValueTypeHashNodePtrHashNodeBasePtrArray_3::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeU32Builtin>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeU32Builtin>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeU32Builtin>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_pair(
                            *HashNodeU32Builtin::__get_value(__hash_node_base::<*mut HashNodeU32Builtin>::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableProfileNode {
    pub unsafe fn find_code_entry_and_position(
        this: *mut Self,
        __k: *const CodeEntryAndPosition,
    ) -> __hash_iterator<*mut HashNodeProfileNode> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_code_entry_and_position(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrCodeEntryAndPositionHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeProfileNode>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeProfileNode>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeProfileNode>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_code_entry_and_position(
                            HashNodeProfileNode::__get_value(__hash_node_base::<*mut HashNodeProfileNode>::__upcast(
                                nd,
                            )),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableUsizeHeapObject {
    pub unsafe fn find_heap_object_handle_hash_value_type(
        this: *mut Self,
        __k: *const Handle<HeapObject>,
    ) -> HashIteratorHeapObjectHandleHashValueTypeHashNodePtr {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_heap_object_handle(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrHandleHeapObject::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseHeapObjectHandleHashValueTypeHashNodePtr::__hash(nd) == hash
                        || __constrain_hash_2(HashNodeBaseHeapObjectHandleHashValueTypeHashNodePtr::__hash(nd), bc)
                            == chash)
                {
                    if HashNodeBaseHeapObjectHandleHashValueTypeHashNodePtr::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_heap_object_handle(
                            *__hash_node::<HashValueTypeUsizeHeapObject, PairHeapObjectHandleConst>::__get_value(
                                HashNodeBaseHeapObjectHandleHashValueTypeHashNodePtr::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return HashIteratorHeapObjectHandleHashValueTypeHashNodePtr::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableStringUnorderedMap {
    pub unsafe fn find_instance_type(
        this: *mut Self,
        __k: *const InstanceType,
    ) -> __hash_iterator<*mut HashNodeString> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_instance_type(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrInstanceTypeHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeString>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeString>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeString>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_instance_type(
                            HashNodeString::__get_value(__hash_node_base::<*mut HashNodeString>::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableModuleTypeIndex {
    pub unsafe fn find_function_sig(this: *mut Self, __k: *const Signature<ValueType>) -> HashIteratorFunctionSig {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_function_sig(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrSignature::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseFunctionSig::__hash(nd) == hash
                        || __constrain_hash_2(HashNodeBaseFunctionSig::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseFunctionSig::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_pair_4(
                            __hash_node::<HashValueTypeModuleTypeIndex, PairFunctionSigSignatureConst>::__get_value(
                                HashNodeBaseFunctionSig::__upcast(nd),
                            ),
                            __k,
                        )
                    {
                        return HashIteratorFunctionSig::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __construct_node_hash_function_sig(
        this: *mut Self,
        __hash: usize,
        __args: *const Signature<ValueType>,
        __args_3: *mut ModuleTypeIndex,
    ) -> UniquePtrFunctionSig {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrFunctionSig::with_p_move(
            allocator_traits::<ZoneAllocatorFunctionSig>::allocate::<
                __hash_node<HashValueTypeModuleTypeIndex, PairFunctionSigSignatureConst>,
            >(na, 1),
            __hash_node_destructor::<ZoneAllocatorFunctionSig>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_usize::<
            Signature<ValueType>,
            ModuleTypeIndex,
            *mut ZoneAllocatorFunctionSig,
            *const Signature<ValueType>,
            ModuleTypeIndex,
            ZoneAllocatorFunctionSig,
            *const Signature<ValueType>,
            *mut ModuleTypeIndex,
        >(UniquePtrFunctionSig::deref(&raw const h), /* hash = */ __hash, na, __args, *__args_3);
        (*UniquePtrFunctionSig::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableStrHeapObject {
    pub unsafe fn find_heap_object_tagged_hash_value_type(
        this: *mut Self,
        __k: *const TaggedHeapObject,
    ) -> __hash_iterator<*mut HashNodeStrHeapObject> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_heap_object_tagged(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayHeapObject::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeStrHeapObject>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeStrHeapObject>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeStrHeapObject>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_heap_object_tagged_pair(
                            *HashNodeStrHeapObject::__get_value(
                                __hash_node_base::<*mut HashNodeStrHeapObject>::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableJSObjectFieldStats {
    pub unsafe fn find_map(this: *mut Self, __k: *const Tagged<Map>) -> HashIteratorMap {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_tagged(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayMap::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseMap::__hash(nd) == hash
                        || __constrain_hash_2(HashNodeBaseMap::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseMap::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_map(
                            *__hash_node::<HashValueTypeJSObjectFieldStats, PairMapTaggedConst>::__get_value(
                                HashNodeBaseMap::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return HashIteratorMap::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableNodePtrZoneVector {
    pub unsafe fn find_node_ptr_hash_value_type(
        this: *mut Self,
        __k: *const *mut Node,
    ) -> HashIteratorNodePtrHashValueTypeHashNodePtr {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_ptr::<Node>(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayNode_3::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseNodePtrHashValueTypeHashNodePtr::__hash(nd) == hash
                        || __constrain_hash_2(HashNodeBaseNodePtrHashValueTypeHashNodePtr::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseNodePtrHashValueTypeHashNodePtr::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_ptr_pair_3(
                            __hash_node::<HashValueTypeNodePtrZoneVector, PairNodePtrConst>::__get_value(
                                HashNodeBaseNodePtrHashValueTypeHashNodePtr::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return HashIteratorNodePtrHashValueTypeHashNodePtr::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTablePropertyAccessInfo {
    pub unsafe fn find_property_access_target(
        this: *mut Self,
        __k: *const PropertyAccessTarget,
    ) -> __hash_iterator<*mut HashNodePropertyAccessInfo> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_property_access_target(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrPropertyAccessTargetHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodePropertyAccessInfo>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodePropertyAccessInfo>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodePropertyAccessInfo>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_property_access_target(
                            HashNodePropertyAccessInfo::__get_value(
                                __hash_node_base::<*mut HashNodePropertyAccessInfo>::__upcast(nd),
                            ),
                            __k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableGapJumpRecordRecord {
    pub unsafe fn find_rpo_number(this: *mut Self, __k: *const RpoNumber) -> HashIteratorRpoNumber {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_rpo_number(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrRpoNumberHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseRpoNumber::__hash(nd) == hash
                        || __constrain_hash_2(HashNodeBaseRpoNumber::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseRpoNumber::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_rpo_number(
                            __hash_node::<HashValueTypeGapJumpRecordRecord, PairRpoNumberConst>::__get_value(
                                HashNodeBaseRpoNumber::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return HashIteratorRpoNumber::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableOpIndexSnapshotTableKey {
    pub unsafe fn find_wasm_memory_address(
        this: *mut Self,
        __k: *const WasmMemoryAddress,
    ) -> __hash_iterator<*mut HashNodeOpIndexSnapshotTableKey> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_3(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrWasmMemoryAddressHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeOpIndexSnapshotTableKey>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeOpIndexSnapshotTableKey>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeOpIndexSnapshotTableKey>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_wasm_memory_address(
                            HashNodeOpIndexSnapshotTableKey::__get_value(__hash_node_base::<
                                *mut HashNodeOpIndexSnapshotTableKey,
                            >::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableBytecodeSequenceNode {
    pub unsafe fn find_bytecode(
        this: *mut Self,
        __k: *const Bytecode,
    ) -> __hash_iterator<*mut HashNodeBytecodeSequenceNode> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_bytecode(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrBytecodeHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeBytecodeSequenceNode>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeBytecodeSequenceNode>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeBytecodeSequenceNode>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_bytecode(
                            *HashNodeBytecodeSequenceNode::__get_value(__hash_node_base::<
                                *mut HashNodeBytecodeSequenceNode,
                            >::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn find_const_bytecode(
        this: *const Self,
        __k: *const Bytecode,
    ) -> __hash_const_iterator<*mut HashNodeBytecodeSequenceNode> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash = (*Self::hash_function_const(this)).call_x_bytecode(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrBytecodeHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut HashNodeBytecodeSequenceNode>::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeBytecodeSequenceNode>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeBytecodeSequenceNode>::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call_y_bytecode(
                            *HashNodeBytecodeSequenceNode::__get_value(__hash_node_base::<
                                *mut HashNodeBytecodeSequenceNode,
                            >::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_const(this)
    }
}

impl HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey {
    pub unsafe fn find_import_wrapper_cache_key(
        this: *mut Self,
        __k: *const ImportWrapperCacheKey,
    ) -> HashIteratorImportWrapperCacheKey {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_import_wrapper_cache_key(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrImportWrapperCacheKeyHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseImportWrapperCacheKey::__hash(nd) == hash
                        || __constrain_hash_2(HashNodeBaseImportWrapperCacheKey::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseImportWrapperCacheKey::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_pair_4(
                            __hash_node::<
                                HashValueTypeWasmWrapperHandleWeakPtrImportWrapperCacheKey,
                                PairImportWrapperCacheKey,
                            >::__get_value(HashNodeBaseImportWrapperCacheKey::__upcast(nd)),
                            __k,
                        )
                    {
                        return HashIteratorImportWrapperCacheKey::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey {
    pub unsafe fn find_stack_entry_wrapper_cache_key(
        this: *mut Self,
        __k: *const StackEntryWrapperCacheKey,
    ) -> HashIteratorStackEntryWrapperCacheKey {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_stack_entry_wrapper_cache_key(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrStackEntryWrapperCacheKeyHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseStackEntryWrapperCacheKey::__hash(nd) == hash
                        || __constrain_hash_2(HashNodeBaseStackEntryWrapperCacheKey::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseStackEntryWrapperCacheKey::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_stack_entry_wrapper_cache_key(
                            __hash_node::<
                                HashValueTypeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
                                PairStackEntryWrapperCacheKey,
                            >::__get_value(HashNodeBaseStackEntryWrapperCacheKey::__upcast(
                                nd,
                            )),
                            *__k,
                        )
                    {
                        return HashIteratorStackEntryWrapperCacheKey::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableStackFrame {
    pub unsafe fn find_cached_stack_frame_key(
        this: *mut Self,
        __k: *const CachedStackFrameKey,
    ) -> HashIteratorCachedStackFrameKey {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_x_cached_stack_frame_key(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrCachedStackFrameKeyHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseCachedStackFrameKey::__hash(nd) == hash
                        || __constrain_hash_2(HashNodeBaseCachedStackFrameKey::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseCachedStackFrameKey::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y_cached_stack_frame_key(
                            __hash_node::<HashValueTypeStackFrame, PairCachedStackFrameKeyConst>::__get_value(
                                HashNodeBaseCachedStackFrameKey::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return HashIteratorCachedStackFrameKey::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableUsizeUsize {
    pub unsafe fn find_usize_usize(this: *mut Self, __k: *const usize) -> HashIteratorUsizeHashNodePtr {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*(Self::hash_function(this) as *const __hash_impl<usize>)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrUsizeHashNodePtrHashNodeBasePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseUsizeHashNodePtr::__hash(nd) == hash
                        || __constrain_hash_2(HashNodeBaseUsizeHashNodePtr::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseUsizeHashNodePtr::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_usize(
                            *__hash_node::<usize, usize>::__get_value(HashNodeBaseUsizeHashNodePtr::__upcast(nd)),
                            *__k,
                        )
                    {
                        return HashIteratorUsizeHashNodePtr::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableStringHandleHash {
    pub unsafe fn find_string(this: *mut Self, __k: *const Handle<String>) -> __hash_iterator<*mut HashNodeString_2> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd =
                *UniquePtrStringHandleHashNodePtrHashNodeBasePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeString_2>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeString_2>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeString_2>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            *HashNodeString_2::__get_value(__hash_node_base::<*mut HashNodeString_2>::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableHeapObjectTaggedKeyEqualSafe {
    pub unsafe fn find_heap_object_tagged(
        this: *mut Self,
        __k: *const TaggedHeapObject,
    ) -> HashIteratorHeapObjectTaggedHashNodePtr {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call(TaggedObject::from_tagged_impl((*__k).base));
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrHeapObjectTaggedHashNodePtrHashNodeBasePtrArray::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseHeapObjectTaggedHashNodePtr::__hash(nd) == hash
                        || __constrain_hash_2(HashNodeBaseHeapObjectTaggedHashNodePtr::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseHeapObjectTaggedHashNodePtr::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            TaggedObject::from_tagged_impl(
                                (*__hash_node::<TaggedHeapObject, TaggedHeapObject>::__get_value(
                                    HashNodeBaseHeapObjectTaggedHashNodePtr::__upcast(nd),
                                ))
                                .base,
                            ),
                            TaggedObject::from_tagged_impl((*__k).base),
                        )
                    {
                        return HashIteratorHeapObjectTaggedHashNodePtr::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn find_const_heap_object_tagged(
        this: *const Self,
        __k: *const TaggedHeapObject,
    ) -> HashConstIteratorHeapObjectTaggedHashNodePtr {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash = (*Self::hash_function_const(this)).call(TaggedObject::from_tagged_impl((*__k).base));
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrHeapObjectTaggedHashNodePtrHashNodeBasePtrArray::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == HashNodeBaseHeapObjectTaggedHashNodePtr::__hash(nd)
                        || __constrain_hash_2(HashNodeBaseHeapObjectTaggedHashNodePtr::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseHeapObjectTaggedHashNodePtr::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call(
                            TaggedObject::from_tagged_impl(
                                (*__hash_node::<TaggedHeapObject, TaggedHeapObject>::__get_value(
                                    HashNodeBaseHeapObjectTaggedHashNodePtr::__upcast(nd),
                                ))
                                .base,
                            ),
                            TaggedObject::from_tagged_impl((*__k).base),
                        )
                    {
                        return HashConstIteratorHeapObjectTaggedHashNodePtr::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_const(this)
    }
}

impl HashTableObjectTagged {
    pub unsafe fn find_object(this: *mut Self, __k: *const TaggedObject) -> HashIteratorObject {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd =
                *UniquePtrObjectTaggedHashNodePtrHashNodeBasePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseObject::__hash(nd) == hash
                        || __constrain_hash_2(HashNodeBaseObject::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseObject::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_object(
                            *__hash_node::<TaggedObject, TaggedObject>::__get_value(HashNodeBaseObject::__upcast(nd)),
                            *__k,
                        )
                    {
                        return HashIteratorObject::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableNodePtrNodePtrZoneAllocator {
    pub unsafe fn find_node_ptr(this: *mut Self, __k: *const *mut Node) -> HashIteratorNodePtrHashNodePtr {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_2::<Node>(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrNodePtrHashNodePtrHashNodeBasePtrArrayHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseNodePtrHashNodePtr::__hash(nd) == hash
                        || __constrain_hash_2(HashNodeBaseNodePtrHashNodePtr::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseNodePtrHashNodePtr::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_ptr(
                            *__hash_node::<*mut Node, *mut Node>::__get_value(
                                HashNodeBaseNodePtrHashNodePtr::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return HashIteratorNodePtrHashNodePtr::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn find_const_node(this: *const Self, __k: *const *mut Node) -> HashConstIteratorNodePtrHashNodePtr {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash = (*Self::hash_function_const(this)).call_2::<Node>(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrNodePtrHashNodePtrHashNodeBasePtrArrayHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == HashNodeBaseNodePtrHashNodePtr::__hash(nd)
                        || __constrain_hash_2(HashNodeBaseNodePtrHashNodePtr::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseNodePtrHashNodePtr::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call_ptr(
                            *__hash_node::<*mut Node, *mut Node>::__get_value(
                                HashNodeBaseNodePtrHashNodePtr::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return HashConstIteratorNodePtrHashNodePtr::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_const(this)
    }

    pub unsafe fn erase(this: *mut Self, __p: HashConstIteratorNodePtrHashNodePtr) -> HashIteratorNodePtrHashNodePtr {
        let np = __p.__node;
        rt::check!(ne_hash_const_iterator::<*mut Node, *mut Node>(__p, HashConstIteratorNodePtrHashNodePtr::from___hash_node(Self::end(this))), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:1869: libc++ Hardening assertion __p != end() failed: unordered container::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let mut r = HashIteratorNodePtrHashNodePtr::with_node(np);
        HashIteratorNodePtrHashNodePtr::inc(&raw mut r);
        &mut rt::scoped(Self::remove(this, __p)).0
            as *mut UniquePtrNodePtrHashNodeNodePtrHashNodeZoneAllocatorHashNodeDestructor;
        r
    }

    pub unsafe fn __erase_unique(this: *mut Self, __k: *const *mut Node) -> usize {
        let i = Self::find_node_ptr(this, __k);
        if eq::<*mut Node, *mut Node>(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, HashConstIteratorNodePtrHashNodePtr::from___hash_node(i));
        1
    }
}

impl HashTableNode {
    pub unsafe fn find_node_ptr(this: *mut Self, __k: *const *mut Node) -> HashIteratorNodePtrHashNodePtr {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrNodePtrHashNodePtrHashNodeBasePtrArrayHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseNodePtrHashNodePtr::__hash(nd) == hash
                        || __constrain_hash_2(HashNodeBaseNodePtrHashNodePtr::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseNodePtrHashNodePtr::__hash(nd) == hash
                        && (*Self::key_eq(this)).call(
                            *__hash_node::<*mut Node, *mut Node>::__get_value(
                                HashNodeBaseNodePtrHashNodePtr::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return HashIteratorNodePtrHashNodePtr::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl HashTableString16String16 {
    pub unsafe fn find_string16_string16(this: *mut Self, __k: *const String16) -> HashIteratorString16HashNodePtr {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd =
                *UniquePtrString16HashNodePtrHashNodeBasePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (HashNodeBaseString16HashNodePtr::__hash(nd) == hash
                        || __constrain_hash_2(HashNodeBaseString16HashNodePtr::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseString16HashNodePtr::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_7(
                            __hash_node::<String16, String16>::__get_value(HashNodeBaseString16HashNodePtr::__upcast(
                                nd,
                            )),
                            __k,
                        )
                    {
                        return HashIteratorString16HashNodePtr::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn find_const_string16_string16(
        this: *const Self,
        __k: *const String16,
    ) -> HashConstIteratorString16HashNodePtr {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash = (*Self::hash_function_const(this)).call(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd =
                *UniquePtrString16HashNodePtrHashNodeBasePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == HashNodeBaseString16HashNodePtr::__hash(nd)
                        || __constrain_hash_2(HashNodeBaseString16HashNodePtr::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseString16HashNodePtr::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call_7(
                            __hash_node::<String16, String16>::__get_value(HashNodeBaseString16HashNodePtr::__upcast(
                                nd,
                            )),
                            __k,
                        )
                    {
                        return HashConstIteratorString16HashNodePtr::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_const(this)
    }
}

impl HashTableOperation {
    pub unsafe fn find_const_operation(this: *const Self, __k: *const *const Operation) -> HashConstIteratorOperation {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash = (*Self::hash_function_const(this)).call_2::<Operation>(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd =
                *UniquePtrOperationPtrHashNodePtrHashNodeBasePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == HashNodeBaseOperation::__hash(nd)
                        || __constrain_hash_2(HashNodeBaseOperation::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseOperation::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call_3(
                            *__hash_node::<*const Operation, *const Operation>::__get_value(
                                HashNodeBaseOperation::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return HashConstIteratorOperation::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_const(this)
    }
}

impl HashTableConstant {
    pub unsafe fn find_const_i32(this: *const Self, __k: *const i32) -> __hash_const_iterator<*mut HashNodeConstant> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash = (*Self::hash_function_const(this)).call_x_i32_2(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrI32HashValueTypeHashNodePtrHashNodeBasePtrArrayHashValueTypeHashNodePtrHashNodeBasePtrZoneAllocatorBucketListDeallocator_2::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut HashNodeConstant>::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeConstant>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeConstant>::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call_y_pair_2(
                            HashNodeConstant::__get_value(__hash_node_base::<*mut HashNodeConstant>::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_const(this)
    }

    pub unsafe fn __construct_node_hash_i32(
        this: *mut Self,
        __hash: usize,
        __args: *mut i32,
        __args_3: *mut Constant,
    ) -> UniquePtrI32HashValueTypeHashNodeConstant {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrI32HashValueTypeHashNodeConstant::with_p_move(
            allocator_traits::<ZoneAllocator<HashNodeConstant>>::allocate::<HashNodeConstant>(na, 1),
            __hash_node_destructor::<ZoneAllocator<HashNodeConstant>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_usize::<
            i32,
            Constant,
            *mut ZoneAllocator<HashNodeConstant>,
            i32,
            Constant,
            ZoneAllocator<HashNodeConstant>,
            *mut i32,
            *mut Constant,
        >(
            UniquePtrI32HashValueTypeHashNodeConstant::deref(&raw const h),
            /* hash = */ __hash,
            na,
            *__args,
            *__args_3,
        );
        (*UniquePtrI32HashValueTypeHashNodeConstant::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableU32ContextHash {
    pub unsafe fn find_const_usize___hash_value_type(
        this: *const Self,
        __k: *const usize,
    ) -> __hash_const_iterator<*mut HashNodeU32Usize> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash = (*Self::hash_function_const(this)).call_x_usize_usize(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_8::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut HashNodeU32Usize>::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeU32Usize>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeU32Usize>::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call_y_usize(
                            *HashNodeU32Usize::__get_value(__hash_node_base::<*mut HashNodeU32Usize>::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_const(this)
    }
}

impl HashTableHeapObjectTaggedHeapObjectTaggedUnorderedMapEqual {
    pub unsafe fn find_const_heap_object_tagged_hash_value_type(
        this: *const Self,
        __k: *const TaggedHeapObject,
    ) -> __hash_const_iterator<*mut HashNodeHeapObjectTagged> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash = (*Self::hash_function_const(this)).call_x_heap_object_tagged(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrTaggedHashValueTypeHashNodePtrHashNodeBasePtrArrayHeapObject_2::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut HashNodeHeapObjectTagged>::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeHeapObjectTagged>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeHeapObjectTagged>::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call_y_heap_object_tagged_pair(
                            *HashNodeHeapObjectTagged::__get_value(
                                __hash_node_base::<*mut HashNodeHeapObjectTagged>::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_const(this)
    }
}

impl HashTableProcessedFeedback {
    pub unsafe fn find_const_feedback_source(
        this: *const Self,
        __k: *const FeedbackSource,
    ) -> __hash_const_iterator<*mut HashNodeProcessedFeedback> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash = (*Self::hash_function_const(this)).call_x_feedback_source(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrFeedbackSourceHashValueTypeHashNodePtrHashNodeBasePtrArray::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut HashNodeProcessedFeedback>::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeProcessedFeedback>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeProcessedFeedback>::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call_y_feedback_source(
                            HashNodeProcessedFeedback::__get_value(
                                __hash_node_base::<*mut HashNodeProcessedFeedback>::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_const(this)
    }
}

impl HashTableValueType {
    pub unsafe fn find_const_op_index_hash_value_type(
        this: *const Self,
        __k: *const OpIndex,
    ) -> __hash_const_iterator<*mut HashNodeValueType> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash = (*Self::hash_function_const(this)).call_x_2(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrOpIndexHashValueTypeHashNodePtrHashNodeBasePtrArray_5::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut HashNodeValueType>::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeValueType>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeValueType>::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call_y_op_index_2(
                            *HashNodeValueType::__get_value(__hash_node_base::<*mut HashNodeValueType>::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_const(this)
    }
}

impl HashTableInlinedAllocationPtrZoneUnorderedSetPtr {
    pub unsafe fn find_const_inlined_allocation(
        this: *const Self,
        __k: *const *mut InlinedAllocation,
    ) -> __hash_const_iterator<*mut HashNodeInlinedAllocation> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash = (*Self::hash_function_const(this)).call_x_ptr::<InlinedAllocation>(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayInlinedAllocation::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut HashNodeInlinedAllocation>::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeInlinedAllocation>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeInlinedAllocation>::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call_y(
                            *HashNodeInlinedAllocation::__get_value(
                                __hash_node_base::<*mut HashNodeInlinedAllocation>::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_const(this)
    }
}

impl HashTableStringStringHandleHash {
    pub unsafe fn find_const_string(
        this: *const Self,
        __k: *const Handle<String>,
    ) -> __hash_const_iterator<*mut HashNodeString_2> {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash = (*Self::hash_function_const(this)).call(DirectHandle::<String>::from_handle(*__k));
            let chash = __constrain_hash_2(hash, bc);
            let mut nd =
                *UniquePtrStringHandleHashNodePtrHashNodeBasePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::<*mut HashNodeString_2>::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeString_2>::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::<*mut HashNodeString_2>::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call(
                            DirectHandle::<String>::from_handle(*HashNodeString_2::__get_value(__hash_node_base::<
                                *mut HashNodeString_2,
                            >::__upcast(
                                nd
                            ))),
                            DirectHandle::<String>::from_handle(*__k),
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_const(this)
    }
}

impl HashTableHeapObjectTaggedHeapObjectTaggedEqualTo {
    pub unsafe fn find_const_heap_object_tagged(
        this: *const Self,
        __k: *const TaggedHeapObject,
    ) -> HashConstIteratorHeapObjectTaggedHashNodePtr {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash = (*Self::hash_function_const(this)).call(TaggedObject::from_tagged_impl((*__k).base));
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrHeapObjectTaggedHashNodePtrHashNodeBasePtrArray::index(
                &raw const (*this).__bucket_list,
                chash,
            );
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == HashNodeBaseHeapObjectTaggedHashNodePtr::__hash(nd)
                        || __constrain_hash_2(HashNodeBaseHeapObjectTaggedHashNodePtr::__hash(nd), bc) == chash)
                {
                    if HashNodeBaseHeapObjectTaggedHashNodePtr::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call_heap_object(
                            *__hash_node::<TaggedHeapObject, TaggedHeapObject>::__get_value(
                                HashNodeBaseHeapObjectTaggedHashNodePtr::__upcast(nd),
                            ),
                            *__k,
                        )
                    {
                        return HashConstIteratorHeapObjectTaggedHashNodePtr::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_const(this)
    }
}

impl HashTableI32SmallVector {
    pub unsafe fn __construct_node_hash_i32_tuple(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut tuple<*const i32>,
        __args_4: *mut tuple_5,
    ) -> UniquePtrI32HashValueTypeHashNodeI32SmallVector {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrI32HashValueTypeHashNodeI32SmallVector::with_p_move(
            allocator_traits::<AllocatorI32HashValueTypeHashNodeI32>::allocate::<
                __hash_node<HashValueTypeI32SmallVector, PairI32ConstI32SmallVector>,
            >(na, 1),
            __hash_node_destructor::<AllocatorI32HashValueTypeHashNodeI32>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_i32___hash_value_type___hash_node_allocator_ref(
            UniquePtrI32HashValueTypeHashNodeI32SmallVector::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_3,
            *__args_4,
        );
        (*UniquePtrI32HashValueTypeHashNodeI32SmallVector::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableScriptData {
    pub unsafe fn __construct_node_hash_i32_move_tuple(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut tuple<*mut i32>,
        __args_4: *mut TupleIsolatePtrRef,
    ) -> UniquePtrI32HashValueTypeHashNodeScriptData {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrI32HashValueTypeHashNodeScriptData::with_p_move(
            allocator_traits::<allocator<HashNodeScriptData>>::allocate::<HashNodeScriptData>(na, 1),
            __hash_node_destructor::<allocator<HashNodeScriptData>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_4::<
            HashNodeScriptData,
            usize,
            allocator<HashNodeScriptData>,
            piecewise_construct_t,
            tuple<*mut i32>,
            *mut TupleIsolatePtrRef,
            allocator<HashNodeScriptData>,
            TupleIsolatePtrRef,
        >(
            UniquePtrI32HashValueTypeHashNodeScriptData::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_3,
            __args_4,
        );
        (*UniquePtrI32HashValueTypeHashNodeScriptData::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableInstanceType {
    pub unsafe fn __construct_node_hash_string_move_tuple(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut tuple<*mut basic_string<i8>>,
        __args_4: *mut tuple_5,
    ) -> UniquePtrStringHashValueTypeHashNodeInstanceType {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrStringHashValueTypeHashNodeInstanceType::with_p_move(
            allocator_traits::<AllocatorStringHashValueTypeHashNodeInstanceType>::allocate::<
                __hash_node<HashValueTypeInstanceType, PairStringBasicStringConstInstanceType>,
            >(na, 1),
            __hash_node_destructor::<AllocatorStringHashValueTypeHashNodeInstanceType>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_string___hash_value_type___hash_node_allocator_ref(
            UniquePtrStringHashValueTypeHashNodeInstanceType::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_3,
            *__args_4,
        );
        (*UniquePtrStringHashValueTypeHashNodeInstanceType::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableVirtualObjectU32 {
    pub unsafe fn __construct_node_hash_u32(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair<u32, *mut VirtualObject>,
    ) -> UniquePtrU32HashValueTypeHashNodeVirtualObject {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrU32HashValueTypeHashNodeVirtualObject::with_p_move(
            allocator_traits::<ZoneAllocator<HashNodeVirtualObjectU32>>::allocate::<HashNodeVirtualObjectU32>(na, 1),
            __hash_node_destructor::<ZoneAllocator<HashNodeVirtualObjectU32>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_ref_hash_value_type___hash_node::<
            u32,
            *mut VirtualObject,
            *mut ZoneAllocator<HashNodeVirtualObjectU32>,
            pair<u32, *mut VirtualObject>,
            ZoneAllocator<HashNodeVirtualObjectU32>,
        >(UniquePtrU32HashValueTypeHashNodeVirtualObject::deref(&raw const h), /* hash = */ __hash, na, *__args);
        (*UniquePtrU32HashValueTypeHashNodeVirtualObject::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableObjectHandleString {
    pub unsafe fn __construct_node_hash_string(
        this: *mut Self,
        __hash: usize,
        __args: *mut PairStringHandleCell,
    ) -> UniquePtrStringHandleHashValueTypeHashNode {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrStringHandleHashValueTypeHashNode::with_p_move(
            allocator_traits::<ZoneAllocatorString>::allocate::<
                __hash_node<HashValueTypeObjectString, PairStringHandleConst>,
            >(na, 1),
            __hash_node_destructor::<ZoneAllocatorString>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_string_handle_hash_value_type_hash_node_zone_allocator_ref(
            UniquePtrStringHandleHashValueTypeHashNode::deref(&raw const h),
            /* hash = */ __hash,
            na,
            *__args,
        );
        (*UniquePtrStringHandleHashValueTypeHashNode::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl HashTableCodeToLogPerModule {
    pub unsafe fn swap(this: *mut Self, __u: *mut Self) {
        rt::check!(memory::eq::<HashNodeCodeToLogPerModule>(*Self::__node_alloc(this), *Self::__node_alloc(__u)), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:2089: libc++ Hardening assertion __node_traits::propagate_on_container_swap::value || this->__node_alloc() == __u.__node_alloc() failed: unordered container::swap: Either propagate_on_container_swap must be true or the allocators must compare equal\n".as_ptr()));
        let npp = UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayNativeModule_4::release(
            &raw mut (*this).__bucket_list,
        );
        UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayNativeModule_4::reset_with_ptr(
            &raw mut (*this).__bucket_list,
            UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayNativeModule_4::release(&raw mut (*__u).__bucket_list),
        );
        UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayNativeModule_4::reset_with_ptr(
            &raw mut (*__u).__bucket_list,
            npp,
        );
        swap_ref::<usize>(
            BucketListDeallocatorNativeModule_4::size(
                UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayNativeModule_4::get_deleter(
                    &raw mut (*this).__bucket_list,
                ),
            ),
            BucketListDeallocatorNativeModule_4::size(
                UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayNativeModule_4::get_deleter(
                    &raw mut (*__u).__bucket_list,
                ),
            ),
        );
        swap_ref::<*mut __hash_node_base<*mut HashNodeCodeToLogPerModule>>(
            &raw mut (*this).__first_node.__next,
            &raw mut (*__u).__first_node.__next,
        );
        swap_ref::<usize>(&raw mut (*this).__size, &raw mut (*__u).__size);
        swap(
            &raw mut (*this).__bucket_list as *mut UnorderedMapHasherCodeToLogPerModule,
            &raw mut (*__u).__bucket_list as *mut UnorderedMapHasherCodeToLogPerModule,
        );
        swap_ref::<f32>(&raw mut (*this).__max_load_factor, &raw mut (*__u).__max_load_factor);
        swap_unordered_map_equal(
            &raw mut (*this).__bucket_list as *mut UnorderedMapEqualCodeToLogPerModule,
            &raw mut (*__u).__bucket_list as *mut UnorderedMapEqualCodeToLogPerModule,
        );
        if *Self::size(this) > 0 {
            *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayNativeModule_4::index(
                &raw const (*this).__bucket_list,
                __constrain_hash_2(
                    __hash_node_base::<*mut HashNodeCodeToLogPerModule>::__hash((*this).__first_node.__next),
                    Self::bucket_count(this),
                ),
            ) = __hash_node_base::<*mut HashNodeCodeToLogPerModule>::__ptr(&raw mut (*this).__first_node);
        }
        if *Self::size(__u) > 0 {
            *UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayNativeModule_4::index(
                &raw const (*__u).__bucket_list,
                __constrain_hash_2(
                    __hash_node_base::<*mut HashNodeCodeToLogPerModule>::__hash((*__u).__first_node.__next),
                    Self::bucket_count(__u),
                ),
            ) = __hash_node_base::<*mut HashNodeCodeToLogPerModule>::__ptr(&raw mut (*__u).__first_node);
        }
    }
}
