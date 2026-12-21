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

use crate::imports::{__libcpp_verbose_abort, __next_prime};
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_platform::TraceStateObserver;
use crate::lib::{functional, memory, unordered_map, unordered_set, utility};
use crate::lib::bit::__countl_zero;
use crate::lib::functional::{HashPtr, __hash_impl, __hash_impl_2, equal_to};
use crate::lib::math::{ceil, ceil_2};
use crate::lib::memory::{
    AllocatorI32I32SmallVector, AllocatorI32PairI32I32, ConstructAtChunkSourceChunk, ConstructAtJsonObject,
    ConstructWithU1, DefaultDeleteArray, Destroy, DestroyAt, HashSharedPtr, NewMoveWithValue, NewWith3Values,
    NewWithI32, New_2, UniquePtrArray, UniquePtrArrayArray, UniquePtrI32HashNode, UniquePtrStringHashNode,
    UniquePtrUsizeHashValueTypeI8, __construct_at_hash_node, __construct_at_hash_node_2,
    __construct_at_hash_value_type_i32, __construct_at_hash_value_type_i32_ref, __construct_at_hash_value_type_usize,
    __construct_at_hash_value_type_usize_hash_value_type, __construct_at_hash_value_type_usize_ref,
    __construct_at_string_tuple_i32, __construct_at_string_tuple_usize, __construct_at_tuple_3,
    __construct_at_tuple_move_tuple_i32, __construct_at_tuple_tuple_i32, __construct_at_with_3_args,
    __construct_at_with_4_args, __construct_at_with_5_args, __destroy_at_hash_node, allocator, allocator_traits,
    default_delete, pointer_traits, shared_ptr, unique_ptr, unique_ptr_2, weak_ptr,
};
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::string::{HashBasicString, string};
use crate::lib::tuple::{tuple_0, tuple_1, tuple_2, tuple_3};
use crate::lib::type_traits::false_type;
use crate::lib::unordered_map::{
    UnorderedMapBuiltin, UnorderedMapEqualBranchHint, UnorderedMapEqualBuiltin, UnorderedMapEqualI32I32,
    UnorderedMapEqualI32I32Pair, UnorderedMapEqualI32SmallVector, UnorderedMapEqualI32U32, UnorderedMapEqualI32U32_2,
    UnorderedMapEqualI32VectorI32, UnorderedMapEqualI8Array, UnorderedMapEqualI8CharTraitsBool,
    UnorderedMapEqualI8CharTraitsF64, UnorderedMapEqualI8CharTraitsI32, UnorderedMapEqualI8CharTraitsString,
    UnorderedMapEqualI8CharTraitsUsize, UnorderedMapEqualStringBasicString, UnorderedMapEqualU32U32,
    UnorderedMapEqualU32Usize, UnorderedMapEqualU32Vector, UnorderedMapEqualUsizeI32, UnorderedMapEqualUsizePtr,
    UnorderedMapEqualUsizeUsize, UnorderedMapEqualUsizeVectorU32, UnorderedMapEqualUsizeVectorUsize,
    UnorderedMapEqualUsizeVoid, UnorderedMapEqualVoidPtr, UnorderedMapEqualVoidUsize, UnorderedMapEqualVoidVoid,
    UnorderedMapHasherBranchHint, UnorderedMapHasherBuiltin, UnorderedMapHasherI32I32, UnorderedMapHasherI32I32Pair,
    UnorderedMapHasherI32SmallVector, UnorderedMapHasherI32U32, UnorderedMapHasherI32U32_2,
    UnorderedMapHasherI32VectorI32, UnorderedMapHasherI8Array, UnorderedMapHasherI8CharTraitsBool,
    UnorderedMapHasherI8CharTraitsF64, UnorderedMapHasherI8CharTraitsI32, UnorderedMapHasherI8CharTraitsString,
    UnorderedMapHasherI8CharTraitsUsize, UnorderedMapHasherStringBasicString, UnorderedMapHasherU32U32,
    UnorderedMapHasherU32Usize, UnorderedMapHasherU32Vector, UnorderedMapHasherUsizeI32, UnorderedMapHasherUsizePtr,
    UnorderedMapHasherUsizeUsize, UnorderedMapHasherUsizeVectorU32, UnorderedMapHasherUsizeVectorUsize,
    UnorderedMapHasherUsizeVoid, UnorderedMapHasherVoidPtr, UnorderedMapHasherVoidUsize, UnorderedMapHasherVoidVoid,
    UnorderedMapI32String, __unordered_map_equal, __unordered_map_hasher,
};
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::lib::utility::{
    CallWithKey, CallWithKeyBasicBlock, CallWithKeyBlock, CallWithKeyString, CallWithKeyVoid, NewWithWrapperTypeInfo,
    PairI32ConstI32Vector, PairStringHashNodeHashIterator, PairU32ConstU32, PairU32ConstUsize, PairUsizeConstI8,
    PairUsizeConstUsize, TryKeyExtractionImplEmplaceUniqueClosure, __exception_guard_noexceptions, __exchange_usize,
    __make_exception_guard, __priority_tag_1, __try_key_extraction_2, __try_key_extraction_3,
    __try_key_extraction_emplace_unique_closure, __try_key_extraction_emplace_unique_closure_2,
    __try_key_extraction_emplace_unique_closure_pair, __try_key_extraction_piecewise_construct_t,
    __try_key_extraction_tuple_2, pair, piecewise_construct_t,
};
use crate::lib::vector::{VectorI32PairI32, VectorUsizePairUsize, vector};
use crate::opaque::{
    HashValueTypeI32VectorI32, HashValueTypeI8, HashValueTypeU32, HashValueTypeUsizeU32, HashValueTypeUsizeUsize,
    __hash_value_type,
};
use crate::src::base::iterator;
use crate::src::base::hashing::{HashValue, HashValueNode, hash};
use crate::src::base::logging::Ne;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::thread_id::ThreadId;
use crate::src::common::globals::{BranchHint, InlineCacheState};
use crate::src::compiler::operator;
use crate::src::maglev::maglev_kna_map::New;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetI32Allocator;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "builtins")]
use crate::lib::unordered_map::{
    UnorderedMapEqualI8CharTraitsProfileDataFromFileInternal, UnorderedMapHasherI8CharTraitsProfileDataFromFileInternal,
};
#[cfg(feature = "cctest")]
use crate::lib::unordered_map::{UnorderedMapEqualI8CharTraitsCcTest, UnorderedMapHasherI8CharTraitsCcTest};
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::CcTest;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::BindingInfo;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Statement;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::explore::Action;
#[cfg(feature = "redline")]
use crate::lib::unordered_map::{
    UnorderedMapEqualI8CharTraitsAction, UnorderedMapEqualI8CharTraitsStringView, UnorderedMapHasherI8CharTraitsAction,
    UnorderedMapHasherI8CharTraitsStringView,
};
#[cfg(feature = "shell")]
use crate::lib::unordered_map::{
    UnorderedMapEqualDelayedTaskRunner, UnorderedMapEqualI8CharTraitsCounter, UnorderedMapEqualModuleGlobal,
    UnorderedMapHasherDelayedTaskRunner, UnorderedMapHasherI8CharTraitsCounter,
};
#[cfg(feature = "shell")]
use crate::src::d8::copies::lib::hash_table::HashTableStringBasicStringModule;
#[cfg(feature = "shell")]
use crate::src::d8::copies::lib::unordered_map::UnorderedMapHasherModuleGlobal;
#[cfg(feature = "shell")]
use crate::src::d8::d8::{Counter, DynamicImportData, Worker};
#[cfg(feature = "shell")]
use crate::src::d8::d8_platforms::DelayedTaskRunner;
#[cfg(feature = "testing")]
use crate::lib::unordered_map::{
    UnorderedMapEqualCallReaction, UnorderedMapEqualI8CharTraitsTestSuite, UnorderedMapEqualInstructionStatisticsEntry,
    UnorderedMapHasherCallReaction, UnorderedMapHasherI8CharTraitsTestSuite,
    UnorderedMapHasherInstructionStatisticsEntry,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::CallReaction;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSuite;
#[cfg(feature = "testing")]
use crate::tools::wasm::module_inspector::InstructionStatisticsEntry;
#[cfg(feature = "torque_base")]
use crate::lib::memory::{AllocatorStringPairLocalLabel, AllocatorStringPairLocalValue};
#[cfg(feature = "torque_base")]
use crate::lib::set::SetSourcePosition;
#[cfg(feature = "torque_base")]
use crate::lib::unordered_map::{
    UnorderedMapEqualI8CharTraitsDeclarable, UnorderedMapEqualI8CharTraitsLocalLabel,
    UnorderedMapEqualI8CharTraitsLocalValue, UnorderedMapEqualIdentifier, UnorderedMapEqualInstanceTypeTree,
    UnorderedMapEqualSourcePosition, UnorderedMapEqualTypeCallable, UnorderedMapEqualTypeType,
    UnorderedMapEqualUsizeCallable, UnorderedMapEqualUsizeDeclarable, UnorderedMapEqualUsizeField,
    UnorderedMapEqualUsizeValue, UnorderedMapHasherI8CharTraitsDeclarable, UnorderedMapHasherI8CharTraitsLocalLabel,
    UnorderedMapHasherI8CharTraitsLocalValue, UnorderedMapHasherIdentifier, UnorderedMapHasherInstanceTypeTree,
    UnorderedMapHasherSourcePosition, UnorderedMapHasherTypeCallable, UnorderedMapHasherTypeType,
    UnorderedMapHasherUsizeCallable, UnorderedMapHasherUsizeDeclarable, UnorderedMapHasherUsizeField,
    UnorderedMapHasherUsizeValue,
};
#[cfg(feature = "torque_base")]
use crate::lib::utility::PairStringBasicStringDeclarable;
#[cfg(feature = "torque_base")]
use crate::lib::vector::TypeVector;
#[cfg(feature = "torque_base")]
use crate::opaque::HashValueTypeDeclarable;
#[cfg(feature = "torque_base")]
use crate::src::torque::cfg;
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{Expression, Identifier};
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{Callable, Declarable, Macro, Value};
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::{Binding, LocalLabel, LocalValue};
#[cfg(feature = "torque_base")]
use crate::src::torque::instance_type_generator::InstanceTypeTree;
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{BuiltinPointerType, ClassType, Field, Type, UnionType};
#[cfg(feature = "unittests")]
use crate::lib::memory::{UniquePtrCanonicalTypeIndex, UniquePtrOpIndexHashNodeAllocator};
#[cfg(feature = "unittests")]
use crate::lib::unordered_map::{
    UnorderedMapEqualI32ScriptType, UnorderedMapEqualI8CharTraitsCachedKey,
    UnorderedMapEqualI8CharTraitsCrashKeyStoreEntry, UnorderedMapHasherI32ScriptType,
    UnorderedMapHasherI8CharTraitsCachedKey, UnorderedMapHasherI8CharTraitsCrashKeyStoreEntry,
};
#[cfg(feature = "unittests")]
use crate::lib::utility::{PairCanonicalTypeIndexHashIterator, PairStringBasicStringCrashKeyStoreEntry};
#[cfg(feature = "unittests")]
use crate::opaque::HashValueTypeCrashKeyStoreEntry;
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::swiss_name_dictionary_infra::CachedKey;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_metrics_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatformMockJobHandle;
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Runtime::PropertyPreview;
#[cfg(feature = "v8")]
use crate::include::{v8_isolate, v8_value};
#[cfg(feature = "v8")]
use crate::include::v8_context::Context;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::Local;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::lib::functional::EqualToSharedFunctionInfo;
#[cfg(feature = "v8")]
use crate::lib::map::MapV8InspectorSessionImpl;
#[cfg(feature = "v8")]
use crate::lib::memory::{
    AllocatorSharedFunctionInfoTagged, UniquePtrCodeEntry, UniquePtrCompilationDependency, UniquePtrHeapObjectHandle,
    UniquePtrHeapObjectTagged, UniquePtrMemoryChunkHashNode, UniquePtrModuleZoneAllocator,
    UniquePtrNodeHashNodeZoneAllocator, UniquePtrObjectTagged, UniquePtrOpIndexHashNodeZoneAllocator, UniquePtrScript,
    UniquePtrSourceTextModuleTagged, UniquePtrString16HashNode, UniquePtrStringHandle, UniquePtrWasmWrapperHandle,
};
#[cfg(feature = "v8")]
use crate::lib::tuple::TupleScript;
#[cfg(feature = "v8")]
use crate::lib::unordered_map::{
    CallProbabilities, UnorderedMapEqualAsyncCompileJob, UnorderedMapEqualAsyncStackTraceI32,
    UnorderedMapEqualAsyncStackTraceUsize, UnorderedMapEqualAsyncStackTraceVoid, UnorderedMapEqualBackingStore,
    UnorderedMapEqualBaseData, UnorderedMapEqualBasicBlockBasicBlock, UnorderedMapEqualBasicBlockNodeBase,
    UnorderedMapEqualBlock, UnorderedMapEqualBool, UnorderedMapEqualBranchHintMap,
    UnorderedMapEqualBytecodeSequenceNode, UnorderedMapEqualCachedStateValues, UnorderedMapEqualCallProbabilities,
    UnorderedMapEqualCallProbability, UnorderedMapEqualCancelable, UnorderedMapEqualCharacterRange,
    UnorderedMapEqualCluster, UnorderedMapEqualCodeToLogPerModule, UnorderedMapEqualConstant, UnorderedMapEqualContext,
    UnorderedMapEqualCpuProfiler, UnorderedMapEqualDebugSideTable, UnorderedMapEqualEphemeronHashTable,
    UnorderedMapEqualFixedUInt16Array, UnorderedMapEqualFunctionSig, UnorderedMapEqualFunctionTypeFeedback,
    UnorderedMapEqualGapJumpRecordRecord, UnorderedMapEqualGeneratorSplitEdge, UnorderedMapEqualHeapObjectHandle,
    UnorderedMapEqualHeapObjectTaggedHeapObject, UnorderedMapEqualHeapObjectTaggedMap,
    UnorderedMapEqualHeapObjectTaggedNativeContextTagInfo, UnorderedMapEqualHeapObjectTaggedStr,
    UnorderedMapEqualHeapObjectUnorderedSet, UnorderedMapEqualI32DeoptFrame, UnorderedMapEqualI32Map,
    UnorderedMapEqualI32Node, UnorderedMapEqualI32Pair, UnorderedMapEqualI32Scope, UnorderedMapEqualI32UnorderedMap,
    UnorderedMapEqualI32UnorderedMapUniquePtr, UnorderedMapEqualI32UnorderedSet,
    UnorderedMapEqualI32V8DebuggerAgentImpl, UnorderedMapEqualI32V8RuntimeAgentImpl, UnorderedMapEqualI32ValueNode,
    UnorderedMapEqualI32VectorString16, UnorderedMapEqualI32VirtualObject, UnorderedMapEqualI8CharTraitsFlag,
    UnorderedMapEqualI8CharTraitsInstanceType, UnorderedMapEqualI8I32, UnorderedMapEqualI8Isize,
    UnorderedMapEqualInjectedScript, UnorderedMapEqualInlinedAllocation, UnorderedMapEqualInspectedContext,
    UnorderedMapEqualIsize, UnorderedMapEqualIsolateInfo, UnorderedMapEqualIterationCount, UnorderedMapEqualLoopInfo,
    UnorderedMapEqualMap, UnorderedMapEqualModuleHandle, UnorderedMapEqualNativeModuleInfo, UnorderedMapEqualNodeBase,
    UnorderedMapEqualNodeI32, UnorderedMapEqualNodeIsize, UnorderedMapEqualNodeVector, UnorderedMapEqualObject,
    UnorderedMapEqualOpIndexDoublyThreadedList, UnorderedMapEqualOpIndexNodeBase,
    UnorderedMapEqualOpIndexSimd128ReplaceLaneOp, UnorderedMapEqualOpIndexSnapshotTableKey, UnorderedMapEqualPackNode,
    UnorderedMapEqualPackNodeZoneVector, UnorderedMapEqualPageMemoryRegion, UnorderedMapEqualPerIsolateDebugData,
    UnorderedMapEqualPerIsolateThreadData, UnorderedMapEqualProcessedFeedback, UnorderedMapEqualProfileNode,
    UnorderedMapEqualProfileStackTrace, UnorderedMapEqualPropertyAccessInfo, UnorderedMapEqualPropertyPreview,
    UnorderedMapEqualSampler, UnorderedMapEqualSamplingHeapProfilerSample, UnorderedMapEqualScheduleGraphNode,
    UnorderedMapEqualScopeInfoHandle, UnorderedMapEqualScopeInfoTagged, UnorderedMapEqualScript,
    UnorderedMapEqualScriptData, UnorderedMapEqualSerializerReference, UnorderedMapEqualShufflePackNode,
    UnorderedMapEqualSimd128ReplaceLaneOp, UnorderedMapEqualStackFrame, UnorderedMapEqualString,
    UnorderedMapEqualString16, UnorderedMapEqualStringUnorderedMap, UnorderedMapEqualTypedSlots,
    UnorderedMapEqualU32Builtin, UnorderedMapEqualU32ContextHash, UnorderedMapEqualU32JSDispatchHandle,
    UnorderedMapEqualU8, UnorderedMapEqualUsizePair, UnorderedMapEqualV8ConsoleMessageStorage,
    UnorderedMapEqualV8DebuggerBarrier, UnorderedMapEqualV8DebuggerId, UnorderedMapEqualV8DebuggerScript,
    UnorderedMapEqualValueGlobal, UnorderedMapEqualValueNode, UnorderedMapEqualValueType,
    UnorderedMapEqualValueUniquePtr, UnorderedMapEqualVariable, UnorderedMapEqualVariableTrackerState,
    UnorderedMapEqualVirtualObject, UnorderedMapEqualWasmCode, UnorderedMapEqualWasmGCForegroundTask,
    UnorderedMapEqualWasmWrapperHandleSharedPtr, UnorderedMapEqualWasmWrapperHandleWeakPtrImportWrapperCacheKey,
    UnorderedMapEqualWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, UnorderedMapEqualWeakScriptHandle,
    UnorderedMapHasherAsyncCompileJob, UnorderedMapHasherAsyncStackTraceI32, UnorderedMapHasherAsyncStackTraceUsize,
    UnorderedMapHasherAsyncStackTraceVoid, UnorderedMapHasherBackingStore, UnorderedMapHasherBaseData,
    UnorderedMapHasherBasicBlockBasicBlock, UnorderedMapHasherBasicBlockNodeBase, UnorderedMapHasherBlock,
    UnorderedMapHasherBool, UnorderedMapHasherBranchHintMap, UnorderedMapHasherBytecodeSequenceNode,
    UnorderedMapHasherCachedStateValues, UnorderedMapHasherCallProbabilities, UnorderedMapHasherCallProbability,
    UnorderedMapHasherCancelable, UnorderedMapHasherCharacterRange, UnorderedMapHasherCluster,
    UnorderedMapHasherCodeToLogPerModule, UnorderedMapHasherConstant, UnorderedMapHasherContext,
    UnorderedMapHasherCpuProfiler, UnorderedMapHasherDebugSideTable, UnorderedMapHasherEphemeronHashTable,
    UnorderedMapHasherFixedUInt16Array, UnorderedMapHasherFunctionSig, UnorderedMapHasherFunctionTypeFeedback,
    UnorderedMapHasherGapJumpRecordRecord, UnorderedMapHasherGeneratorSplitEdge, UnorderedMapHasherHeapObjectHandle,
    UnorderedMapHasherHeapObjectTaggedHeapObject, UnorderedMapHasherHeapObjectTaggedMap,
    UnorderedMapHasherHeapObjectTaggedNativeContextTagInfo, UnorderedMapHasherHeapObjectTaggedStr,
    UnorderedMapHasherHeapObjectUnorderedSet, UnorderedMapHasherI32DeoptFrame, UnorderedMapHasherI32Map,
    UnorderedMapHasherI32Node, UnorderedMapHasherI32Pair, UnorderedMapHasherI32Scope,
    UnorderedMapHasherI32UnorderedMap, UnorderedMapHasherI32UnorderedMapUniquePtr, UnorderedMapHasherI32UnorderedSet,
    UnorderedMapHasherI32V8DebuggerAgentImpl, UnorderedMapHasherI32V8RuntimeAgentImpl, UnorderedMapHasherI32ValueNode,
    UnorderedMapHasherI32VectorString16, UnorderedMapHasherI32VirtualObject, UnorderedMapHasherI8CharTraitsFlag,
    UnorderedMapHasherI8CharTraitsInstanceType, UnorderedMapHasherI8I32, UnorderedMapHasherI8Isize,
    UnorderedMapHasherInjectedScript, UnorderedMapHasherInlinedAllocation, UnorderedMapHasherInspectedContext,
    UnorderedMapHasherIsize, UnorderedMapHasherIsolateInfo, UnorderedMapHasherIterationCount,
    UnorderedMapHasherLoopInfo, UnorderedMapHasherMap, UnorderedMapHasherModuleHandle,
    UnorderedMapHasherNativeModuleInfo, UnorderedMapHasherNodeBase, UnorderedMapHasherNodeI32,
    UnorderedMapHasherNodeIsize, UnorderedMapHasherNodeVector, UnorderedMapHasherObject,
    UnorderedMapHasherOpIndexDoublyThreadedList, UnorderedMapHasherOpIndexNodeBase,
    UnorderedMapHasherOpIndexSimd128ReplaceLaneOp, UnorderedMapHasherOpIndexSnapshotTableKey,
    UnorderedMapHasherPackNode, UnorderedMapHasherPackNodeZoneVector, UnorderedMapHasherPageMemoryRegion,
    UnorderedMapHasherPerIsolateDebugData, UnorderedMapHasherPerIsolateThreadData, UnorderedMapHasherProcessedFeedback,
    UnorderedMapHasherProfileNode, UnorderedMapHasherProfileStackTrace, UnorderedMapHasherPropertyAccessInfo,
    UnorderedMapHasherPropertyPreview, UnorderedMapHasherSampler, UnorderedMapHasherSamplingHeapProfilerSample,
    UnorderedMapHasherScheduleGraphNode, UnorderedMapHasherScopeInfoHandle, UnorderedMapHasherScopeInfoTagged,
    UnorderedMapHasherScript, UnorderedMapHasherScriptData, UnorderedMapHasherSerializerReference,
    UnorderedMapHasherShufflePackNode, UnorderedMapHasherSimd128ReplaceLaneOp, UnorderedMapHasherStackFrame,
    UnorderedMapHasherString, UnorderedMapHasherString16, UnorderedMapHasherStringUnorderedMap,
    UnorderedMapHasherTypedSlots, UnorderedMapHasherU32Builtin, UnorderedMapHasherU32ContextHash,
    UnorderedMapHasherU32JSDispatchHandle, UnorderedMapHasherU8, UnorderedMapHasherUsizePair,
    UnorderedMapHasherV8ConsoleMessageStorage, UnorderedMapHasherV8DebuggerBarrier, UnorderedMapHasherV8DebuggerId,
    UnorderedMapHasherV8DebuggerScript, UnorderedMapHasherValueGlobal, UnorderedMapHasherValueNode,
    UnorderedMapHasherValueType, UnorderedMapHasherValueUniquePtr, UnorderedMapHasherVariable,
    UnorderedMapHasherVariableTrackerState, UnorderedMapHasherVirtualObject, UnorderedMapHasherWasmCode,
    UnorderedMapHasherWasmGCForegroundTask, UnorderedMapHasherWasmWrapperHandleSharedPtr,
    UnorderedMapHasherWasmWrapperHandleWeakPtrImportWrapperCacheKey,
    UnorderedMapHasherWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, UnorderedMapHasherWeakScriptHandle,
};
#[cfg(feature = "v8")]
use crate::lib::unordered_set::UnorderedSetHeapObject;
#[cfg(feature = "v8")]
use crate::lib::utility::{
    PairAsyncCompileJobConst, PairBasePageConst, PairBasicBlockConstGeneratorSplitEdge, PairBasicBlockConstNodeBase,
    PairBytecodeConst, PairCodeEntryHashIterator, PairCompilationDependencyHashIterator, PairHeapObjectHashIterator,
    PairI32ConstI32UnorderedMap, PairI32ConstSampler, PairI32ConstV8ConsoleMessageStorage, PairIsolateConstIsolateInfo,
    PairMemoryChunkHashIterator, PairMutablePage, PairNativeModuleConstWasmCode, PairNativeModuleConstWeakScriptHandle,
    PairNativeModulePtr, PairNodeHashNodeHashIterator, PairObjectHashIterator, PairOpIndexHashNodeHashIterator,
    PairPageMemoryRegionConst, PairSamplingHeapProfilerSampleConst, PairString16ConstI32, PairString16ConstValue,
    PairString16HashNodeHashIterator, PairStringBasicStringFlag, PairWasmCodeConst, __try_key_extraction_4,
    __try_key_extraction_emplace_unique_closure_4, __try_key_extraction_emplace_unique_closure_pair_pair,
    __try_key_extraction_emplace_unique_closure_pair_pair_2, __try_key_extraction_emplace_unique_closure_pair_pair_3,
    __try_key_extraction_emplace_unique_closure_pair_pair_4, __try_key_extraction_emplace_unique_closure_pair_pair_5,
    __try_key_extraction_emplace_unique_closure_ref, __try_key_extraction_ref, __try_key_extraction_string_tuple,
    __try_key_extraction_tuple_3, __try_key_extraction_tuple_tuple_2, __try_key_extraction_tuple_tuple_3,
    __try_key_extraction_unique_ptr,
};
#[cfg(feature = "v8")]
use crate::lib::vector::ProfileStackTrace;
#[cfg(feature = "v8")]
use crate::opaque::{
    HashValueTypeAsyncCompileJob, HashValueTypeBytecodeSequenceNode, HashValueTypeDebugSideTable, HashValueTypeFlag,
    HashValueTypeGeneratorSplitEdge, HashValueTypeHeapObject, HashValueTypeI32UnorderedMap,
    HashValueTypeI32VectorString16, HashValueTypeIsolateInfo, HashValueTypeNativeModuleInfo, HashValueTypeNodeBase,
    HashValueTypePageMemoryRegion, HashValueTypeSampler, HashValueTypeSamplingHeapProfilerSample,
    HashValueTypeTypedSlots, HashValueTypeV8ConsoleMessageStorage, HashValueTypeValue, HashValueTypeWasmCode,
    HashValueTypeWeakScriptHandle,
};
#[cfg(feature = "v8")]
use crate::src::ast::scopes::Scope;
#[cfg(feature = "v8")]
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::JSDispatchHandle;
#[cfg(feature = "v8")]
use crate::src::base::unique_array::UniqueArray;
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::codegen::signature::FunctionSig;
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis;
#[cfg(feature = "v8")]
use crate::src::compiler::access_info::PropertyAccessInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{Constant, RpoNumber};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_scheduler::ScheduleGraphNode;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_selector::{CachedStateValues, FrameStateInput};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::jump_threading::GapJumpRecordRecord;
#[cfg(feature = "v8")]
use crate::src::compiler::compilation_dependencies::{
    CompilationDependency, CompilationDependencyEqual, CompilationDependencyHash,
};
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis::VariableTrackerState;
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis_reducer::{NodeEquals, NodeHashCode};
#[cfg(feature = "v8")]
use crate::src::compiler::feedback_source::FeedbackSource;
#[cfg(feature = "v8")]
use crate::src::compiler::js_heap_broker::PropertyAccessTarget;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::processed_feedback::ProcessedFeedback;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{Any, OpIndex, V};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::loop_finder::LoopFinderLoopInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::loop_unrolling_reducer::IterationCount;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::{LoadOp, Operation, Simd128ReplaceLaneOp};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{NoKeyData, SnapshotTableKey, SnapshotTableKeyOpIndex_2, Variable};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::{BaseData, OffsetListTraits, WasmMemoryAddress};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::{PackNode, ShufflePackNode};
#[cfg(feature = "v8")]
use crate::src::copies::lib::functional::HashBuiltin;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::{Isolate, PerIsolateThreadData};
#[cfg(feature = "v8")]
use crate::src::handles::handles::{DirectHandle, Handle, HandleEqualTo, HandleHash, Handle_2};
#[cfg(feature = "v8")]
use crate::src::heap::allocation_observer::AllocationObserver;
#[cfg(feature = "v8")]
use crate::src::heap::base_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
#[cfg(feature = "v8")]
use crate::src::heap::memory_chunk::{HashMemoryChunk, MemoryChunk};
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
use crate::src::heap::object_stats::JSObjectFieldStats;
#[cfg(feature = "v8")]
use crate::src::inspector::injected_script::{EvaluateCallback, InjectedScript};
#[cfg(feature = "v8")]
use crate::src::inspector::inspected_context::InspectedContext;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::{HashString16, String16};
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger::CachedStackFrameKey;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame};
#[cfg(feature = "v8")]
use crate::src::libsampler::sampler::Sampler;
#[cfg(feature = "v8")]
use crate::src::logging::log::EnumerateCompiledFunctionsClosure;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{DeoptFrame, InlinedAllocation, NodeBase, ValueNode, VirtualObject};
#[cfg(feature = "v8")]
use crate::src::objects::abstract_code::AbstractCode;
#[cfg(feature = "v8")]
use crate::src::objects::backing_store::BackingStore;
#[cfg(feature = "v8")]
use crate::src::objects::cell::Cell;
#[cfg(feature = "v8")]
use crate::src::objects::contexts::NativeContext;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_primitive_array::FixedUInt16Array;
#[cfg(feature = "v8")]
use crate::src::objects::hash_table::EphemeronHashTable;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::instance_type::InstanceType;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::module::{Module, ModuleHandleEqual, ModuleHandleHash, ModuleHash};
#[cfg(feature = "v8")]
use crate::src::objects::objects::{KeyEqualSafe, Object, ObjectHasher};
#[cfg(feature = "v8")]
use crate::src::objects::scope_info::ScopeInfo;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::SharedFunctionInfo;
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::{SourceTextModule, StringHandleEqual, StringHandleHash, UnorderedStringSet};
#[cfg(feature = "v8")]
use crate::src::objects::string::String;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
#[cfg(feature = "v8")]
use crate::src::objects::union::JSPrototype;
#[cfg(feature = "v8")]
use crate::src::profiler::allocation_tracker::AllocationTrackerScriptData;
#[cfg(feature = "v8")]
use crate::src::profiler::cpu_profiler::CpuProfiler;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::NativeContextTagInfo;
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::{
    CodeEntry, CodeEntryAndPosition, CodeEntryEquals, CodeEntryHasher, ProfileNode,
};
#[cfg(feature = "v8")]
use crate::src::profiler::sampling_heap_profiler::SamplingHeapProfilerSample;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::CharacterRange;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_bytecodes::Bytecode;
#[cfg(feature = "v8")]
use crate::src::snapshot::references::SerializerReference;
#[cfg(feature = "v8")]
use crate::src::snapshot::sort_builtins::{CallProbability, Cluster};
#[cfg(feature = "v8")]
use crate::src::tasks::cancelable_task::Cancelable;
#[cfg(feature = "v8")]
use crate::src::wasm::branch_hint_map::BranchHintMap;
#[cfg(feature = "v8")]
use crate::src::wasm::canonical_types::{CanonicalGroup, CanonicalSingletonGroup};
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::AsyncCompileJob;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_debug::{DebugSideTable, PerIsolateDebugData};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_engine::{CodeToLogPerModule, IsolateInfo, WasmGCForegroundTask};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::FunctionTypeFeedback;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_stack_wrapper_cache::StackEntryWrapperCacheKey;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;
#[cfg(feature = "v8")]
use crate::src::zone::zone::Zone;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{
    ZoneAllocator, ZoneAllocatorI32OpIndex_2, ZoneAllocatorI32Pair, ZoneAllocatorI32ValueNode, ZoneAllocatorIsize,
    ZoneAllocatorModule, ZoneAllocatorStringPair,
};
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{NodeVector, ZoneUnorderedSetInlinedAllocation, ZoneVector};
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::ZoneList;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::dispatch::WeakPtr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::TaskRunner;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{
    ConstructAtFn, ConstructAtInstantiationInfo, UniquePtrU32HashNode, __construct_at_ref, __construct_at_with_3_args_2,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::optional_2;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::{CallWithKeyClassType, CallWithKeyDeclarable};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::hashing::HashValueWithValue;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_script;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::builtins::profile_data_reader::ProfileDataFromFileInternal;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::maglev::maglev_node_type::NodeType;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::script::ScriptType;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::CanonicalTypeIndex;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_opcodes::WasmOpcode;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base<_NodePtr> {
    pub __next: Ptr<__hash_node_base<_NodePtr>>,
    pub _of: PhantomData<_NodePtr>,
}

#[cfg(feature = "shell")]
pub type HashNodeBaseWorker = __hash_node_base<Ptr<__hash_node<shared_ptr<Worker>, shared_ptr<Worker>>>>;

#[cfg(feature = "v8")]
pub type HashNodeBaseWasmWrapperHandle =
    __hash_node_base<Ptr<__hash_node<shared_ptr<WasmWrapperHandle>, shared_ptr<WasmWrapperHandle>>>>;

#[cfg(feature = "v8")]
pub type HashNodeBaseEvaluateCallback =
    __hash_node_base<Ptr<__hash_node<shared_ptr<EvaluateCallback>, shared_ptr<EvaluateCallback>>>>;

#[cfg(feature = "v8")]
pub type HashNodeBaseHeapObject = __hash_node_base<Ptr<__hash_node<Handle_2<HeapObject>, Handle_2<HeapObject>>>>;

#[cfg(feature = "v8")]
pub type HashNodeBaseModule = __hash_node_base<Ptr<__hash_node<Handle_2<Module>, Handle_2<Module>>>>;

#[cfg(feature = "v8")]
pub type HashNodeBaseString = __hash_node_base<Ptr<__hash_node<Handle_2<String>, Handle_2<String>>>>;

#[cfg(feature = "v8")]
pub type HashNodeBaseNativeContext = __hash_node_base<Ptr<__hash_node<Tagged<NativeContext>, Tagged<NativeContext>>>>;

#[cfg(feature = "v8")]
pub type HashNodeBaseSourceTextModule =
    __hash_node_base<Ptr<__hash_node<Tagged<SourceTextModule>, Tagged<SourceTextModule>>>>;

impl<T: Copy, U: Copy> __hash_node_base<Ptr<__hash_node<T, U>>> {
    #[inline]
    pub unsafe fn __ptr(&self) -> Ptr<Self> { pointer_traits::pointer_to(self.p()) }

    #[inline]
    pub unsafe fn __upcast(&self) -> Ptr<__hash_node<T, U>> { pointer_traits::pointer_to(self.p()).cast() }

    #[inline]
    pub unsafe fn __hash(&self) -> usize { self.p().cast::<__hash_node<T, U>>().__hash }

    #[inline]
    pub unsafe fn new() -> Self { Self { __next: Ptr::null(), _of: PhantomData } }

    #[inline]
    pub unsafe fn with_next(__next: Ptr<Self>) -> Self { Self { __next, _of: PhantomData } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node<_Tp, T> {
    pub base: __hash_node_base<Ptr<__hash_node<_Tp, T>>>,
    pub __hash: usize,
    pub __value: T,
    pub _of: PhantomData<_Tp>,
}

rt::derives!([_Tp: Copy, T: Copy] __hash_node<_Tp, T>, base: __hash_node_base<Ptr<__hash_node<_Tp, T>>>);

#[cfg(feature = "v8")]
pub type HashNodeIterationCount =
    __hash_node<__hash_value_type<Ptr<Block>, IterationCount>, pair<Ptr<Block>, IterationCount>>;

#[cfg(feature = "v8")]
pub type HashNodeLoopInfo =
    __hash_node<__hash_value_type<Ptr<Block>, LoopFinderLoopInfo>, pair<Ptr<Block>, LoopFinderLoopInfo>>;

#[cfg(feature = "v8")]
pub type HashNodeSimd128ReplaceLaneOp = __hash_node<
    __hash_value_type<Ptr<LoadOp>, Ptr<Simd128ReplaceLaneOp>>,
    pair<Ptr<LoadOp>, Ptr<Simd128ReplaceLaneOp>>,
>;

#[cfg(feature = "v8")]
pub type HashNodeOpIndexSimd128ReplaceLaneOp =
    __hash_node<__hash_value_type<Ptr<Simd128ReplaceLaneOp>, OpIndex>, pair<Ptr<Simd128ReplaceLaneOp>, OpIndex>>;

#[cfg(feature = "v8")]
pub type HashNodeBasicBlockBasicBlock =
    __hash_node<__hash_value_type<Ptr<BasicBlock>, Ptr<BasicBlock>>, pair<Ptr<BasicBlock>, Ptr<BasicBlock>>>;

#[cfg(feature = "v8")]
pub type HashNodeBlock = __hash_node<__hash_value_type<Ptr<BasicBlock>, Ptr<Block>>, pair<Ptr<BasicBlock>, Ptr<Block>>>;

#[cfg(feature = "v8")]
pub type HashNodeI32DeoptFrame = __hash_node<__hash_value_type<Ptr<DeoptFrame>, i32>, pair<Ptr<DeoptFrame>, i32>>;

#[cfg(feature = "v8")]
pub type HashNodeBasicBlockNodeBase =
    __hash_node<__hash_value_type<Ptr<NodeBase>, Ptr<BasicBlock>>, pair<Ptr<NodeBase>, Ptr<BasicBlock>>>;

#[cfg(feature = "v8")]
pub type HashNodeOpIndexNodeBase = __hash_node<__hash_value_type<Ptr<NodeBase>, OpIndex>, pair<Ptr<NodeBase>, OpIndex>>;

#[cfg(feature = "v8")]
pub type HashNodeI32VirtualObject =
    __hash_node<__hash_value_type<Ptr<VirtualObject>, i32>, pair<Ptr<VirtualObject>, i32>>;

#[cfg(feature = "torque_base")]
pub type HashNodeInstanceTypeTree =
    __hash_node<__hash_value_type<Ptr<ClassType>, Ptr<InstanceTypeTree>>, pair<Ptr<ClassType>, Ptr<InstanceTypeTree>>>;

#[cfg(feature = "torque_base")]
pub type HashNodeUsizeDeclarable = __hash_node<__hash_value_type<Ptr<Declarable>, usize>, pair<Ptr<Declarable>, usize>>;

#[cfg(feature = "torque_base")]
pub type HashNodeIdentifier =
    __hash_node<__hash_value_type<Ptr<Expression>, Ptr<Identifier>>, pair<Ptr<Expression>, Ptr<Identifier>>>;

#[cfg(feature = "torque_base")]
pub type HashNodeSourcePosition =
    __hash_node<__hash_value_type<Ptr<Field>, SetSourcePosition>, pair<Ptr<Field>, SetSourcePosition>>;

#[cfg(feature = "torque_base")]
pub type HashNodeUsizeField = __hash_node<__hash_value_type<Ptr<Field>, usize>, pair<Ptr<Field>, usize>>;

#[cfg(feature = "torque_base")]
pub type HashNodeUsizeValue = __hash_node<__hash_value_type<Ptr<Value>, usize>, pair<Ptr<Value>, usize>>;

#[cfg(feature = "v8")]
pub type HashNodeU8 =
    __hash_node<__hash_value_type<Ptr<WasmCode>, UniqueArray<u8>>, pair<Ptr<WasmCode>, UniqueArray<u8>>>;

pub type HashNodeVoidPtr =
    __hash_node<__hash_value_type<Ptr<rt::c_void>, Ptr<Ptr<rt::c_void>>>, pair<Ptr<rt::c_void>, Ptr<Ptr<rt::c_void>>>>;

#[cfg(feature = "v8")]
pub type HashNodeBackingStore = __hash_node<
    __hash_value_type<Ptr<rt::c_void>, weak_ptr<BackingStore>>,
    pair<Ptr<rt::c_void>, weak_ptr<BackingStore>>,
>;

pub type HashNodeUsizeVoid = __hash_node<__hash_value_type<Ptr<rt::c_void>, usize>, pair<Ptr<rt::c_void>, usize>>;

pub type HashNodeI32I32HashValueType = __hash_node<__hash_value_type<i32, i32>, pair<i32, i32>>;

#[cfg(feature = "v8")]
pub type HashNodeI32Map =
    __hash_node<__hash_value_type<i32, MapV8InspectorSessionImpl>, pair<i32, MapV8InspectorSessionImpl>>;

pub type HashNodeBuiltin = __hash_node<__hash_value_type<i32, SetI32AllocatorI32>, pair<i32, SetI32AllocatorI32>>;

#[cfg(feature = "v8")]
pub type HashNodeWasmWrapperHandleSharedPtr =
    __hash_node<__hash_value_type<i32, shared_ptr<WasmWrapperHandle>>, pair<i32, shared_ptr<WasmWrapperHandle>>>;

#[cfg(feature = "v8")]
pub type HashNodeInjectedScript =
    __hash_node<__hash_value_type<i32, shared_ptr<InjectedScript>>, pair<i32, shared_ptr<InjectedScript>>>;

#[cfg(feature = "v8")]
pub type HashNodeInspectedContext =
    __hash_node<__hash_value_type<i32, shared_ptr<InspectedContext>>, pair<i32, shared_ptr<InspectedContext>>>;

#[cfg(feature = "v8")]
pub type HashNodeProfileStackTrace =
    __hash_node<__hash_value_type<i32, ProfileStackTrace>, pair<i32, ProfileStackTrace>>;

#[cfg(feature = "v8")]
pub type HashNodeAsyncStackTraceI32 =
    __hash_node<__hash_value_type<i32, weak_ptr<AsyncStackTrace>>, pair<i32, weak_ptr<AsyncStackTrace>>>;

#[cfg(feature = "v8")]
pub type HashNodeV8DebuggerBarrier =
    __hash_node<__hash_value_type<i32, weak_ptr<V8DebuggerBarrier>>, pair<i32, weak_ptr<V8DebuggerBarrier>>>;

pub type HashNodeUsizeI32 = __hash_node<__hash_value_type<i32, usize>, pair<i32, usize>>;

#[cfg(feature = "v8")]
pub type HashNodeValue =
    __hash_node<__hash_value_type<i32, Global<v8_value::Value>>, pair<i32, Global<v8_value::Value>>>;

#[cfg(feature = "v8")]
pub type HashNodeOpIndexDoublyThreadedList = __hash_node<
    __hash_value_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex_2, OffsetListTraits>>,
    pair<i32, DoublyThreadedList<SnapshotTableKeyOpIndex_2, OffsetListTraits>>,
>;

pub type HashNodeI32SmallVector =
    __hash_node<__hash_value_type<i32, SmallVector<i32, 32>>, pair<i32, SmallVector<i32, 32>>>;

#[cfg(feature = "v8")]
pub type HashNodeScriptData =
    __hash_node<__hash_value_type<i32, AllocationTrackerScriptData>, pair<i32, AllocationTrackerScriptData>>;

#[cfg(feature = "v8")]
pub type HashNodeObjectI32 = __hash_node<__hash_value_type<i32, Handle<Object>>, pair<i32, Handle<Object>>>;

#[cfg(feature = "v8")]
pub type HashNodeScopeInfoHandle =
    __hash_node<__hash_value_type<i32, Handle_2<ScopeInfo>>, pair<i32, Handle_2<ScopeInfo>>>;

#[cfg(feature = "v8")]
pub type HashNodeScopeInfoTagged = __hash_node<__hash_value_type<i32, Tagged<ScopeInfo>>, pair<i32, Tagged<ScopeInfo>>>;

#[cfg(feature = "v8")]
pub type HashNodeConstant = __hash_node<__hash_value_type<i32, Constant>, pair<i32, Constant>>;

#[cfg(feature = "v8")]
pub type HashNodeScheduleGraphNode =
    __hash_node<__hash_value_type<i32, Ptr<ScheduleGraphNode>>, pair<i32, Ptr<ScheduleGraphNode>>>;

#[cfg(feature = "v8")]
pub type HashNodeNodeI32HashValueType = __hash_node<__hash_value_type<i32, Ptr<Node>>, pair<i32, Ptr<Node>>>;

#[cfg(feature = "v8")]
pub type HashNodeValueNode = __hash_node<
    __hash_value_type<i32, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>,
    pair<i32, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>,
>;

#[cfg(feature = "v8")]
pub type HashNodeVariable = __hash_node<__hash_value_type<i32, Variable>, pair<i32, Variable>>;

#[cfg(feature = "v8")]
pub type HashNodeString16 = __hash_node<__hash_value_type<i32, String16>, pair<i32, String16>>;

#[cfg(feature = "v8")]
pub type HashNodeV8DebuggerId = __hash_node<__hash_value_type<i32, V8DebuggerId>, pair<i32, V8DebuggerId>>;

#[cfg(feature = "v8")]
pub type HashNodeNodeIsizeHashValueType = __hash_node<__hash_value_type<isize, Ptr<Node>>, pair<isize, Ptr<Node>>>;

#[cfg(feature = "v8")]
pub type HashNodeNodeI32Pair = __hash_node<__hash_value_type<pair<i32, i8>, Ptr<Node>>, pair<pair<i32, i8>, Ptr<Node>>>;

pub type HashNodeI32I32Pair = __hash_node<__hash_value_type<pair<i32, i32>, i32>, pair<pair<i32, i32>, i32>>;

#[cfg(feature = "v8")]
pub type HashNodeNodeIsizePair =
    __hash_node<__hash_value_type<pair<isize, i8>, Ptr<Node>>, pair<pair<isize, i8>, Ptr<Node>>>;

#[cfg(feature = "cctest")]
pub type HashNodeCcTest = __hash_node<__hash_value_type<string, Ptr<CcTest>>, pair<string, Ptr<CcTest>>>;

pub type HashNodeBoolString = __hash_node<__hash_value_type<string, bool>, pair<string, bool>>;

pub type HashNodeF64 = __hash_node<__hash_value_type<string, f64>, pair<string, f64>>;

pub type HashNodeI32String = __hash_node<__hash_value_type<string, i32>, pair<string, i32>>;

#[cfg(feature = "redline")]
pub type HashNodeAction = __hash_node<__hash_value_type<string, Action>, pair<string, Action>>;

#[cfg(feature = "torque_base")]
pub type HashNodeLocalLabel = __hash_node<
    __hash_value_type<string, optional_2<Ptr<Binding<LocalLabel>>>>,
    pair<string, optional_2<Ptr<Binding<LocalLabel>>>>,
>;

#[cfg(feature = "torque_base")]
pub type HashNodeLocalValue = __hash_node<
    __hash_value_type<string, optional_2<Ptr<Binding<LocalValue>>>>,
    pair<string, optional_2<Ptr<Binding<LocalValue>>>>,
>;

pub type HashNodeStringBasicStringString = __hash_node<__hash_value_type<string, string>, pair<string, string>>;

#[cfg(feature = "testing")]
pub type HashNodeTestSuite = __hash_node<__hash_value_type<string, Ptr<TestSuite>>, pair<string, Ptr<TestSuite>>>;

pub type HashNodeUsizeString = __hash_node<__hash_value_type<string, usize>, pair<string, usize>>;

#[cfg(feature = "shell")]
pub type HashNodeCounter = __hash_node<__hash_value_type<string, Ptr<Counter>>, pair<string, Ptr<Counter>>>;

#[cfg(feature = "builtins")]
pub type HashNodeProfileDataFromFileInternal =
    __hash_node<__hash_value_type<string, ProfileDataFromFileInternal>, pair<string, ProfileDataFromFileInternal>>;

#[cfg(feature = "v8")]
pub type HashNodeInstanceType = __hash_node<__hash_value_type<string, InstanceType>, pair<string, InstanceType>>;

#[cfg(feature = "unittests")]
pub type HashNodeCachedKey = __hash_node<__hash_value_type<string, CachedKey>, pair<string, CachedKey>>;

#[cfg(feature = "redline")]
pub type HashNodeBindingInfo = __hash_node<__hash_value_type<string_view, BindingInfo>, pair<string_view, BindingInfo>>;

#[cfg(feature = "v8")]
pub type HashNodeNodeValueNode = __hash_node<
    __hash_value_type<tuple_3<Ptr<ValueNode>>, Ptr<maglev_ir::Node>>,
    pair<tuple_3<Ptr<ValueNode>>, Ptr<maglev_ir::Node>>,
>;

#[cfg(feature = "torque_base")]
pub type HashNodeType = __hash_node<__hash_value_type<TypeVector, Ptr<Type>>, pair<TypeVector, Ptr<Type>>>;

#[cfg(feature = "torque_base")]
pub type HashNodeCallable = __hash_node<__hash_value_type<TypeVector, Ptr<Callable>>, pair<TypeVector, Ptr<Callable>>>;

pub type HashNodeI32U32 = __hash_node<__hash_value_type<u32, i32>, pair<u32, i32>>;

pub type HashNodeU32U32 = __hash_node<__hash_value_type<u32, u32>, pair<u32, u32>>;

pub type HashNodeUsizePtr = __hash_node<__hash_value_type<u32, Ptr<usize>>, pair<u32, Ptr<usize>>>;

pub type HashNodeBranchHint = __hash_node<__hash_value_type<u32, BranchHint>, pair<u32, BranchHint>>;

#[cfg(feature = "v8")]
pub type HashNodeFixedUInt16Array =
    __hash_node<__hash_value_type<u32, Handle_2<FixedUInt16Array>>, pair<u32, Handle_2<FixedUInt16Array>>>;

#[cfg(feature = "v8")]
pub type HashNodeCharacterRange =
    __hash_node<__hash_value_type<u32, Ptr<ZoneList<CharacterRange>>>, pair<u32, Ptr<ZoneList<CharacterRange>>>>;

#[cfg(feature = "v8")]
pub type HashNodeVariableTrackerState =
    __hash_node<__hash_value_type<u32, VariableTrackerState>, pair<u32, VariableTrackerState>>;

#[cfg(feature = "v8")]
pub type HashNodeVirtualObject = __hash_node<
    __hash_value_type<u32, Ptr<escape_analysis::VirtualObject>>,
    pair<u32, Ptr<escape_analysis::VirtualObject>>,
>;

#[cfg(feature = "v8")]
pub type HashNodeBranchHintMap = __hash_node<__hash_value_type<u32, BranchHintMap>, pair<u32, BranchHintMap>>;

#[cfg(feature = "v8")]
pub type HashNodeFunctionTypeFeedback =
    __hash_node<__hash_value_type<u32, FunctionTypeFeedback>, pair<u32, FunctionTypeFeedback>>;

pub type HashNodeStringBasicStringUsize = __hash_node<__hash_value_type<usize, string>, pair<usize, string>>;

#[cfg(feature = "v8")]
pub type HashNodeAsyncStackTraceUsize =
    __hash_node<__hash_value_type<usize, weak_ptr<AsyncStackTrace>>, pair<usize, weak_ptr<AsyncStackTrace>>>;

#[cfg(feature = "testing")]
pub type HashNodeCallReaction = __hash_node<__hash_value_type<usize, CallReaction>, pair<usize, CallReaction>>;

pub type HashNodeU32Usize = __hash_node<__hash_value_type<usize, u32>, pair<usize, u32>>;

pub type HashNodeUsizeUsize = __hash_node<__hash_value_type<usize, usize>, pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type HashNodeContext = __hash_node<__hash_value_type<usize, Global<Context>>, pair<usize, Global<Context>>>;

#[cfg(feature = "v8")]
pub type HashNodeCancelable = __hash_node<__hash_value_type<usize, Ptr<Cancelable>>, pair<usize, Ptr<Cancelable>>>;

pub type HashNodeVoidUsize = __hash_node<__hash_value_type<usize, Ptr<rt::c_void>>, pair<usize, Ptr<rt::c_void>>>;

#[cfg(feature = "shell")]
pub type HashNodeStringBasicStringModule =
    __hash_node<__hash_value_type<Global<v8_script::Module>, string>, pair<Global<v8_script::Module>, string>>;

#[cfg(feature = "shell")]
pub type HashNodeDelayedTaskRunner = __hash_node<
    __hash_value_type<Ptr<TaskRunner>, weak_ptr<DelayedTaskRunner>>,
    pair<Ptr<TaskRunner>, weak_ptr<DelayedTaskRunner>>,
>;

#[cfg(feature = "v8")]
pub type HashNodeU32JSDispatchHandle =
    __hash_node<__hash_value_type<JSDispatchHandle, u32>, pair<JSDispatchHandle, u32>>;

#[cfg(feature = "v8")]
pub type HashNodePerIsolateThreadData =
    __hash_node<__hash_value_type<ThreadId, Ptr<PerIsolateThreadData>>, pair<ThreadId, Ptr<PerIsolateThreadData>>>;

#[cfg(feature = "v8")]
pub type HashNodeI32UnorderedMap =
    __hash_node<__hash_value_type<Builtin, UnorderedMapBuiltin>, pair<Builtin, UnorderedMapBuiltin>>;

#[cfg(feature = "v8")]
pub type HashNodeCallProbabilities =
    __hash_node<__hash_value_type<Builtin, CallProbabilities>, pair<Builtin, CallProbabilities>>;

#[cfg(feature = "v8")]
pub type HashNodeU32Builtin = __hash_node<__hash_value_type<Builtin, u32>, pair<i32, u32>>;

#[cfg(feature = "v8")]
pub type HashNodeCallProbability =
    __hash_node<__hash_value_type<Builtin, CallProbability>, pair<Builtin, CallProbability>>;

#[cfg(feature = "v8")]
pub type HashNodeCluster = __hash_node<__hash_value_type<Builtin, Ptr<Cluster>>, pair<Builtin, Ptr<Cluster>>>;

#[cfg(feature = "v8")]
pub type HashNodeProfileNode = __hash_node<
    __hash_value_type<CodeEntryAndPosition, Ptr<ProfileNode>>,
    pair<CodeEntryAndPosition, Ptr<ProfileNode>>,
>;

#[cfg(feature = "v8")]
pub type HashNodeUsizeHeapObject =
    __hash_node<__hash_value_type<Handle_2<HeapObject>, usize>, pair<Handle_2<HeapObject>, usize>>;

#[cfg(feature = "v8")]
pub type HashNodeUnorderedStringSet = __hash_node<
    __hash_value_type<Handle_2<Module>, Ptr<UnorderedStringSet>>,
    pair<Handle_2<Module>, Ptr<UnorderedStringSet>>,
>;

#[cfg(feature = "v8")]
pub type HashNodeObjectString =
    __hash_node<__hash_value_type<Handle_2<String>, Handle<Object>>, pair<Handle_2<String>, Handle<Object>>>;

#[cfg(feature = "v8")]
pub type HashNodeStringUnorderedMap =
    __hash_node<__hash_value_type<InstanceType, UnorderedMapI32String>, pair<InstanceType, UnorderedMapI32String>>;

#[cfg(feature = "v8")]
pub type HashNodeCpuProfiler =
    __hash_node<__hash_value_type<Ptr<Isolate>, Ptr<CpuProfiler>>, pair<Ptr<Isolate>, Ptr<CpuProfiler>>>;

#[cfg(feature = "v8")]
pub type HashNodeWasmGCForegroundTask = __hash_node<
    __hash_value_type<Ptr<Isolate>, Ptr<WasmGCForegroundTask>>,
    pair<Ptr<Isolate>, Ptr<WasmGCForegroundTask>>,
>;

#[cfg(feature = "v8")]
pub type HashNodePerIsolateDebugData =
    __hash_node<__hash_value_type<Ptr<Isolate>, PerIsolateDebugData>, pair<Ptr<Isolate>, PerIsolateDebugData>>;

#[cfg(feature = "v8")]
pub type HashNodeUsizePair = __hash_node<
    __hash_value_type<Ptr<MemoryChunk>, VectorUsizePairUsize>,
    pair<Ptr<MemoryChunk>, VectorUsizePairUsize>,
>;

#[cfg(feature = "v8")]
pub type HashNodeIsize = __hash_node<__hash_value_type<Ptr<MutablePage>, isize>, pair<Ptr<MutablePage>, isize>>;

#[cfg(feature = "v8")]
pub type HashNodeI32Scope = __hash_node<__hash_value_type<Ptr<Scope>, i32>, pair<Ptr<Scope>, i32>>;

#[cfg(feature = "unittests")]
pub type HashNodeI32ScriptType = __hash_node<__hash_value_type<ScriptType, i32>, pair<ScriptType, i32>>;

#[cfg(feature = "v8")]
pub type HashNodeModuleTypeIndex =
    __hash_node<__hash_value_type<FunctionSig, ModuleTypeIndex>, pair<FunctionSig, ModuleTypeIndex>>;

#[cfg(feature = "v8")]
pub type HashNodeI32FlatHashSet = __hash_node<
    __hash_value_type<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>,
    pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>,
>;

#[cfg(feature = "v8")]
pub type HashNodeStr = __hash_node<__hash_value_type<TaggedHeapObject, Ptr<i8>>, pair<TaggedHeapObject, Ptr<i8>>>;

#[cfg(feature = "v8")]
pub type HashNodeHeapObject =
    __hash_node<__hash_value_type<TaggedHeapObject, TaggedHeapObject>, pair<TaggedHeapObject, TaggedHeapObject>>;

#[cfg(feature = "v8")]
pub type HashNodeMap =
    __hash_node<__hash_value_type<TaggedHeapObject, Tagged<Map>>, pair<TaggedHeapObject, Tagged<Map>>>;

#[cfg(feature = "v8")]
pub type HashNodeNativeContextTagInfo = __hash_node<
    __hash_value_type<TaggedHeapObject, NativeContextTagInfo>,
    pair<TaggedHeapObject, NativeContextTagInfo>,
>;

#[cfg(feature = "v8")]
pub type HashNodeJSObjectFieldStats =
    __hash_node<__hash_value_type<Tagged<Map>, JSObjectFieldStats>, pair<Tagged<Map>, JSObjectFieldStats>>;

#[cfg(feature = "v8")]
pub type HashNodeProcessedFeedback = __hash_node<
    __hash_value_type<FeedbackSource, Ptr<ProcessedFeedback>>,
    pair<FeedbackSource, Ptr<ProcessedFeedback>>,
>;

#[cfg(feature = "v8")]
pub type HashNodeCachedStateValues = __hash_node<
    __hash_value_type<FrameStateInput, Ptr<CachedStateValues>>,
    pair<FrameStateInput, Ptr<CachedStateValues>>,
>;

#[cfg(feature = "v8")]
pub type HashNodeBoolNode = __hash_node<__hash_value_type<Ptr<Node>, bool>, pair<Ptr<Node>, bool>>;

#[cfg(feature = "v8")]
pub type HashNodeI32Node = __hash_node<__hash_value_type<Ptr<Node>, i32>, pair<Ptr<Node>, i32>>;

#[cfg(feature = "v8")]
pub type HashNodeNodeVector = __hash_node<__hash_value_type<Ptr<Node>, NodeVector>, pair<Ptr<Node>, NodeVector>>;

#[cfg(feature = "v8")]
pub type HashNodePropertyAccessInfo = __hash_node<
    __hash_value_type<PropertyAccessTarget, PropertyAccessInfo>,
    pair<PropertyAccessTarget, PropertyAccessInfo>,
>;

#[cfg(feature = "v8")]
pub type HashNodeGapJumpRecordRecord = __hash_node<
    __hash_value_type<RpoNumber, ZoneVector<GapJumpRecordRecord>>,
    pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>,
>;

#[cfg(feature = "v8")]
pub type HashNodePackNodeZoneVector =
    __hash_node<__hash_value_type<OpIndex, ZoneVector<Ptr<PackNode>>>, pair<OpIndex, ZoneVector<Ptr<PackNode>>>>;

#[cfg(feature = "v8")]
pub type HashNodeShufflePackNode = __hash_node<
    __hash_value_type<OpIndex, ZoneVector<Ptr<ShufflePackNode>>>,
    pair<OpIndex, ZoneVector<Ptr<ShufflePackNode>>>,
>;

#[cfg(feature = "v8")]
pub type HashNodePackNode = __hash_node<__hash_value_type<OpIndex, Ptr<PackNode>>, pair<OpIndex, Ptr<PackNode>>>;

#[cfg(feature = "v8")]
pub type HashNodeBaseData = __hash_node<__hash_value_type<OpIndex, BaseData>, pair<OpIndex, BaseData>>;

#[cfg(feature = "v8")]
pub type HashNodeValueType = __hash_node<__hash_value_type<OpIndex, ValueType>, pair<OpIndex, ValueType>>;

#[cfg(feature = "v8")]
pub type HashNodeOpIndexSnapshotTableKey = __hash_node<
    __hash_value_type<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>,
    pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>,
>;

#[cfg(feature = "v8")]
pub type HashNodeInlinedAllocation = __hash_node<
    __hash_value_type<Ptr<InlinedAllocation>, Ptr<ZoneUnorderedSetInlinedAllocation>>,
    pair<Ptr<InlinedAllocation>, Ptr<ZoneUnorderedSetInlinedAllocation>>,
>;

#[cfg(feature = "torque_base")]
pub type HashNodeUsizeCallable = __hash_node<__hash_value_type<Ptr<Callable>, usize>, pair<Ptr<Callable>, usize>>;

#[cfg(feature = "v8")]
pub type HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey = __hash_node<
    __hash_value_type<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>,
    pair<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>,
>;

#[cfg(feature = "v8")]
pub type HashNodeCodeToLogPerModule =
    __hash_node<__hash_value_type<Ptr<NativeModule>, CodeToLogPerModule>, pair<Ptr<NativeModule>, CodeToLogPerModule>>;

#[cfg(feature = "v8")]
pub type HashNodeWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey = __hash_node<
    __hash_value_type<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>,
    pair<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>,
>;

#[cfg(feature = "testing")]
pub type HashNodeInstructionStatisticsEntry = __hash_node<
    __hash_value_type<WasmOpcode, InstructionStatisticsEntry>,
    pair<WasmOpcode, InstructionStatisticsEntry>,
>;

#[cfg(feature = "v8")]
pub type HashNodeV8DebuggerScript = __hash_node<
    __hash_value_type<String16, shared_ptr<V8DebuggerScript>>,
    pair<String16, shared_ptr<V8DebuggerScript>>,
>;

#[cfg(feature = "v8")]
pub type HashNodeScript = __hash_node<__hash_value_type<String16, UniquePtrScript>, pair<String16, UniquePtrScript>>;

#[cfg(feature = "v8")]
pub type HashNodeI32UnorderedSet =
    __hash_node<__hash_value_type<String16, UnorderedSetI32EqualTo>, pair<String16, UnorderedSetI32EqualTo>>;

#[cfg(feature = "v8")]
pub type HashNodeI32Pair = __hash_node<__hash_value_type<String16, VectorI32PairI32>, pair<String16, VectorI32PairI32>>;

#[cfg(feature = "v8")]
pub type HashNodePropertyPreview =
    __hash_node<__hash_value_type<String16, Ptr<PropertyPreview>>, pair<String16, Ptr<PropertyPreview>>>;

#[cfg(feature = "v8")]
pub type HashNodeStackFrame = __hash_node<
    __hash_value_type<CachedStackFrameKey, weak_ptr<StackFrame>>,
    pair<CachedStackFrameKey, weak_ptr<StackFrame>>,
>;

#[cfg(feature = "v8")]
pub type HashNodeI32V8DebuggerAgentImpl =
    __hash_node<__hash_value_type<Ptr<V8DebuggerAgentImpl>, i32>, pair<Ptr<V8DebuggerAgentImpl>, i32>>;

#[cfg(feature = "v8")]
pub type HashNodeI32V8RuntimeAgentImpl =
    __hash_node<__hash_value_type<Ptr<V8RuntimeAgentImpl>, i32>, pair<Ptr<V8RuntimeAgentImpl>, i32>>;

#[cfg(feature = "v8")]
pub type HashNodeAsyncStackTraceVoid = __hash_node<
    __hash_value_type<Ptr<rt::c_void>, weak_ptr<AsyncStackTrace>>,
    pair<Ptr<rt::c_void>, weak_ptr<AsyncStackTrace>>,
>;

#[cfg(feature = "v8")]
pub type HashNodeSerializerReference =
    __hash_node<__hash_value_type<Ptr<rt::c_void>, SerializerReference>, pair<Ptr<rt::c_void>, SerializerReference>>;

pub type HashNodeVoidVoid =
    __hash_node<__hash_value_type<Ptr<rt::c_void>, Ptr<rt::c_void>>, pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>;

#[cfg(feature = "v8")]
pub type HashNodeAbstractCode = __hash_node<
    pair<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>>,
    pair<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>>,
>;

#[cfg(feature = "redline")]
pub type HashNodeStatement = __hash_node<
    Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
>;

impl<_Tp: Copy, T: Copy> __hash_node<_Tp, T> {
    #[inline]
    pub unsafe fn __get_value(&self) -> Ptr<T> { self.__value.p() }

    #[inline]
    pub unsafe fn construct<_Alloc: Copy, _Args0: Copy, U: Copy, V: Copy, const N: bool>(
        &self,
        __hash: usize,
        __na: U,
        __args: V,
    ) where
        Ptr<T>: ConstructAtChunkSourceChunk<V, _Args0, 0, 0, N>,
    {
        *self.p().cast::<__hash_node_base<Ptr<Self>>>().m() = __hash_node_base::with_next(Ptr::null());
        self.m().__hash = __hash;
        allocator_traits::<_Alloc>::construct_with_arg::<_, _Args0, _, _, 0, 0, N>(__na, self.__get_value(), __args);
    }

    #[inline]
    pub unsafe fn construct_usize_hash_node<_Args0: Copy, U: Copy>(
        &self,
        __hash: usize,
        __na: allocator<Self>,
        __args: Ptr<U>,
    ) where
        Ptr<T>: ConstructAtJsonObject<Ptr<U>, _Args0>,
    {
        *self.p().cast::<__hash_node_base<Ptr<Self>>>().m() = __hash_node_base::with_next(Ptr::null());
        self.m().__hash = __hash;
        allocator_traits::<allocator<__hash_node<_Tp, T>>>::construct_with_arg_2::<T, _Args0, _, _>(
            __na,
            self.__get_value(),
            __args,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

impl<T: Copy, U: Copy> __hash_node<__hash_value_type<T, U>, pair<T, U>> {
    #[inline]
    pub unsafe fn construct_tuple<_Alloc: Copy, _Args2: Copy, V: Copy, W: Copy>(
        &self,
        __hash: usize,
        __na: V,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<T>>,
        __args_3: W,
    ) where
        allocator_traits<_Alloc>: Construct<V, T, U, T, W, pair<T, U>, tuple_1<Ptr<T>>, _Args2>,
    {
        *self.p().cast::<__hash_node_base<Ptr<Self>>>().m() = __hash_node_base::with_next(Ptr::null());
        self.m().__hash = __hash;
        <allocator_traits<_Alloc> as Construct<V, T, U, T, W, pair<T, U>, tuple_1<Ptr<T>>, _Args2>>::construct(
            __na,
            self.__get_value(),
            __args,
            __args_2,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn construct_tuple_tuple(
        &self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<T>>,
        __args_3: tuple_0,
    ) where
        pair<T, U>: New<T, Ptr<T>>,
    {
        *self.p().cast::<__hash_node_base<Ptr<Self>>>().m() = __hash_node_base::with_next(Ptr::null());
        self.m().__hash = __hash;
        allocator_traits::<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::construct_with_3_args_allocator_ref_2::<pair<T, U>, Ptr<piecewise_construct_t>, tuple_1<Ptr<T>>, tuple_0, piecewise_construct_t, tuple_1<Ptr<T>>, tuple_0>(__na, self.__get_value(), __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn construct_usize<_Alloc: Copy, V: Copy, W: Copy>(&self, __hash: usize, __na: V, __args: W)
    where
        pair<T, U>: NewWithI32<W>,
    {
        *self.p().cast::<__hash_node_base<Ptr<Self>>>().m() = __hash_node_base::with_next(Ptr::null());
        self.m().__hash = __hash;
        allocator_traits::<_Alloc>::construct_pair_ref(__na, self.__get_value(), __args);
    }

    #[inline]
    pub unsafe fn construct_tuple_tuple_2(
        &self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<T>>,
        __args_3: tuple_0,
    ) where
        pair<T, U>: utility::Construct<T, Ptr<T>>,
    {
        *self.p().cast::<__hash_node_base<Ptr<Self>>>().m() = __hash_node_base::with_next(Ptr::null());
        self.m().__hash = __hash;
        allocator_traits::construct_with_3_args_allocator_ref(__na, self.__get_value(), __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn construct_usize_hash_value_type_2(
        &self,
        __hash: usize,
        __na: allocator<Self>,
        __args: Ptr<pair<T, U>>,
    ) where
        U: NewWithZone<Ptr<U>, false, (), (), (), false>,
    {
        *self.p().cast::<__hash_node_base<Ptr<Self>>>().m() = __hash_node_base::with_next(Ptr::null());
        self.m().__hash = __hash;
        allocator_traits::construct_pair_allocator_pair(__na, self.__get_value(), __args);
    }

    #[inline]
    pub unsafe fn construct_tuple_move_tuple<_Args2: Copy>(
        &self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<T>>,
        __args_3: _Args2,
    ) where
        pair<T, U>: NewWith3Values<piecewise_construct_t, tuple_1<Ptr<T>>, _Args2>,
    {
        *self.p().cast::<__hash_node_base<Ptr<Self>>>().m() = __hash_node_base::with_next(Ptr::null());
        self.m().__hash = __hash;
        allocator_traits::<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::construct_with_3_args(
            __na,
            self.__get_value(),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl<_Tp: Copy, T: Copy, U: Copy> __hash_node<_Tp, pair<T, U>> {
    #[inline]
    pub unsafe fn construct_2<_Alloc: Copy, _Args0: Copy, _Args1: Copy, V: Copy, W: Copy, X: Copy>(
        &self,
        __hash: usize,
        __na: V,
        __args: W,
        __args_2: X,
    ) where
        pair<T, U>: iterator::New<W, X, _Args0, _Args1>,
    {
        *self.p().cast::<__hash_node_base<Ptr<Self>>>().m() = __hash_node_base::with_next(Ptr::null());
        self.m().__hash = __hash;
        allocator_traits::<_Alloc>::construct_with_2_args::<_, _Args0, _Args1, _, _, _>(
            __na,
            self.__get_value(),
            __args,
            __args_2,
        );
    }
}

impl<T: Copy> __hash_node<__hash_value_type<T, usize>, pair<T, usize>> {
    #[inline]
    pub unsafe fn construct_usize_hash_value_type(&self, __hash: usize, __na: allocator<Self>, __args: pair<T, usize>) {
        *self.p().cast::<__hash_node_base<Ptr<Self>>>().m() = __hash_node_base::with_next(Ptr::null());
        self.m().__hash = __hash;
        allocator_traits::construct_pair_hash_value_type(__na, self.__get_value(), __args);
    }
}

impl<T: Copy, _Args1: Copy> __hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>> {
    #[inline]
    pub unsafe fn construct_move<_Alloc: Copy, U: Copy>(&self, __hash: usize, __na: U, __args: T, __args_2: Ptr<_Args1>)
    where
        pair<T, _Args1>: ConstructWithU1<T, _Args1, Ptr<T>, _Args1>,
    {
        *self.p().cast::<__hash_node_base<Ptr<Self>>>().m() = __hash_node_base::with_next(Ptr::null());
        self.m().__hash = __hash;
        allocator_traits::<_Alloc>::construct_with_2_args_ref_2::<_, _, _, _, Ptr<T>, _Args1>(
            __na,
            self.__get_value(),
            __args,
            __args_2,
        );
    }
}

impl HashNodeI32String {
    #[inline]
    pub unsafe fn construct_string_tuple_usize_2(
        &self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<string>>,
        __args_3: tuple_0,
    ) {
        *self.p().cast::<__hash_node_base<Ptr<Self>>>().m() = __hash_node_base::with_next(Ptr::null());
        self.m().__hash = __hash;
        allocator_traits::construct_string_ref_hash_value_type(__na, self.__get_value(), __args, __args_2, __args_3);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> __hash_node<__hash_value_type<string, T>, pair<string, T>> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_string_tuple_usize(
        &self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<string>>,
        __args_3: tuple_0,
    ) where
        T: v8_maybe::New,
    {
        *self.p().cast::<__hash_node_base<Ptr<Self>>>().m() = __hash_node_base::with_next(Ptr::null());
        self.m().__hash = __hash;
        allocator_traits::construct_allocator_string::<T>(__na, self.__get_value(), __args, __args_2, __args_3);
    }
}

pub trait Construct<T, U, V, W, X, _Tp, _Args1, _Args2>: Sized {
    unsafe fn construct(p1: T, __p: Ptr<_Tp>, __args: piecewise_construct_t, __args_2: _Args1, __args_3: X);
}

#[inline]
pub unsafe fn __is_hash_power2(__bc: usize) -> bool { __bc > 2 && (__bc & (__bc - 1)) == 0 }

#[inline]
pub unsafe fn __is_hash_power2_2(__bc: usize) -> bool { __bc > 2 && (__bc & (__bc - 1)) == 0 }

#[inline]
pub unsafe fn __constrain_hash(__h: usize, __bc: usize) -> usize {
    if (__bc & __bc.wrapping_sub(1)) == 0 {
        __h & __bc.wrapping_sub(1)
    } else if __h < __bc {
        __h
    } else {
        rt::rem(__h, __bc)
    }
}

#[inline]
pub unsafe fn __constrain_hash_2(__h: usize, __bc: usize) -> usize {
    if (__bc & __bc.wrapping_sub(1)) == 0 {
        __h & __bc.wrapping_sub(1)
    } else if __h < __bc {
        __h
    } else {
        rt::rem(__h, __bc)
    }
}

#[inline]
pub unsafe fn __next_hash_pow2(__n: usize) -> usize {
    if __n < 2 { __n } else { 1usize.wrapping_shl(64i32.wrapping_sub(__countl_zero(__n - 1)) as u32) }
}

#[inline]
pub unsafe fn __next_hash_pow2_2(__n: usize) -> usize {
    if __n < 2 { __n } else { 1usize.wrapping_shl(64i32.wrapping_sub(__countl_zero(__n - 1)) as u32) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator<_NodePtr> {
    pub __node: Ptr<__hash_node_base<_NodePtr>>,
    pub _of: PhantomData<_NodePtr>,
}

#[cfg(feature = "shell")]
pub type HashIteratorWorker = __hash_iterator<Ptr<__hash_node<shared_ptr<Worker>, shared_ptr<Worker>>>>;

#[cfg(feature = "v8")]
pub type HashIteratorWasmWrapperHandle =
    __hash_iterator<Ptr<__hash_node<shared_ptr<WasmWrapperHandle>, shared_ptr<WasmWrapperHandle>>>>;

#[cfg(feature = "v8")]
pub type HashIteratorEvaluateCallback =
    __hash_iterator<Ptr<__hash_node<shared_ptr<EvaluateCallback>, shared_ptr<EvaluateCallback>>>>;

#[cfg(feature = "v8")]
pub type HashIteratorHeapObject = __hash_iterator<Ptr<__hash_node<Handle_2<HeapObject>, Handle_2<HeapObject>>>>;

#[cfg(feature = "v8")]
pub type HashIteratorModule = __hash_iterator<Ptr<__hash_node<Handle_2<Module>, Handle_2<Module>>>>;

#[cfg(feature = "v8")]
pub type HashIteratorString = __hash_iterator<Ptr<__hash_node<Handle_2<String>, Handle_2<String>>>>;

#[cfg(feature = "v8")]
pub type HashIteratorSourceTextModule =
    __hash_iterator<Ptr<__hash_node<Tagged<SourceTextModule>, Tagged<SourceTextModule>>>>;

impl<T: Copy, U: Copy> __hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __node: Ptr::null(), _of: PhantomData } }

    #[inline]
    pub unsafe fn deref(self) -> Ptr<pair<T, U>> {
        rt::check!(!self.__node.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:246: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr() as *mut i8));
        self.__node.__upcast().__get_value()
    }

    #[inline]
    pub unsafe fn arrow(self) -> Ptr<pair<T, U>> {
        rt::check!(!self.__node.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:252: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr() as *mut i8));
        pointer_traits::<Ptr<pair<T, U>>>::pointer_to(self.__node.__upcast().__get_value())
    }
}

impl<T: Copy, U: Copy> __hash_iterator<Ptr<__hash_node<T, U>>> {
    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        rt::check!(!self.__node.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:258: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container iterator\n".as_ptr() as *mut i8));
        self.m().__node = self.__node.__next;
        self.p()
    }

    #[inline]
    pub unsafe fn post_inc(&self, p1: i32) -> Self {
        let t = *self;
        self.inc();
        t
    }

    #[inline]
    pub unsafe fn with_node(__node: Ptr<__hash_node_base<Ptr<__hash_node<T, U>>>>) -> Self {
        Self { __node, _of: PhantomData }
    }
}

#[inline]
pub unsafe fn eq<T: Copy, U: Copy>(
    __x: __hash_iterator<Ptr<__hash_node<T, U>>>,
    __y: __hash_iterator<Ptr<__hash_node<T, U>>>,
) -> bool {
    __x.__node == __y.__node
}

#[inline]
pub unsafe fn ne<T: Copy, U: Copy>(
    __x: __hash_iterator<Ptr<__hash_node<T, U>>>,
    __y: __hash_iterator<Ptr<__hash_node<T, U>>>,
) -> bool {
    !eq(__x, __y)
}

rt::leads!([T: Copy, U: Copy] __hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>> => pair<T, U>, |this| this.arrow());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator<_NodePtr> {
    pub __node: Ptr<__hash_node_base<_NodePtr>>,
    pub _of: PhantomData<_NodePtr>,
}

#[cfg(feature = "shell")]
pub type HashConstIteratorWorker = __hash_const_iterator<Ptr<__hash_node<shared_ptr<Worker>, shared_ptr<Worker>>>>;

#[cfg(feature = "v8")]
pub type HashConstIteratorWasmWrapperHandle =
    __hash_const_iterator<Ptr<__hash_node<shared_ptr<WasmWrapperHandle>, shared_ptr<WasmWrapperHandle>>>>;

#[cfg(feature = "v8")]
pub type HashConstIteratorEvaluateCallback =
    __hash_const_iterator<Ptr<__hash_node<shared_ptr<EvaluateCallback>, shared_ptr<EvaluateCallback>>>>;

#[cfg(feature = "v8")]
pub type HashConstIteratorHeapObject =
    __hash_const_iterator<Ptr<__hash_node<Handle_2<HeapObject>, Handle_2<HeapObject>>>>;

#[cfg(feature = "v8")]
pub type HashConstIteratorModule = __hash_const_iterator<Ptr<__hash_node<Handle_2<Module>, Handle_2<Module>>>>;

#[cfg(feature = "v8")]
pub type HashConstIteratorString = __hash_const_iterator<Ptr<__hash_node<Handle_2<String>, Handle_2<String>>>>;

#[cfg(feature = "v8")]
pub type HashConstIteratorSourceTextModule =
    __hash_const_iterator<Ptr<__hash_node<Tagged<SourceTextModule>, Tagged<SourceTextModule>>>>;

impl<T: Copy, U: Copy> __hash_const_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __node: Ptr::null(), _of: PhantomData } }
}

impl<T: Copy, U: Copy> __hash_const_iterator<Ptr<__hash_node<T, U>>> {
    #[inline]
    pub unsafe fn from___hash_node(__x: __hash_iterator<Ptr<__hash_node<T, U>>>) -> Self {
        Self { __node: __x.__node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn deref(self) -> Ptr<U> {
        rt::check!(!self.__node.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:315: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container const_iterator\n".as_ptr() as *mut i8));
        self.__node.__upcast().__get_value()
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        rt::check!(!self.__node.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:326: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container const_iterator\n".as_ptr() as *mut i8));
        self.m().__node = self.__node.__next;
        self.p()
    }

    #[inline]
    pub unsafe fn with_node(__node: Ptr<__hash_node_base<Ptr<__hash_node<T, U>>>>) -> Self {
        Self { __node, _of: PhantomData }
    }
}

impl<T: Copy> __hash_const_iterator<Ptr<__hash_node<T, T>>> {
    #[inline]
    pub unsafe fn arrow(self) -> Ptr<T> {
        rt::check!(!self.__node.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:320: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container const_iterator\n".as_ptr() as *mut i8));
        pointer_traits::pointer_to(self.__node.__upcast().__get_value())
    }
}

#[inline]
pub unsafe fn eq_hash_const_iterator<T: Copy, U: Copy>(
    __x: __hash_const_iterator<Ptr<__hash_node<T, U>>>,
    __y: __hash_const_iterator<Ptr<__hash_node<T, U>>>,
) -> bool {
    __x.__node == __y.__node
}

#[inline]
pub unsafe fn ne_hash_const_iterator<T: Copy, U: Copy>(
    __x: __hash_const_iterator<Ptr<__hash_node<T, U>>>,
    __y: __hash_const_iterator<Ptr<__hash_node<T, U>>>,
) -> bool {
    !eq_hash_const_iterator(__x, __y)
}

rt::leads!([T: Copy] __hash_const_iterator<Ptr<__hash_node<T, T>>> => T, |this| this.arrow());

impl<T: Copy, U: Copy> NewWithWrapperTypeInfo<__hash_iterator<Ptr<__hash_node<T, U>>>>
    for __hash_const_iterator<Ptr<__hash_node<T, U>>>
{
    #[inline(always)]
    unsafe fn new(__x: __hash_iterator<Ptr<__hash_node<T, U>>>) -> Self {
        __hash_const_iterator::<Ptr<__hash_node<T, U>>>::from___hash_node(__x)
    }
}

impl<T: Copy, U: Copy> Ne<Ptr<__hash_node<T, U>>> for __hash_const_iterator<Ptr<__hash_node<T, U>>> {
    #[inline(always)]
    unsafe fn ne(__x: Self, __y: Self) -> bool { ne_hash_const_iterator::<T, U>(__x, __y) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator<_Alloc> {
    pub __size: usize,
    pub _of: PhantomData<_Alloc>,
}

pub type BucketListDeallocatorStr =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<i8>, Ptr<i8>>>>>>>;

#[cfg(feature = "redline")]
pub type BucketListDeallocatorIdentifier = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<ast::Identifier>, Ptr<ast::Identifier>>>>>>,
>;

#[cfg(feature = "unittests")]
pub type BucketListDeallocatorHeapEntry =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<HeapEntry>, Ptr<HeapEntry>>>>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorMemoryChunk =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<MemoryChunk>, Ptr<MemoryChunk>>>>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorZone =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<Zone>, Ptr<Zone>>>>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorBasicBlockHashNode =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<BasicBlock>, Ptr<BasicBlock>>>>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorDeoptFrame =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<DeoptFrame>, Ptr<DeoptFrame>>>>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorVirtualObject = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<VirtualObject>, Ptr<VirtualObject>>>>>>,
>;

#[cfg(feature = "torque_base")]
pub type BucketListDeallocatorClassType =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<ClassType>, Ptr<ClassType>>>>>>>;

#[cfg(feature = "torque_base")]
pub type BucketListDeallocatorMacro =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<Macro>, Ptr<Macro>>>>>>>;

pub type BucketListDeallocatorI32Ptr =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<i32>, Ptr<i32>>>>>>>;

pub type BucketListDeallocatorI32HashNode =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<i32, i32>>>>>>;

pub type BucketListDeallocatorIsize =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<isize, isize>>>>>>;

#[cfg(feature = "redline")]
pub type BucketListDeallocatorStatement =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<Statement>, Ptr<Statement>>>>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorBasicBlockHashValueType = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<HashValueTypeNodeBase, PairBasicBlockConstNodeBase>>>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorBasicBlockHashValueType_2 = __bucket_list_deallocator<
    allocator<
        Ptr<__hash_node_base<Ptr<__hash_node<HashValueTypeGeneratorSplitEdge, PairBasicBlockConstGeneratorSplitEdge>>>>,
    >,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorWasmCodeHashValueType = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorPageMemoryRegion = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<HashValueTypePageMemoryRegion, PairPageMemoryRegionConst>>>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorI32HashValueType = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>>>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorI32HashValueType_2 = __bucket_list_deallocator<
    allocator<
        Ptr<
            __hash_node_base<
                Ptr<__hash_node<HashValueTypeV8ConsoleMessageStorage, PairI32ConstV8ConsoleMessageStorage>>,
            >,
        >,
    >,
>;

pub type BucketListDeallocatorI32HashValueType_3 = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<HashValueTypeI32VectorI32, PairI32ConstI32Vector>>>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorI32HashValueType_4 = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<HashValueTypeSampler, PairI32ConstSampler>>>>>,
>;

#[cfg(feature = "unittests")]
pub type BucketListDeallocatorStringHashValueType = __bucket_list_deallocator<
    allocator<
        Ptr<
            __hash_node_base<
                Ptr<__hash_node<HashValueTypeCrashKeyStoreEntry, PairStringBasicStringCrashKeyStoreEntry>>,
            >,
        >,
    >,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorStringHashValueType_2 = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<HashValueTypeFlag, PairStringBasicStringFlag>>>>>,
>;

#[cfg(feature = "torque_base")]
pub type BucketListDeallocatorStringHashValueType_3 = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>>>>>,
>;

pub type BucketListDeallocatorU32HashValueType =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<HashValueTypeU32, PairU32ConstU32>>>>>>;

pub type BucketListDeallocatorU32HashValueType_2 = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<HashValueTypeUsizeU32, PairU32ConstUsize>>>>>,
>;

pub type BucketListDeallocatorUsizeHashValueType =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<HashValueTypeI8, PairUsizeConstI8>>>>>>;

pub type BucketListDeallocatorUsizeHashValueType_2 = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<HashValueTypeUsizeUsize, PairUsizeConstUsize>>>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorBasePage = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<HashValueTypeHeapObject, PairBasePageConst>>>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorIsolateHashValueType = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<HashValueTypeIsolateInfo, PairIsolateConstIsolateInfo>>>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorMutablePage = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<HashValueTypeTypedSlots, PairMutablePage>>>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorSamplingHeapProfilerSample = __bucket_list_deallocator<
    allocator<
        Ptr<
            __hash_node_base<
                Ptr<__hash_node<HashValueTypeSamplingHeapProfilerSample, PairSamplingHeapProfilerSampleConst>>,
            >,
        >,
    >,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorBytecode = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorAsyncCompileJob = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<HashValueTypeAsyncCompileJob, PairAsyncCompileJobConst>>>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorNativeModuleHashValueType = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorNativeModuleHashValueType_2 = __bucket_list_deallocator<
    allocator<
        Ptr<__hash_node_base<Ptr<__hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>>>>,
    >,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorNativeModuleHashValueType_3 = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<HashValueTypeWasmCode, PairNativeModuleConstWasmCode>>>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorString16HashValueType = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<HashValueTypeValue, PairString16ConstValue>>>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorString16HashValueType_2 = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<HashValueTypeI32VectorString16, PairString16ConstI32>>>>>,
>;

pub type BucketListDeallocatorStringHashNode =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<string, string>>>>>>;

pub type BucketListDeallocatorU32HashNode =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<u32, u32>>>>>>;

pub type BucketListDeallocatorUsizeHashNode =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<usize, usize>>>>>>;

#[cfg(feature = "shell")]
pub type BucketListDeallocatorDynamicImportData = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<DynamicImportData>, Ptr<DynamicImportData>>>>>>,
>;

pub type BucketListDeallocatorTraceStateObserver = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<TraceStateObserver>, Ptr<TraceStateObserver>>>>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorAllocationObserver = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<AllocationObserver>, Ptr<AllocationObserver>>>>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorCodeEntry =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<CodeEntry>, Ptr<CodeEntry>>>>>>>;

pub type BucketListDeallocatorInlineCacheState =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<InlineCacheState, InlineCacheState>>>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorIsolateHashNode =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<Isolate>, Ptr<Isolate>>>>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorHeapObject =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<TaggedHeapObject, TaggedHeapObject>>>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorObject =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<TaggedObject, TaggedObject>>>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorNodeAllocator =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<Node>, Ptr<Node>>>>>>>;

#[cfg(feature = "unittests")]
pub type BucketListDeallocatorOpIndexAllocator =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<OpIndex, OpIndex>>>>>>;

#[cfg(feature = "torque_base")]
pub type BucketListDeallocatorBlock =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<cfg::Block>, Ptr<cfg::Block>>>>>>>;

#[cfg(feature = "torque_base")]
pub type BucketListDeallocatorBuiltinPointerType = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<BuiltinPointerType, BuiltinPointerType>>>>>,
>;

#[cfg(feature = "torque_base")]
pub type BucketListDeallocatorUnionType =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<UnionType, UnionType>>>>>>;

#[cfg(feature = "unittests")]
pub type BucketListDeallocatorMockJobHandle = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<MockPlatformMockJobHandle>, Ptr<MockPlatformMockJobHandle>>>>>>,
>;

#[cfg(feature = "unittests")]
pub type BucketListDeallocatorMockJobHandle_2 = __bucket_list_deallocator<
    allocator<
        Ptr<
            __hash_node_base<
                Ptr<
                    __hash_node<
                        Ptr<wasm_metrics_unittest::MockPlatformMockJobHandle>,
                        Ptr<wasm_metrics_unittest::MockPlatformMockJobHandle>,
                    >,
                >,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type BucketListDeallocatorCanonicalTypeIndex = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorNativeModuleHashNode =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<NativeModule>, Ptr<NativeModule>>>>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorCanonicalGroup =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<CanonicalGroup, CanonicalGroup>>>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorCanonicalSingletonGroup = __bucket_list_deallocator<
    allocator<Ptr<__hash_node_base<Ptr<__hash_node<CanonicalSingletonGroup, CanonicalSingletonGroup>>>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorWasmCodeHashNode =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<WasmCode>, Ptr<WasmCode>>>>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorWeakPtr =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<WeakPtr>, Ptr<WeakPtr>>>>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorString16HashNode =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<String16, String16>>>>>>;

pub type BucketListDeallocatorVoid =
    __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<rt::c_void>, Ptr<rt::c_void>>>>>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BucketListDeallocatorHashNodePtrHashNodeBasePtr<_Alloc> {
    pub __size: usize,
    pub __alloc: _Alloc,
}

#[cfg(feature = "v8")]
pub type BucketListDeallocatorCompilationDependency = BucketListDeallocatorHashNodePtrHashNodeBasePtr<
    ZoneAllocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<CompilationDependency>, Ptr<CompilationDependency>>>>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorOperation = BucketListDeallocatorHashNodePtrHashNodeBasePtr<
    ZoneAllocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<Operation>, Ptr<Operation>>>>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorNodeZoneAllocator = BucketListDeallocatorHashNodePtrHashNodeBasePtr<
    ZoneAllocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<Node>, Ptr<Node>>>>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorOpIndexZoneAllocator = BucketListDeallocatorHashNodePtrHashNodeBasePtr<
    ZoneAllocator<Ptr<__hash_node_base<Ptr<__hash_node<OpIndex, OpIndex>>>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorInlinedAllocation = BucketListDeallocatorHashNodePtrHashNodeBasePtr<
    ZoneAllocator<Ptr<__hash_node_base<Ptr<__hash_node<Ptr<InlinedAllocation>, Ptr<InlinedAllocation>>>>>>,
>;

impl<T: Copy, U: Copy> __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<T, U>>>>>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size: 0, _of: PhantomData } }

    #[inline]
    pub unsafe fn new_move(__x: Ptr<Self>) -> Self {
        Self { __size: __exchange_usize(__x.__size.p(), 0), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn size_mut(&self) -> Ptr<usize> { self.__size.p() }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.__size }

    #[inline]
    pub unsafe fn __alloc_mut(&self) -> Ptr<allocator<Ptr<__hash_node_base<Ptr<__hash_node<T, U>>>>>> {
        self.__size.p().cast()
    }

    #[inline]
    pub unsafe fn call(&self, __p: Ptr<Ptr<__hash_node_base<Ptr<__hash_node<T, U>>>>>) {
        allocator_traits::<allocator<Ptr<__hash_node_base<Ptr<__hash_node<T, U>>>>>>::deallocate(
            self.__alloc_mut(),
            __p,
            *self.size_mut(),
        );
    }

    #[inline]
    pub unsafe fn call_2(&self, __p: Ptr<Ptr<__hash_node_base<Ptr<__hash_node<T, U>>>>>) {
        allocator_traits::deallocate_2(self.__alloc_mut(), __p, *self.size_mut());
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<Ptr<__hash_node_base<Ptr<__hash_node<T, U>>>>>>
{
    #[inline]
    pub unsafe fn new(__a: ZoneAllocator<Ptr<__hash_node_base<Ptr<__hash_node<T, U>>>>>, __size: usize) -> Self {
        Self { __size, __alloc: __a }
    }

    #[inline]
    pub unsafe fn new_move(__x: Ptr<Self>) -> Self {
        Self { __size: __exchange_usize(__x.__size.p(), 0), __alloc: __x.__alloc }
    }

    #[inline]
    pub unsafe fn size_mut(&self) -> Ptr<usize> { self.__size.p() }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.__size }

    #[inline]
    pub unsafe fn __alloc_mut(&self) -> Ptr<ZoneAllocator<Ptr<__hash_node_base<Ptr<__hash_node<T, U>>>>>> {
        self.__alloc.p()
    }
}

impl<T: Copy, U: Copy> New_2 for __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<T, U>>>>>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        __bucket_list_deallocator::<allocator<Ptr<__hash_node_base<Ptr<__hash_node<T, U>>>>>>::new()
    }
}

impl<T: Copy, U: Copy> NewMoveWithValue
    for __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<T, U>>>>>>
{
    #[inline(always)]
    unsafe fn new_move(
        __x: Ptr<__bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<T, U>>>>>>>,
    ) -> Self {
        __bucket_list_deallocator::<allocator<Ptr<__hash_node_base<Ptr<__hash_node<T, U>>>>>>::new_move(__x)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> NewMoveWithValue
    for BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<Ptr<__hash_node_base<Ptr<__hash_node<T, U>>>>>>
{
    #[inline(always)]
    unsafe fn new_move(
        __x: Ptr<
            BucketListDeallocatorHashNodePtrHashNodeBasePtr<
                ZoneAllocator<Ptr<__hash_node_base<Ptr<__hash_node<T, U>>>>>,
            >,
        >,
    ) -> Self {
        BucketListDeallocatorHashNodePtrHashNodeBasePtr::<ZoneAllocator<Ptr<__hash_node_base<Ptr<__hash_node<T, U>>>>>>::new_move(__x)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor<_Alloc> {
    pub __na: Ptr<_Alloc>,
    pub __value_constructed: bool,
}

impl<_Alloc: Copy> __hash_node_destructor<_Alloc> {
    #[inline]
    pub unsafe fn new(__na: Ptr<_Alloc>, __constructed: bool) -> Self {
        Self { __na, __value_constructed: __constructed }
    }
}

impl<T: Copy, U: Copy> __hash_node_destructor<allocator<__hash_node<T, U>>> {
    #[inline]
    pub unsafe fn call(&self, __p: Ptr<__hash_node<T, U>>) {
        if !__p.is_null() {
            allocator_traits::<allocator<__hash_node<T, U>>>::deallocate(self.__na, __p, 1);
        }
    }

    #[inline]
    pub unsafe fn call_4(&self, __p: Ptr<__hash_node<T, U>>) {
        if !__p.is_null() {
            allocator_traits::deallocate_2(self.__na, __p, 1);
        }
    }

    #[inline]
    pub unsafe fn call_2(&self, __p: Ptr<__hash_node<T, U>>)
    where
        Ptr<U>: DestroyAt<()>,
    {
        if self.__value_constructed {
            allocator_traits::<allocator<__hash_node<T, U>>>::destroy::<U, allocator<__hash_node<T, U>>, ()>(
                *self.__na,
                __p.__get_value(),
            );
            __destroy_at_hash_node(__p);
        }
        if !__p.is_null() {
            allocator_traits::<allocator<__hash_node<T, U>>>::deallocate(self.__na, __p, 1);
        }
    }

    #[inline]
    pub unsafe fn call_3(&self, __p: Ptr<__hash_node<T, U>>)
    where
        Ptr<U>: DestroyAt<()>,
    {
        if self.__value_constructed {
            allocator_traits::<allocator<__hash_node<T, U>>>::destroy::<U, allocator<__hash_node<T, U>>, ()>(
                *self.__na,
                __p.__get_value(),
            );
            __destroy_at_hash_node(__p);
        }
        if !__p.is_null() {
            allocator_traits::deallocate_2(self.__na, __p, 1);
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>> {
    #[inline]
    pub unsafe fn call(&self, __p: Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>) {
        if self.__value_constructed {
            __destroy_at_hash_node(__p);
        }
        if !__p.is_null() {}
    }
}

impl<T: Copy, U: Copy> memory::CallWithValue<T, U> for __hash_node_destructor<allocator<__hash_node<T, U>>> {
    #[inline(always)]
    unsafe fn call(&self, __p: Ptr<__hash_node<T, U>>) {
        __hash_node_destructor::<allocator<__hash_node<T, U>>>::call(self, __p)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> memory::CallWithValue<__hash_value_type<T, U>, pair<T, U>>
    for __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>
{
    #[inline(always)]
    unsafe fn call(&self, __p: Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>) {
        __hash_node_destructor::<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::call(self, __p)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table<_Tp, _Hash, _Equal, T = _Tp> {
    /// --- Member data begin ---
    pub __bucket_list: UniquePtrArrayArray<
        __bucket_list_deallocator<allocator<Ptr<__hash_node_base<Ptr<__hash_node<_Tp, T>>>>>>,
        Ptr<__hash_node_base<Ptr<__hash_node<_Tp, T>>>>,
    >,
    pub __first_node: __hash_node_base<Ptr<__hash_node<_Tp, T>>>,
    pub __size: usize,
    pub __max_load_factor: f32,
    pub _of: PhantomData<(_Tp, _Hash, _Equal, T)>,
}

pub type HashTableStrStr = __hash_table<Ptr<i8>, HashPtr<Ptr<i8>>, equal_to<Ptr<i8>>>;

#[cfg(feature = "redline")]
pub type HashTableIdentifierIdentifier =
    __hash_table<Ptr<ast::Identifier>, HashPtr<Ptr<ast::Identifier>>, equal_to<Ptr<ast::Identifier>>>;

#[cfg(feature = "unittests")]
pub type HashTableHeapEntry = __hash_table<Ptr<HeapEntry>, HashPtr<Ptr<HeapEntry>>, equal_to<Ptr<HeapEntry>>>;

#[cfg(feature = "v8")]
pub type HashTableZone = __hash_table<Ptr<Zone>, HashPtr<Ptr<Zone>>, equal_to<Ptr<Zone>>>;

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTableZoneAllocator<_Tp, _Hash, _Equal, T> {
    /// --- Member data begin ---
    pub __bucket_list: UniquePtrArrayArray<
        BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<Ptr<__hash_node_base<Ptr<__hash_node<_Tp, T>>>>>>,
        Ptr<__hash_node_base<Ptr<__hash_node<_Tp, T>>>>,
    >,
    pub __first_node: __hash_node_base<Ptr<__hash_node<_Tp, T>>>,
    pub __node_alloc: ZoneAllocator<__hash_node<_Tp, T>>,
    pub __size: usize,
    pub __max_load_factor: f32,
    pub _of: PhantomData<(_Tp, _Hash, _Equal, T)>,
}

#[cfg(feature = "v8")]
pub type HashTableOperation =
    HashTableZoneAllocator<Ptr<Operation>, hash<Ptr<Operation>>, equal_to<Ptr<Operation>>, Ptr<Operation>>;

#[cfg(feature = "v8")]
pub type HashTableBasicBlockBasicBlock =
    __hash_table<Ptr<BasicBlock>, HashPtr<Ptr<BasicBlock>>, equal_to<Ptr<BasicBlock>>>;

#[cfg(feature = "v8")]
pub type HashTableDeoptFrame = __hash_table<Ptr<DeoptFrame>, HashPtr<Ptr<DeoptFrame>>, equal_to<Ptr<DeoptFrame>>>;

#[cfg(feature = "v8")]
pub type HashTableVirtualObjectVirtualObject =
    __hash_table<Ptr<VirtualObject>, HashPtr<Ptr<VirtualObject>>, equal_to<Ptr<VirtualObject>>>;

#[cfg(feature = "torque_base")]
pub type HashTableClassType = __hash_table<Ptr<ClassType>, HashPtr<Ptr<ClassType>>, equal_to<Ptr<ClassType>>>;

#[cfg(feature = "torque_base")]
pub type HashTableMacro = __hash_table<Ptr<Macro>, HashPtr<Ptr<Macro>>, equal_to<Ptr<Macro>>>;

pub type HashTableI32Ptr = __hash_table<Ptr<i32>, HashPtr<Ptr<i32>>, equal_to<Ptr<i32>>>;

pub type HashTableI32I32 = __hash_table<i32, functional::hash<i32>, equal_to<i32>>;

pub type HashTableIsizeIsize = __hash_table<isize, functional::hash<isize>, equal_to<isize>>;

#[cfg(feature = "redline")]
pub type HashTableStatement = __hash_table<Ptr<Statement>, HashPtr<Ptr<Statement>>, equal_to<Ptr<Statement>>>;

#[cfg(feature = "v8")]
pub type HashTableIterationCount = HashTableZoneAllocator<
    __hash_value_type<Ptr<Block>, IterationCount>,
    UnorderedMapHasherIterationCount,
    UnorderedMapEqualIterationCount,
    pair<Ptr<Block>, IterationCount>,
>;

#[cfg(feature = "v8")]
pub type HashTableLoopInfo = HashTableZoneAllocator<
    __hash_value_type<Ptr<Block>, LoopFinderLoopInfo>,
    UnorderedMapHasherLoopInfo,
    UnorderedMapEqualLoopInfo,
    pair<Ptr<Block>, LoopFinderLoopInfo>,
>;

#[cfg(feature = "v8")]
pub type HashTableSimd128ReplaceLaneOp = HashTableZoneAllocator<
    __hash_value_type<Ptr<LoadOp>, Ptr<Simd128ReplaceLaneOp>>,
    UnorderedMapHasherSimd128ReplaceLaneOp,
    UnorderedMapEqualSimd128ReplaceLaneOp,
    pair<Ptr<LoadOp>, Ptr<Simd128ReplaceLaneOp>>,
>;

#[cfg(feature = "v8")]
pub type HashTableOpIndexSimd128ReplaceLaneOp = HashTableZoneAllocator<
    __hash_value_type<Ptr<Simd128ReplaceLaneOp>, OpIndex>,
    UnorderedMapHasherOpIndexSimd128ReplaceLaneOp,
    UnorderedMapEqualOpIndexSimd128ReplaceLaneOp,
    pair<Ptr<Simd128ReplaceLaneOp>, OpIndex>,
>;

#[cfg(feature = "v8")]
pub type HashTableBasicBlockBasicBlockHashValueType = __hash_table<
    __hash_value_type<Ptr<BasicBlock>, Ptr<BasicBlock>>,
    UnorderedMapHasherBasicBlockBasicBlock,
    UnorderedMapEqualBasicBlockBasicBlock,
    pair<Ptr<BasicBlock>, Ptr<BasicBlock>>,
>;

#[cfg(feature = "v8")]
pub type HashTableBlockBasicBlock = HashTableZoneAllocator<
    __hash_value_type<Ptr<BasicBlock>, Ptr<Block>>,
    UnorderedMapHasherBlock,
    UnorderedMapEqualBlock,
    pair<Ptr<BasicBlock>, Ptr<Block>>,
>;

#[cfg(feature = "v8")]
pub type HashTableI32DeoptFrame = __hash_table<
    __hash_value_type<Ptr<DeoptFrame>, i32>,
    UnorderedMapHasherI32DeoptFrame,
    UnorderedMapEqualI32DeoptFrame,
    pair<Ptr<DeoptFrame>, i32>,
>;

#[cfg(feature = "v8")]
pub type HashTableBasicBlockNodeBase = __hash_table<
    __hash_value_type<Ptr<NodeBase>, Ptr<BasicBlock>>,
    UnorderedMapHasherBasicBlockNodeBase,
    UnorderedMapEqualBasicBlockNodeBase,
    pair<Ptr<NodeBase>, Ptr<BasicBlock>>,
>;

#[cfg(feature = "v8")]
pub type HashTableOpIndexNodeBase = HashTableZoneAllocator<
    __hash_value_type<Ptr<NodeBase>, OpIndex>,
    UnorderedMapHasherOpIndexNodeBase,
    UnorderedMapEqualOpIndexNodeBase,
    pair<Ptr<NodeBase>, OpIndex>,
>;

#[cfg(feature = "v8")]
pub type HashTableI32VirtualObject = __hash_table<
    __hash_value_type<Ptr<VirtualObject>, i32>,
    UnorderedMapHasherI32VirtualObject,
    UnorderedMapEqualI32VirtualObject,
    pair<Ptr<VirtualObject>, i32>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableInstanceTypeTree = __hash_table<
    __hash_value_type<Ptr<ClassType>, Ptr<InstanceTypeTree>>,
    UnorderedMapHasherInstanceTypeTree,
    UnorderedMapEqualInstanceTypeTree,
    pair<Ptr<ClassType>, Ptr<InstanceTypeTree>>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableUsizeDeclarable = __hash_table<
    __hash_value_type<Ptr<Declarable>, usize>,
    UnorderedMapHasherUsizeDeclarable,
    UnorderedMapEqualUsizeDeclarable,
    pair<Ptr<Declarable>, usize>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableIdentifierExpression = __hash_table<
    __hash_value_type<Ptr<Expression>, Ptr<Identifier>>,
    UnorderedMapHasherIdentifier,
    UnorderedMapEqualIdentifier,
    pair<Ptr<Expression>, Ptr<Identifier>>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableSourcePosition = __hash_table<
    __hash_value_type<Ptr<Field>, SetSourcePosition>,
    UnorderedMapHasherSourcePosition,
    UnorderedMapEqualSourcePosition,
    pair<Ptr<Field>, SetSourcePosition>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableUsizeField = __hash_table<
    __hash_value_type<Ptr<Field>, usize>,
    UnorderedMapHasherUsizeField,
    UnorderedMapEqualUsizeField,
    pair<Ptr<Field>, usize>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableUsizeValue = __hash_table<
    __hash_value_type<Ptr<Value>, usize>,
    UnorderedMapHasherUsizeValue,
    UnorderedMapEqualUsizeValue,
    pair<Ptr<Value>, usize>,
>;

#[cfg(feature = "v8")]
pub type HashTableU8 = __hash_table<
    __hash_value_type<Ptr<WasmCode>, UniqueArray<u8>>,
    UnorderedMapHasherU8,
    UnorderedMapEqualU8,
    pair<Ptr<WasmCode>, UniqueArray<u8>>,
>;

pub type HashTableVoidPtr = __hash_table<
    __hash_value_type<Ptr<rt::c_void>, Ptr<Ptr<rt::c_void>>>,
    UnorderedMapHasherVoidPtr,
    UnorderedMapEqualVoidPtr,
    pair<Ptr<rt::c_void>, Ptr<Ptr<rt::c_void>>>,
>;

#[cfg(feature = "v8")]
pub type HashTableBackingStore = __hash_table<
    __hash_value_type<Ptr<rt::c_void>, weak_ptr<BackingStore>>,
    UnorderedMapHasherBackingStore,
    UnorderedMapEqualBackingStore,
    pair<Ptr<rt::c_void>, weak_ptr<BackingStore>>,
>;

pub type HashTableUsizeVoid = __hash_table<
    __hash_value_type<Ptr<rt::c_void>, usize>,
    UnorderedMapHasherUsizeVoid,
    UnorderedMapEqualUsizeVoid,
    pair<Ptr<rt::c_void>, usize>,
>;

pub type HashTableI32I32Allocator =
    __hash_table<__hash_value_type<i32, i32>, UnorderedMapHasherI32I32, UnorderedMapEqualI32I32, pair<i32, i32>>;

#[cfg(feature = "v8")]
pub type HashTableI32Map = __hash_table<
    __hash_value_type<i32, MapV8InspectorSessionImpl>,
    UnorderedMapHasherI32Map,
    UnorderedMapEqualI32Map,
    pair<i32, MapV8InspectorSessionImpl>,
>;

pub type HashTableBuiltin = __hash_table<
    __hash_value_type<i32, SetI32AllocatorI32>,
    UnorderedMapHasherBuiltin,
    UnorderedMapEqualBuiltin,
    pair<i32, SetI32AllocatorI32>,
>;

#[cfg(feature = "v8")]
pub type HashTableWasmWrapperHandleSharedPtrI32 = __hash_table<
    __hash_value_type<i32, shared_ptr<WasmWrapperHandle>>,
    UnorderedMapHasherWasmWrapperHandleSharedPtr,
    UnorderedMapEqualWasmWrapperHandleSharedPtr,
    pair<i32, shared_ptr<WasmWrapperHandle>>,
>;

#[cfg(feature = "v8")]
pub type HashTableInjectedScript = __hash_table<
    __hash_value_type<i32, shared_ptr<InjectedScript>>,
    UnorderedMapHasherInjectedScript,
    UnorderedMapEqualInjectedScript,
    pair<i32, shared_ptr<InjectedScript>>,
>;

#[cfg(feature = "v8")]
pub type HashTableInspectedContext = __hash_table<
    __hash_value_type<i32, shared_ptr<InspectedContext>>,
    UnorderedMapHasherInspectedContext,
    UnorderedMapEqualInspectedContext,
    pair<i32, shared_ptr<InspectedContext>>,
>;

#[cfg(feature = "v8")]
pub type HashTableProfileStackTrace = __hash_table<
    __hash_value_type<i32, ProfileStackTrace>,
    UnorderedMapHasherProfileStackTrace,
    UnorderedMapEqualProfileStackTrace,
    pair<i32, ProfileStackTrace>,
>;

#[cfg(feature = "v8")]
pub type HashTableAsyncStackTraceI32 = __hash_table<
    __hash_value_type<i32, weak_ptr<AsyncStackTrace>>,
    UnorderedMapHasherAsyncStackTraceI32,
    UnorderedMapEqualAsyncStackTraceI32,
    pair<i32, weak_ptr<AsyncStackTrace>>,
>;

#[cfg(feature = "v8")]
pub type HashTableV8DebuggerBarrier = __hash_table<
    __hash_value_type<i32, weak_ptr<V8DebuggerBarrier>>,
    UnorderedMapHasherV8DebuggerBarrier,
    UnorderedMapEqualV8DebuggerBarrier,
    pair<i32, weak_ptr<V8DebuggerBarrier>>,
>;

pub type HashTableUsizeI32 = __hash_table<
    __hash_value_type<i32, usize>,
    UnorderedMapHasherUsizeI32,
    UnorderedMapEqualUsizeI32,
    pair<i32, usize>,
>;

#[cfg(feature = "v8")]
pub type HashTableValue = __hash_table<
    __hash_value_type<i32, Global<v8_value::Value>>,
    UnorderedMapHasherValueGlobal,
    UnorderedMapEqualValueGlobal,
    pair<i32, Global<v8_value::Value>>,
>;

#[cfg(feature = "v8")]
pub type HashTableOpIndexDoublyThreadedList = HashTableZoneAllocator<
    __hash_value_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex_2, OffsetListTraits>>,
    UnorderedMapHasherOpIndexDoublyThreadedList,
    UnorderedMapEqualOpIndexDoublyThreadedList,
    pair<i32, DoublyThreadedList<SnapshotTableKeyOpIndex_2, OffsetListTraits>>,
>;

pub type HashTableI32SmallVector = __hash_table<
    __hash_value_type<i32, SmallVector<i32, 32>>,
    UnorderedMapHasherI32SmallVector,
    UnorderedMapEqualI32SmallVector,
    pair<i32, SmallVector<i32, 32>>,
>;

#[cfg(feature = "v8")]
pub type HashTableScriptData = __hash_table<
    __hash_value_type<i32, AllocationTrackerScriptData>,
    UnorderedMapHasherScriptData,
    UnorderedMapEqualScriptData,
    pair<i32, AllocationTrackerScriptData>,
>;

#[cfg(feature = "v8")]
pub type HashTableObjectI32 = __hash_table<
    __hash_value_type<i32, Handle<Object>>,
    UnorderedMapHasherObject,
    UnorderedMapEqualObject,
    pair<i32, Handle<Object>>,
>;

#[cfg(feature = "v8")]
pub type HashTableScopeInfoHandle = __hash_table<
    __hash_value_type<i32, Handle_2<ScopeInfo>>,
    UnorderedMapHasherScopeInfoHandle,
    UnorderedMapEqualScopeInfoHandle,
    pair<i32, Handle_2<ScopeInfo>>,
>;

#[cfg(feature = "v8")]
pub type HashTableScopeInfoTagged = __hash_table<
    __hash_value_type<i32, Tagged<ScopeInfo>>,
    UnorderedMapHasherScopeInfoTagged,
    UnorderedMapEqualScopeInfoTagged,
    pair<i32, Tagged<ScopeInfo>>,
>;

#[cfg(feature = "v8")]
pub type HashTableConstant = HashTableZoneAllocator<
    __hash_value_type<i32, Constant>,
    UnorderedMapHasherConstant,
    UnorderedMapEqualConstant,
    pair<i32, Constant>,
>;

#[cfg(feature = "v8")]
pub type HashTableScheduleGraphNode = HashTableZoneAllocator<
    __hash_value_type<i32, Ptr<ScheduleGraphNode>>,
    UnorderedMapHasherScheduleGraphNode,
    UnorderedMapEqualScheduleGraphNode,
    pair<i32, Ptr<ScheduleGraphNode>>,
>;

#[cfg(feature = "v8")]
pub type HashTableNodeI32ZoneAllocator = HashTableZoneAllocator<
    __hash_value_type<i32, Ptr<Node>>,
    UnorderedMapHasherNodeI32,
    UnorderedMapEqualNodeI32,
    pair<i32, Ptr<Node>>,
>;

#[cfg(feature = "v8")]
pub type HashTableValueNode = HashTableZoneAllocator<
    __hash_value_type<i32, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>,
    UnorderedMapHasherValueNode,
    UnorderedMapEqualValueNode,
    pair<i32, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>,
>;

#[cfg(feature = "v8")]
pub type HashTableVariable = HashTableZoneAllocator<
    __hash_value_type<i32, Variable>,
    UnorderedMapHasherVariable,
    UnorderedMapEqualVariable,
    pair<i32, Variable>,
>;

#[cfg(feature = "v8")]
pub type HashTableString16 = __hash_table<
    __hash_value_type<i32, String16>,
    UnorderedMapHasherString16,
    UnorderedMapEqualString16,
    pair<i32, String16>,
>;

#[cfg(feature = "v8")]
pub type HashTableV8DebuggerId = __hash_table<
    __hash_value_type<i32, V8DebuggerId>,
    UnorderedMapHasherV8DebuggerId,
    UnorderedMapEqualV8DebuggerId,
    pair<i32, V8DebuggerId>,
>;

#[cfg(feature = "v8")]
pub type HashTableNodeIsizeZoneAllocator = HashTableZoneAllocator<
    __hash_value_type<isize, Ptr<Node>>,
    UnorderedMapHasherNodeIsize,
    UnorderedMapEqualNodeIsize,
    pair<isize, Ptr<Node>>,
>;

#[cfg(feature = "v8")]
pub type HashTableNodeI32Pair = HashTableZoneAllocator<
    __hash_value_type<pair<i32, i8>, Ptr<Node>>,
    UnorderedMapHasherI8I32,
    UnorderedMapEqualI8I32,
    pair<pair<i32, i8>, Ptr<Node>>,
>;

pub type HashTableI32I32Pair = __hash_table<
    __hash_value_type<pair<i32, i32>, i32>,
    UnorderedMapHasherI32I32Pair,
    UnorderedMapEqualI32I32Pair,
    pair<pair<i32, i32>, i32>,
>;

#[cfg(feature = "v8")]
pub type HashTableNodeIsizePair = HashTableZoneAllocator<
    __hash_value_type<pair<isize, i8>, Ptr<Node>>,
    UnorderedMapHasherI8Isize,
    UnorderedMapEqualI8Isize,
    pair<pair<isize, i8>, Ptr<Node>>,
>;

#[cfg(feature = "cctest")]
pub type HashTableCcTest = __hash_table<
    __hash_value_type<string, Ptr<CcTest>>,
    UnorderedMapHasherI8CharTraitsCcTest,
    UnorderedMapEqualI8CharTraitsCcTest,
    pair<string, Ptr<CcTest>>,
>;

pub type HashTableBoolString = __hash_table<
    __hash_value_type<string, bool>,
    UnorderedMapHasherI8CharTraitsBool,
    UnorderedMapEqualI8CharTraitsBool,
    pair<string, bool>,
>;

pub type HashTableF64 = __hash_table<
    __hash_value_type<string, f64>,
    UnorderedMapHasherI8CharTraitsF64,
    UnorderedMapEqualI8CharTraitsF64,
    pair<string, f64>,
>;

pub type HashTableI32String = __hash_table<
    __hash_value_type<string, i32>,
    UnorderedMapHasherI8CharTraitsI32,
    UnorderedMapEqualI8CharTraitsI32,
    pair<string, i32>,
>;

#[cfg(feature = "redline")]
pub type HashTableAction = __hash_table<
    __hash_value_type<string, Action>,
    UnorderedMapHasherI8CharTraitsAction,
    UnorderedMapEqualI8CharTraitsAction,
    pair<string, Action>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableLocalLabel = __hash_table<
    __hash_value_type<string, optional_2<Ptr<Binding<LocalLabel>>>>,
    UnorderedMapHasherI8CharTraitsLocalLabel,
    UnorderedMapEqualI8CharTraitsLocalLabel,
    pair<string, optional_2<Ptr<Binding<LocalLabel>>>>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableLocalValue = __hash_table<
    __hash_value_type<string, optional_2<Ptr<Binding<LocalValue>>>>,
    UnorderedMapHasherI8CharTraitsLocalValue,
    UnorderedMapEqualI8CharTraitsLocalValue,
    pair<string, optional_2<Ptr<Binding<LocalValue>>>>,
>;

pub type HashTableStringBasicStringString = __hash_table<
    __hash_value_type<string, string>,
    UnorderedMapHasherI8CharTraitsString,
    UnorderedMapEqualI8CharTraitsString,
    pair<string, string>,
>;

#[cfg(feature = "testing")]
pub type HashTableTestSuite = __hash_table<
    __hash_value_type<string, Ptr<TestSuite>>,
    UnorderedMapHasherI8CharTraitsTestSuite,
    UnorderedMapEqualI8CharTraitsTestSuite,
    pair<string, Ptr<TestSuite>>,
>;

pub type HashTableUsizeString = __hash_table<
    __hash_value_type<string, usize>,
    UnorderedMapHasherI8CharTraitsUsize,
    UnorderedMapEqualI8CharTraitsUsize,
    pair<string, usize>,
>;

#[cfg(feature = "shell")]
pub type HashTableCounter = __hash_table<
    __hash_value_type<string, Ptr<Counter>>,
    UnorderedMapHasherI8CharTraitsCounter,
    UnorderedMapEqualI8CharTraitsCounter,
    pair<string, Ptr<Counter>>,
>;

#[cfg(feature = "builtins")]
pub type HashTableProfileDataFromFileInternal = __hash_table<
    __hash_value_type<string, ProfileDataFromFileInternal>,
    UnorderedMapHasherI8CharTraitsProfileDataFromFileInternal,
    UnorderedMapEqualI8CharTraitsProfileDataFromFileInternal,
    pair<string, ProfileDataFromFileInternal>,
>;

#[cfg(feature = "v8")]
pub type HashTableInstanceType = __hash_table<
    __hash_value_type<string, InstanceType>,
    UnorderedMapHasherI8CharTraitsInstanceType,
    UnorderedMapEqualI8CharTraitsInstanceType,
    pair<string, InstanceType>,
>;

#[cfg(feature = "unittests")]
pub type HashTableCachedKey = __hash_table<
    __hash_value_type<string, CachedKey>,
    UnorderedMapHasherI8CharTraitsCachedKey,
    UnorderedMapEqualI8CharTraitsCachedKey,
    pair<string, CachedKey>,
>;

#[cfg(feature = "redline")]
pub type HashTableBindingInfo = __hash_table<
    __hash_value_type<string_view, BindingInfo>,
    UnorderedMapHasherI8CharTraitsStringView,
    UnorderedMapEqualI8CharTraitsStringView,
    pair<string_view, BindingInfo>,
>;

#[cfg(feature = "v8")]
pub type HashTableNodeValueNode = HashTableZoneAllocator<
    __hash_value_type<tuple_3<Ptr<ValueNode>>, Ptr<maglev_ir::Node>>,
    UnorderedMapHasherI32ValueNode,
    UnorderedMapEqualI32ValueNode,
    pair<tuple_3<Ptr<ValueNode>>, Ptr<maglev_ir::Node>>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableType = __hash_table<
    __hash_value_type<TypeVector, Ptr<Type>>,
    UnorderedMapHasherTypeType,
    UnorderedMapEqualTypeType,
    pair<TypeVector, Ptr<Type>>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableCallable = __hash_table<
    __hash_value_type<TypeVector, Ptr<Callable>>,
    UnorderedMapHasherTypeCallable,
    UnorderedMapEqualTypeCallable,
    pair<TypeVector, Ptr<Callable>>,
>;

pub type HashTableI32U32Allocator =
    __hash_table<__hash_value_type<u32, i32>, UnorderedMapHasherI32U32, UnorderedMapEqualI32U32, pair<u32, i32>>;

#[cfg(feature = "v8")]
pub type HashTableI32U32ZoneAllocator = HashTableZoneAllocator<
    __hash_value_type<u32, i32>,
    UnorderedMapHasherI32U32_2,
    UnorderedMapEqualI32U32_2,
    pair<u32, i32>,
>;

pub type HashTableU32U32 =
    __hash_table<__hash_value_type<u32, u32>, UnorderedMapHasherU32U32, UnorderedMapEqualU32U32, pair<u32, u32>>;

pub type HashTableUsizePtr = __hash_table<
    __hash_value_type<u32, Ptr<usize>>,
    UnorderedMapHasherUsizePtr,
    UnorderedMapEqualUsizePtr,
    pair<u32, Ptr<usize>>,
>;

pub type HashTableBranchHint = __hash_table<
    __hash_value_type<u32, BranchHint>,
    UnorderedMapHasherBranchHint,
    UnorderedMapEqualBranchHint,
    pair<u32, BranchHint>,
>;

#[cfg(feature = "v8")]
pub type HashTableFixedUInt16Array = HashTableZoneAllocator<
    __hash_value_type<u32, Handle_2<FixedUInt16Array>>,
    UnorderedMapHasherFixedUInt16Array,
    UnorderedMapEqualFixedUInt16Array,
    pair<u32, Handle_2<FixedUInt16Array>>,
>;

#[cfg(feature = "v8")]
pub type HashTableCharacterRange = HashTableZoneAllocator<
    __hash_value_type<u32, Ptr<ZoneList<CharacterRange>>>,
    UnorderedMapHasherCharacterRange,
    UnorderedMapEqualCharacterRange,
    pair<u32, Ptr<ZoneList<CharacterRange>>>,
>;

#[cfg(feature = "v8")]
pub type HashTableVariableTrackerState = HashTableZoneAllocator<
    __hash_value_type<u32, VariableTrackerState>,
    UnorderedMapHasherVariableTrackerState,
    UnorderedMapEqualVariableTrackerState,
    pair<u32, VariableTrackerState>,
>;

#[cfg(feature = "v8")]
pub type HashTableVirtualObjectU32 = HashTableZoneAllocator<
    __hash_value_type<u32, Ptr<escape_analysis::VirtualObject>>,
    UnorderedMapHasherVirtualObject,
    UnorderedMapEqualVirtualObject,
    pair<u32, Ptr<escape_analysis::VirtualObject>>,
>;

#[cfg(feature = "v8")]
pub type HashTableBranchHintMap = __hash_table<
    __hash_value_type<u32, BranchHintMap>,
    UnorderedMapHasherBranchHintMap,
    UnorderedMapEqualBranchHintMap,
    pair<u32, BranchHintMap>,
>;

#[cfg(feature = "v8")]
pub type HashTableFunctionTypeFeedback = __hash_table<
    __hash_value_type<u32, FunctionTypeFeedback>,
    UnorderedMapHasherFunctionTypeFeedback,
    UnorderedMapEqualFunctionTypeFeedback,
    pair<u32, FunctionTypeFeedback>,
>;

pub type HashTableStringBasicStringUsize = __hash_table<
    __hash_value_type<usize, string>,
    UnorderedMapHasherStringBasicString,
    UnorderedMapEqualStringBasicString,
    pair<usize, string>,
>;

#[cfg(feature = "v8")]
pub type HashTableAsyncStackTraceUsize = __hash_table<
    __hash_value_type<usize, weak_ptr<AsyncStackTrace>>,
    UnorderedMapHasherAsyncStackTraceUsize,
    UnorderedMapEqualAsyncStackTraceUsize,
    pair<usize, weak_ptr<AsyncStackTrace>>,
>;

#[cfg(feature = "testing")]
pub type HashTableCallReaction = __hash_table<
    __hash_value_type<usize, CallReaction>,
    UnorderedMapHasherCallReaction,
    UnorderedMapEqualCallReaction,
    pair<usize, CallReaction>,
>;

pub type HashTableU32Usize = __hash_table<
    __hash_value_type<usize, u32>,
    UnorderedMapHasherU32Usize,
    UnorderedMapEqualU32Usize,
    pair<usize, u32>,
>;

#[cfg(feature = "v8")]
pub type HashTableU32ContextHash = __hash_table<
    __hash_value_type<usize, u32>,
    UnorderedMapHasherU32ContextHash,
    UnorderedMapEqualU32ContextHash,
    pair<usize, u32>,
>;

pub type HashTableUsizeUsizeHashValueType = __hash_table<
    __hash_value_type<usize, usize>,
    UnorderedMapHasherUsizeUsize,
    UnorderedMapEqualUsizeUsize,
    pair<usize, usize>,
>;

#[cfg(feature = "v8")]
pub type HashTableContext = __hash_table<
    __hash_value_type<usize, Global<Context>>,
    UnorderedMapHasherContext,
    UnorderedMapEqualContext,
    pair<usize, Global<Context>>,
>;

#[cfg(feature = "v8")]
pub type HashTableCancelable = __hash_table<
    __hash_value_type<usize, Ptr<Cancelable>>,
    UnorderedMapHasherCancelable,
    UnorderedMapEqualCancelable,
    pair<usize, Ptr<Cancelable>>,
>;

pub type HashTableVoidUsize = __hash_table<
    __hash_value_type<usize, Ptr<rt::c_void>>,
    UnorderedMapHasherVoidUsize,
    UnorderedMapEqualVoidUsize,
    pair<usize, Ptr<rt::c_void>>,
>;

#[cfg(feature = "shell")]
pub type HashTableDelayedTaskRunner = __hash_table<
    __hash_value_type<Ptr<TaskRunner>, weak_ptr<DelayedTaskRunner>>,
    UnorderedMapHasherDelayedTaskRunner,
    UnorderedMapEqualDelayedTaskRunner,
    pair<Ptr<TaskRunner>, weak_ptr<DelayedTaskRunner>>,
>;

#[cfg(feature = "v8")]
pub type HashTableU32JSDispatchHandle = __hash_table<
    __hash_value_type<JSDispatchHandle, u32>,
    UnorderedMapHasherU32JSDispatchHandle,
    UnorderedMapEqualU32JSDispatchHandle,
    pair<JSDispatchHandle, u32>,
>;

#[cfg(feature = "v8")]
pub type HashTablePerIsolateThreadData = __hash_table<
    __hash_value_type<ThreadId, Ptr<PerIsolateThreadData>>,
    UnorderedMapHasherPerIsolateThreadData,
    UnorderedMapEqualPerIsolateThreadData,
    pair<ThreadId, Ptr<PerIsolateThreadData>>,
>;

#[cfg(feature = "v8")]
pub type HashTableI32UnorderedMap = __hash_table<
    __hash_value_type<Builtin, UnorderedMapBuiltin>,
    UnorderedMapHasherI32UnorderedMap,
    UnorderedMapEqualI32UnorderedMap,
    pair<Builtin, UnorderedMapBuiltin>,
>;

#[cfg(feature = "v8")]
pub type HashTableCallProbabilities = __hash_table<
    __hash_value_type<Builtin, CallProbabilities>,
    UnorderedMapHasherCallProbabilities,
    UnorderedMapEqualCallProbabilities,
    pair<Builtin, CallProbabilities>,
>;

#[cfg(feature = "v8")]
pub type HashTableU32Builtin = __hash_table<
    __hash_value_type<Builtin, u32>,
    UnorderedMapHasherU32Builtin,
    UnorderedMapEqualU32Builtin,
    pair<i32, u32>,
>;

#[cfg(feature = "v8")]
pub type HashTableCallProbability = __hash_table<
    __hash_value_type<Builtin, CallProbability>,
    UnorderedMapHasherCallProbability,
    UnorderedMapEqualCallProbability,
    pair<Builtin, CallProbability>,
>;

#[cfg(feature = "v8")]
pub type HashTableCluster = __hash_table<
    __hash_value_type<Builtin, Ptr<Cluster>>,
    UnorderedMapHasherCluster,
    UnorderedMapEqualCluster,
    pair<Builtin, Ptr<Cluster>>,
>;

#[cfg(feature = "v8")]
pub type HashTableProfileNode = __hash_table<
    __hash_value_type<CodeEntryAndPosition, Ptr<ProfileNode>>,
    UnorderedMapHasherProfileNode,
    UnorderedMapEqualProfileNode,
    pair<CodeEntryAndPosition, Ptr<ProfileNode>>,
>;

#[cfg(feature = "v8")]
pub type HashTableUsizeHeapObject = __hash_table<
    __hash_value_type<Handle_2<HeapObject>, usize>,
    UnorderedMapHasherHeapObjectHandle,
    UnorderedMapEqualHeapObjectHandle,
    pair<Handle_2<HeapObject>, usize>,
>;

#[cfg(feature = "v8")]
pub type HashTableUnorderedStringSet = HashTableZoneAllocator<
    __hash_value_type<Handle_2<Module>, Ptr<UnorderedStringSet>>,
    UnorderedMapHasherModuleHandle,
    UnorderedMapEqualModuleHandle,
    pair<Handle_2<Module>, Ptr<UnorderedStringSet>>,
>;

#[cfg(feature = "v8")]
pub type HashTableObjectString = HashTableZoneAllocator<
    __hash_value_type<Handle_2<String>, Handle<Object>>,
    UnorderedMapHasherString,
    UnorderedMapEqualString,
    pair<Handle_2<String>, Handle<Object>>,
>;

#[cfg(feature = "v8")]
pub type HashTableStringUnorderedMap = __hash_table<
    __hash_value_type<InstanceType, UnorderedMapI32String>,
    UnorderedMapHasherStringUnorderedMap,
    UnorderedMapEqualStringUnorderedMap,
    pair<InstanceType, UnorderedMapI32String>,
>;

#[cfg(feature = "v8")]
pub type HashTableCpuProfiler = __hash_table<
    __hash_value_type<Ptr<Isolate>, Ptr<CpuProfiler>>,
    UnorderedMapHasherCpuProfiler,
    UnorderedMapEqualCpuProfiler,
    pair<Ptr<Isolate>, Ptr<CpuProfiler>>,
>;

#[cfg(feature = "v8")]
pub type HashTableWasmGCForegroundTask = __hash_table<
    __hash_value_type<Ptr<Isolate>, Ptr<WasmGCForegroundTask>>,
    UnorderedMapHasherWasmGCForegroundTask,
    UnorderedMapEqualWasmGCForegroundTask,
    pair<Ptr<Isolate>, Ptr<WasmGCForegroundTask>>,
>;

#[cfg(feature = "v8")]
pub type HashTablePerIsolateDebugData = __hash_table<
    __hash_value_type<Ptr<Isolate>, PerIsolateDebugData>,
    UnorderedMapHasherPerIsolateDebugData,
    UnorderedMapEqualPerIsolateDebugData,
    pair<Ptr<Isolate>, PerIsolateDebugData>,
>;

#[cfg(feature = "v8")]
pub type HashTableUsizePair = __hash_table<
    __hash_value_type<Ptr<MemoryChunk>, VectorUsizePairUsize>,
    UnorderedMapHasherUsizePair,
    UnorderedMapEqualUsizePair,
    pair<Ptr<MemoryChunk>, VectorUsizePairUsize>,
>;

#[cfg(feature = "v8")]
pub type HashTableIsizeMutablePage = __hash_table<
    __hash_value_type<Ptr<MutablePage>, isize>,
    UnorderedMapHasherIsize,
    UnorderedMapEqualIsize,
    pair<Ptr<MutablePage>, isize>,
>;

#[cfg(feature = "v8")]
pub type HashTableI32Scope = __hash_table<
    __hash_value_type<Ptr<Scope>, i32>,
    UnorderedMapHasherI32Scope,
    UnorderedMapEqualI32Scope,
    pair<Ptr<Scope>, i32>,
>;

#[cfg(feature = "unittests")]
pub type HashTableI32ScriptType = __hash_table<
    __hash_value_type<ScriptType, i32>,
    UnorderedMapHasherI32ScriptType,
    UnorderedMapEqualI32ScriptType,
    pair<ScriptType, i32>,
>;

#[cfg(feature = "v8")]
pub type HashTableModuleTypeIndex = HashTableZoneAllocator<
    __hash_value_type<FunctionSig, ModuleTypeIndex>,
    UnorderedMapHasherFunctionSig,
    UnorderedMapEqualFunctionSig,
    pair<FunctionSig, ModuleTypeIndex>,
>;

#[cfg(feature = "v8")]
pub type HashTableI32FlatHashSet = __hash_table<
    __hash_value_type<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>,
    UnorderedMapHasherEphemeronHashTable,
    UnorderedMapEqualEphemeronHashTable,
    pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>,
>;

#[cfg(feature = "v8")]
pub type HashTableStrHeapObject = __hash_table<
    __hash_value_type<TaggedHeapObject, Ptr<i8>>,
    UnorderedMapHasherHeapObjectTaggedStr,
    UnorderedMapEqualHeapObjectTaggedStr,
    pair<TaggedHeapObject, Ptr<i8>>,
>;

#[cfg(feature = "v8")]
pub type HashTableHeapObjectTagged = __hash_table<
    __hash_value_type<TaggedHeapObject, TaggedHeapObject>,
    UnorderedMapHasherHeapObjectTaggedHeapObject,
    UnorderedMapEqualHeapObjectTaggedHeapObject,
    pair<TaggedHeapObject, TaggedHeapObject>,
>;

#[cfg(feature = "v8")]
pub type HashTableMap = __hash_table<
    __hash_value_type<TaggedHeapObject, Tagged<Map>>,
    UnorderedMapHasherHeapObjectTaggedMap,
    UnorderedMapEqualHeapObjectTaggedMap,
    pair<TaggedHeapObject, Tagged<Map>>,
>;

#[cfg(feature = "v8")]
pub type HashTableNativeContextTagInfo = __hash_table<
    __hash_value_type<TaggedHeapObject, NativeContextTagInfo>,
    UnorderedMapHasherHeapObjectTaggedNativeContextTagInfo,
    UnorderedMapEqualHeapObjectTaggedNativeContextTagInfo,
    pair<TaggedHeapObject, NativeContextTagInfo>,
>;

#[cfg(feature = "v8")]
pub type HashTableJSObjectFieldStats = __hash_table<
    __hash_value_type<Tagged<Map>, JSObjectFieldStats>,
    UnorderedMapHasherMap,
    UnorderedMapEqualMap,
    pair<Tagged<Map>, JSObjectFieldStats>,
>;

#[cfg(feature = "v8")]
pub type HashTableProcessedFeedback = HashTableZoneAllocator<
    __hash_value_type<FeedbackSource, Ptr<ProcessedFeedback>>,
    UnorderedMapHasherProcessedFeedback,
    UnorderedMapEqualProcessedFeedback,
    pair<FeedbackSource, Ptr<ProcessedFeedback>>,
>;

#[cfg(feature = "v8")]
pub type HashTableCachedStateValues = HashTableZoneAllocator<
    __hash_value_type<FrameStateInput, Ptr<CachedStateValues>>,
    UnorderedMapHasherCachedStateValues,
    UnorderedMapEqualCachedStateValues,
    pair<FrameStateInput, Ptr<CachedStateValues>>,
>;

#[cfg(feature = "v8")]
pub type HashTableBoolNode = HashTableZoneAllocator<
    __hash_value_type<Ptr<Node>, bool>,
    UnorderedMapHasherBool,
    UnorderedMapEqualBool,
    pair<Ptr<Node>, bool>,
>;

#[cfg(feature = "v8")]
pub type HashTableI32Node = HashTableZoneAllocator<
    __hash_value_type<Ptr<Node>, i32>,
    UnorderedMapHasherI32Node,
    UnorderedMapEqualI32Node,
    pair<Ptr<Node>, i32>,
>;

#[cfg(feature = "v8")]
pub type HashTableNodeVector = HashTableZoneAllocator<
    __hash_value_type<Ptr<Node>, NodeVector>,
    UnorderedMapHasherNodeVector,
    UnorderedMapEqualNodeVector,
    pair<Ptr<Node>, NodeVector>,
>;

#[cfg(feature = "v8")]
pub type HashTablePropertyAccessInfo = HashTableZoneAllocator<
    __hash_value_type<PropertyAccessTarget, PropertyAccessInfo>,
    UnorderedMapHasherPropertyAccessInfo,
    UnorderedMapEqualPropertyAccessInfo,
    pair<PropertyAccessTarget, PropertyAccessInfo>,
>;

#[cfg(feature = "v8")]
pub type HashTableGapJumpRecordRecord = HashTableZoneAllocator<
    __hash_value_type<RpoNumber, ZoneVector<GapJumpRecordRecord>>,
    UnorderedMapHasherGapJumpRecordRecord,
    UnorderedMapEqualGapJumpRecordRecord,
    pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>,
>;

#[cfg(feature = "v8")]
pub type HashTablePackNodeZoneVector = HashTableZoneAllocator<
    __hash_value_type<OpIndex, ZoneVector<Ptr<PackNode>>>,
    UnorderedMapHasherPackNodeZoneVector,
    UnorderedMapEqualPackNodeZoneVector,
    pair<OpIndex, ZoneVector<Ptr<PackNode>>>,
>;

#[cfg(feature = "v8")]
pub type HashTableShufflePackNode = HashTableZoneAllocator<
    __hash_value_type<OpIndex, ZoneVector<Ptr<ShufflePackNode>>>,
    UnorderedMapHasherShufflePackNode,
    UnorderedMapEqualShufflePackNode,
    pair<OpIndex, ZoneVector<Ptr<ShufflePackNode>>>,
>;

#[cfg(feature = "v8")]
pub type HashTablePackNode = HashTableZoneAllocator<
    __hash_value_type<OpIndex, Ptr<PackNode>>,
    UnorderedMapHasherPackNode,
    UnorderedMapEqualPackNode,
    pair<OpIndex, Ptr<PackNode>>,
>;

#[cfg(feature = "v8")]
pub type HashTableBaseData = HashTableZoneAllocator<
    __hash_value_type<OpIndex, BaseData>,
    UnorderedMapHasherBaseData,
    UnorderedMapEqualBaseData,
    pair<OpIndex, BaseData>,
>;

#[cfg(feature = "v8")]
pub type HashTableValueType = HashTableZoneAllocator<
    __hash_value_type<OpIndex, ValueType>,
    UnorderedMapHasherValueType,
    UnorderedMapEqualValueType,
    pair<OpIndex, ValueType>,
>;

#[cfg(feature = "v8")]
pub type HashTableOpIndexSnapshotTableKey = HashTableZoneAllocator<
    __hash_value_type<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>,
    UnorderedMapHasherOpIndexSnapshotTableKey,
    UnorderedMapEqualOpIndexSnapshotTableKey,
    pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>,
>;

#[cfg(feature = "v8")]
pub type HashTableInlinedAllocationZoneUnorderedSet = HashTableZoneAllocator<
    __hash_value_type<Ptr<InlinedAllocation>, Ptr<ZoneUnorderedSetInlinedAllocation>>,
    UnorderedMapHasherInlinedAllocation,
    UnorderedMapEqualInlinedAllocation,
    pair<Ptr<InlinedAllocation>, Ptr<ZoneUnorderedSetInlinedAllocation>>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableUsizeCallable = __hash_table<
    __hash_value_type<Ptr<Callable>, usize>,
    UnorderedMapHasherUsizeCallable,
    UnorderedMapEqualUsizeCallable,
    pair<Ptr<Callable>, usize>,
>;

#[cfg(feature = "v8")]
pub type HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey = __hash_table<
    __hash_value_type<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>,
    UnorderedMapHasherWasmWrapperHandleWeakPtrImportWrapperCacheKey,
    UnorderedMapEqualWasmWrapperHandleWeakPtrImportWrapperCacheKey,
    pair<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>,
>;

#[cfg(feature = "v8")]
pub type HashTableCodeToLogPerModule = __hash_table<
    __hash_value_type<Ptr<NativeModule>, CodeToLogPerModule>,
    UnorderedMapHasherCodeToLogPerModule,
    UnorderedMapEqualCodeToLogPerModule,
    pair<Ptr<NativeModule>, CodeToLogPerModule>,
>;

#[cfg(feature = "v8")]
pub type HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey = __hash_table<
    __hash_value_type<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>,
    UnorderedMapHasherWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
    UnorderedMapEqualWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
    pair<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>,
>;

#[cfg(feature = "testing")]
pub type HashTableInstructionStatisticsEntry = __hash_table<
    __hash_value_type<WasmOpcode, InstructionStatisticsEntry>,
    UnorderedMapHasherInstructionStatisticsEntry,
    UnorderedMapEqualInstructionStatisticsEntry,
    pair<WasmOpcode, InstructionStatisticsEntry>,
>;

#[cfg(feature = "v8")]
pub type HashTableV8DebuggerScript = __hash_table<
    __hash_value_type<String16, shared_ptr<V8DebuggerScript>>,
    UnorderedMapHasherV8DebuggerScript,
    UnorderedMapEqualV8DebuggerScript,
    pair<String16, shared_ptr<V8DebuggerScript>>,
>;

#[cfg(feature = "v8")]
pub type HashTableScript = __hash_table<
    __hash_value_type<String16, UniquePtrScript>,
    UnorderedMapHasherScript,
    UnorderedMapEqualScript,
    pair<String16, UniquePtrScript>,
>;

#[cfg(feature = "v8")]
pub type HashTableI32UnorderedSet = __hash_table<
    __hash_value_type<String16, UnorderedSetI32EqualTo>,
    UnorderedMapHasherI32UnorderedSet,
    UnorderedMapEqualI32UnorderedSet,
    pair<String16, UnorderedSetI32EqualTo>,
>;

#[cfg(feature = "v8")]
pub type HashTableI32Pair = __hash_table<
    __hash_value_type<String16, VectorI32PairI32>,
    UnorderedMapHasherI32Pair,
    UnorderedMapEqualI32Pair,
    pair<String16, VectorI32PairI32>,
>;

#[cfg(feature = "v8")]
pub type HashTablePropertyPreview = __hash_table<
    __hash_value_type<String16, Ptr<PropertyPreview>>,
    UnorderedMapHasherPropertyPreview,
    UnorderedMapEqualPropertyPreview,
    pair<String16, Ptr<PropertyPreview>>,
>;

#[cfg(feature = "v8")]
pub type HashTableStackFrame = __hash_table<
    __hash_value_type<CachedStackFrameKey, weak_ptr<StackFrame>>,
    UnorderedMapHasherStackFrame,
    UnorderedMapEqualStackFrame,
    pair<CachedStackFrameKey, weak_ptr<StackFrame>>,
>;

#[cfg(feature = "v8")]
pub type HashTableI32V8DebuggerAgentImpl = __hash_table<
    __hash_value_type<Ptr<V8DebuggerAgentImpl>, i32>,
    UnorderedMapHasherI32V8DebuggerAgentImpl,
    UnorderedMapEqualI32V8DebuggerAgentImpl,
    pair<Ptr<V8DebuggerAgentImpl>, i32>,
>;

#[cfg(feature = "v8")]
pub type HashTableI32V8RuntimeAgentImpl = __hash_table<
    __hash_value_type<Ptr<V8RuntimeAgentImpl>, i32>,
    UnorderedMapHasherI32V8RuntimeAgentImpl,
    UnorderedMapEqualI32V8RuntimeAgentImpl,
    pair<Ptr<V8RuntimeAgentImpl>, i32>,
>;

#[cfg(feature = "v8")]
pub type HashTableAsyncStackTraceVoid = __hash_table<
    __hash_value_type<Ptr<rt::c_void>, weak_ptr<AsyncStackTrace>>,
    UnorderedMapHasherAsyncStackTraceVoid,
    UnorderedMapEqualAsyncStackTraceVoid,
    pair<Ptr<rt::c_void>, weak_ptr<AsyncStackTrace>>,
>;

#[cfg(feature = "v8")]
pub type HashTableSerializerReference = __hash_table<
    __hash_value_type<Ptr<rt::c_void>, SerializerReference>,
    UnorderedMapHasherSerializerReference,
    UnorderedMapEqualSerializerReference,
    pair<Ptr<rt::c_void>, SerializerReference>,
>;

pub type HashTableVoidVoidHashValueType = __hash_table<
    __hash_value_type<Ptr<rt::c_void>, Ptr<rt::c_void>>,
    UnorderedMapHasherVoidVoid,
    UnorderedMapEqualVoidVoid,
    pair<Ptr<rt::c_void>, Ptr<rt::c_void>>,
>;

#[cfg(feature = "v8")]
pub type HashTableAbstractCode = __hash_table<
    pair<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>>,
    EnumerateCompiledFunctionsClosure,
    EqualToSharedFunctionInfo,
>;

#[cfg(feature = "shell")]
pub type HashTableWorker =
    __hash_table<shared_ptr<Worker>, HashSharedPtr<shared_ptr<Worker>>, equal_to<shared_ptr<Worker>>>;

#[cfg(feature = "v8")]
pub type HashTableWasmWrapperHandleSharedPtrWasmWrapperHandle = __hash_table<
    shared_ptr<WasmWrapperHandle>,
    HashSharedPtr<shared_ptr<WasmWrapperHandle>>,
    equal_to<shared_ptr<WasmWrapperHandle>>,
>;

#[cfg(feature = "v8")]
pub type HashTableEvaluateCallback = __hash_table<
    shared_ptr<EvaluateCallback>,
    HashSharedPtr<shared_ptr<EvaluateCallback>>,
    equal_to<shared_ptr<EvaluateCallback>>,
>;

#[cfg(feature = "redline")]
pub type HashTableStatementVector = __hash_table<
    Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    HashPtr<Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>>,
    equal_to<Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>>,
>;

pub type HashTableU32 = __hash_table<u32, functional::hash<u32>, equal_to<u32>>;

pub type HashTableUsizeUsize = __hash_table<usize, functional::hash<usize>, equal_to<usize>>;

#[cfg(feature = "shell")]
pub type HashTableDynamicImportData =
    __hash_table<Ptr<DynamicImportData>, HashPtr<Ptr<DynamicImportData>>, equal_to<Ptr<DynamicImportData>>>;

pub type HashTableTraceStateObserver =
    __hash_table<Ptr<TraceStateObserver>, HashPtr<Ptr<TraceStateObserver>>, equal_to<Ptr<TraceStateObserver>>>;

#[cfg(feature = "v8")]
pub type HashTableAllocationObserver =
    __hash_table<Ptr<AllocationObserver>, HashPtr<Ptr<AllocationObserver>>, equal_to<Ptr<AllocationObserver>>>;

#[cfg(feature = "v8")]
pub type HashTableHeapObjectHandle =
    __hash_table<Handle_2<HeapObject>, HandleHash<HeapObject>, HandleEqualTo<HeapObject>>;

#[cfg(feature = "v8")]
pub type HashTableModule =
    HashTableZoneAllocator<Handle_2<Module>, ModuleHandleHash, ModuleHandleEqual, Handle_2<Module>>;

#[cfg(feature = "v8")]
pub type HashTableStringHandleHash =
    HashTableZoneAllocator<Handle_2<String>, HandleHash<String>, HandleEqualTo<String>, Handle_2<String>>;

#[cfg(feature = "v8")]
pub type HashTableStringStringHandleHash =
    HashTableZoneAllocator<Handle_2<String>, StringHandleHash, StringHandleEqual, Handle_2<String>>;

pub type HashTableInlineCacheState =
    __hash_table<InlineCacheState, functional::hash<InlineCacheState>, equal_to<InlineCacheState>>;

#[cfg(feature = "v8")]
pub type HashTableIsolate = __hash_table<Ptr<Isolate>, HashPtr<Ptr<Isolate>>, equal_to<Ptr<Isolate>>>;

#[cfg(feature = "v8")]
pub type HashTableNativeContext = __hash_table<Tagged<NativeContext>, ObjectHasher, equal_to<Tagged<NativeContext>>>;

#[cfg(feature = "v8")]
pub type HashTableSourceTextModule = HashTableZoneAllocator<
    Tagged<SourceTextModule>,
    ModuleHash,
    equal_to<Tagged<SourceTextModule>>,
    Tagged<SourceTextModule>,
>;

#[cfg(feature = "v8")]
pub type HashTableNodeNodeAllocator = __hash_table<Ptr<Node>, HashPtr<Ptr<Node>>, equal_to<Ptr<Node>>>;

#[cfg(feature = "v8")]
pub type HashTableNodeNodeZoneAllocator =
    HashTableZoneAllocator<Ptr<Node>, hash<Ptr<Node>>, equal_to<Ptr<Node>>, Ptr<Node>>;

#[cfg(feature = "unittests")]
pub type HashTableOpIndexOpIndexAllocator = __hash_table<OpIndex, hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type HashTableOpIndexOpIndexZoneAllocator =
    HashTableZoneAllocator<OpIndex, hash<OpIndex>, equal_to<OpIndex>, OpIndex>;

#[cfg(feature = "v8")]
pub type HashTableInlinedAllocation = HashTableZoneAllocator<
    Ptr<InlinedAllocation>,
    hash<Ptr<InlinedAllocation>>,
    equal_to<Ptr<InlinedAllocation>>,
    Ptr<InlinedAllocation>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableBlockBlock = __hash_table<Ptr<cfg::Block>, HashPtr<Ptr<cfg::Block>>, equal_to<Ptr<cfg::Block>>>;

#[cfg(feature = "torque_base")]
pub type HashTableBuiltinPointerType =
    __hash_table<BuiltinPointerType, hash<BuiltinPointerType>, equal_to<BuiltinPointerType>>;

#[cfg(feature = "torque_base")]
pub type HashTableUnionType = __hash_table<UnionType, hash<UnionType>, equal_to<UnionType>>;

#[cfg(feature = "unittests")]
pub type HashTableMockJobHandle_2 = __hash_table<
    Ptr<MockPlatformMockJobHandle>,
    HashPtr<Ptr<MockPlatformMockJobHandle>>,
    equal_to<Ptr<MockPlatformMockJobHandle>>,
>;

#[cfg(feature = "unittests")]
pub type HashTableMockJobHandle = __hash_table<
    Ptr<wasm_metrics_unittest::MockPlatformMockJobHandle>,
    HashPtr<Ptr<wasm_metrics_unittest::MockPlatformMockJobHandle>>,
    equal_to<Ptr<wasm_metrics_unittest::MockPlatformMockJobHandle>>,
>;

#[cfg(feature = "unittests")]
pub type HashTableCanonicalTypeIndex =
    __hash_table<CanonicalTypeIndex, hash<CanonicalTypeIndex>, equal_to<CanonicalTypeIndex>>;

#[cfg(feature = "v8")]
pub type HashTableNativeModule =
    __hash_table<Ptr<NativeModule>, HashPtr<Ptr<NativeModule>>, equal_to<Ptr<NativeModule>>>;

#[cfg(feature = "v8")]
pub type HashTableCanonicalGroup = __hash_table<CanonicalGroup, hash<CanonicalGroup>, equal_to<CanonicalGroup>>;

#[cfg(feature = "v8")]
pub type HashTableCanonicalSingletonGroup =
    __hash_table<CanonicalSingletonGroup, hash<CanonicalSingletonGroup>, equal_to<CanonicalSingletonGroup>>;

#[cfg(feature = "v8")]
pub type HashTableWasmCode = __hash_table<Ptr<WasmCode>, HashPtr<Ptr<WasmCode>>, equal_to<Ptr<WasmCode>>>;

#[cfg(feature = "v8")]
pub type HashTableWeakPtr = __hash_table<Ptr<WeakPtr>, HashPtr<Ptr<WeakPtr>>, equal_to<Ptr<WeakPtr>>>;

pub type HashTableVoidVoid = __hash_table<Ptr<rt::c_void>, HashPtr<Ptr<rt::c_void>>, equal_to<Ptr<rt::c_void>>>;

impl<_Tp: Copy, _Hash: Copy, _Equal: Copy, T: Copy> __hash_table<_Tp, _Hash, _Equal, T> {
    // --- Member data end ---

    #[inline]
    pub unsafe fn size_mut(&self) -> Ptr<usize> { self.__size.p() }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __copy_construct_with_own_iter(
        &self,
        mut __other_iter: Ptr<__hash_node_base<Ptr<__hash_node<_Tp, T>>>>,
        mut __own_iter: Ptr<__hash_node_base<Ptr<__hash_node<_Tp, T>>>>,
        mut __current_chash: usize,
    ) where
        unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>: rt::Destroy,
        Ptr<T>: ConstructAtChunkSourceChunk<T, Ptr<T>, 0, 0, false>,
    {
        let bucket_count = self.bucket_count();
        while !__other_iter.is_null() {
            {
                rt::scoped!(
                    unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>,
                    new_node = self.__construct_node_hash::<Ptr<T>, T, false>(
                        __other_iter.__hash(),
                        *__other_iter.__upcast().__get_value()
                    )
                );
                let new_chash = __constrain_hash_2(
                    new_node.arrow().cast::<__hash_node_base<Ptr<__hash_node<_Tp, T>>>>().__hash(),
                    bucket_count,
                );
                if new_chash != __current_chash {
                    *self.__bucket_list.index(new_chash).m() = __own_iter;
                    __current_chash = new_chash;
                }
                __own_iter.m().__next = new_node.release().cast();
                __own_iter = __own_iter.__next;
            }
            __other_iter = __other_iter.__next;
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __copy_construct(&self, mut __other_iter: Ptr<__hash_node_base<Ptr<__hash_node<_Tp, T>>>>)
    where
        unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>: rt::Destroy,
        Ptr<T>: ConstructAtChunkSourceChunk<T, Ptr<T>, 0, 0, false>,
    {
        let mut own_iter = self.__first_node.__ptr();
        // If copying a node throws, the nodes that have already been constructed and linked into the
        // list have to be deallocated. When this is called from the copy constructor the enclosing
        // __hash_table is not fully constructed yet, so its destructor would not run to release them.
        // This is also reached from operator= when assigning into an empty table; there the table
        // stays alive, so we must leave it in a valid empty state: besides releasing the nodes we
        // clear the bucket pointers, which were made to point into the now-deallocated node list.
        rt::local!(__exception_guard_noexceptions<CopyConstructClosure<_Tp, _Hash, _Equal, allocator<T>, Self>>, mut guard = __make_exception_guard::<CopyConstructClosure<_Tp, _Hash, _Equal, allocator<T>, __hash_table<_Tp, _Hash, _Equal, T>>, __exception_guard_noexceptions<CopyConstructClosure<_Tp, _Hash, _Equal, allocator<T>, __hash_table<_Tp, _Hash, _Equal, T>>>>(CopyConstructClosure::<_Tp, _Hash, _Equal, allocator<T>, __hash_table<_Tp, _Hash, _Equal, T>> { this_: self.p(), _of: PhantomData }));
        {
            rt::scoped!(
                unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>,
                new_node = self.__construct_node_hash::<Ptr<T>, T, false>(
                    __other_iter.__hash(),
                    *__other_iter.__upcast().__get_value()
                )
            );
            own_iter.m().__next = new_node.release().cast();
        }
        let current_chash = __constrain_hash_2(own_iter.__next.__hash(), self.bucket_count());
        *self.__bucket_list.index(current_chash).m() = own_iter;
        __other_iter = __other_iter.__next;
        own_iter = own_iter.__next;
        self.__copy_construct_with_own_iter(__other_iter, own_iter, current_chash);
        guard.__complete();
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.__size }

    #[inline]
    pub unsafe fn hash_function_mut(&self) -> Ptr<_Hash> { self.__bucket_list.p().cast() }

    #[inline]
    pub unsafe fn hash_function(&self) -> Ptr<_Hash> { self.__bucket_list.p().cast() }

    #[inline]
    pub unsafe fn max_load_factor_mut(&self) -> Ptr<f32> { self.__max_load_factor.p() }

    #[inline]
    pub unsafe fn max_load_factor(&self) -> f32 { self.__max_load_factor }

    #[inline]
    pub unsafe fn key_eq_mut(&self) -> Ptr<_Equal> { self.__bucket_list.p().cast() }

    #[inline]
    pub unsafe fn key_eq(&self) -> Ptr<_Equal> { self.__bucket_list.p().cast() }

    #[inline]
    pub unsafe fn __node_alloc_mut(&self) -> Ptr<allocator<__hash_node<_Tp, T>>> { self.__bucket_list.p().cast() }

    #[inline]
    pub unsafe fn __emplace_unique_4<_Args0: Copy, U: Copy>(
        &self,
        __args: Ptr<T>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<_Tp, T>>>, bool>
    where
        __priority_tag_1: TryKeyExtractionImplEmplaceUniqueClosure<
                HashTableEmplaceUniqueClosure<_Tp, _Hash, _Equal, allocator<T>, _Args0, Self>,
                HashTableEmplaceUniqueClosureAllocator<_Tp, _Hash, _Equal, _Args0, T>,
                T,
                __hash_iterator<Ptr<__hash_node<_Tp, T>>>,
                U,
                pair<__hash_iterator<Ptr<__hash_node<_Tp, T>>>, bool>,
                _Args0,
            >,
    {
        __try_key_extraction_emplace_unique_closure::<
            U,
            HashTableEmplaceUniqueClosure<
                _Tp,
                _Hash,
                _Equal,
                allocator<T>,
                _Args0,
                __hash_table<_Tp, _Hash, _Equal, T>,
            >,
            HashTableEmplaceUniqueClosureAllocator<_Tp, _Hash, _Equal, _Args0, T>,
            _Args0,
            T,
            __hash_iterator<Ptr<__hash_node<_Tp, T>>>,
        >(
            HashTableEmplaceUniqueClosure::<
                _Tp,
                _Hash,
                _Equal,
                allocator<T>,
                _Args0,
                __hash_table<_Tp, _Hash, _Equal, T>,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            HashTableEmplaceUniqueClosureAllocator::<_Tp, _Hash, _Equal, _Args0, T> {
                this_: self.p(),
                _of: PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __rehash_unique(&self, __n: usize) { self.__rehash::<true>(__n); }

    #[inline]
    pub unsafe fn __rehash_unique_2(&self, __n: usize) { self.__rehash_2(__n); }

    #[inline]
    pub unsafe fn __reserve_unique(&self, __n: usize) {
        self.__rehash_unique(rt::f32_to_usize(ceil_2(__n as f32 / *self.max_load_factor_mut())));
    }

    #[inline]
    pub unsafe fn bucket_count(&self) -> usize { self.__bucket_list.get_deleter().size() }

    #[inline]
    pub unsafe fn __move_assign_alloc(&self, __u: Ptr<Self>) {
        self.__move_assign_alloc_with_true_type(__u, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __move_assign_alloc_with_true_type(&self, __u: Ptr<Self>, p2: false_type) {}

    #[inline]
    pub unsafe fn __deallocate_node(&self, __nd: Ptr<__hash_node<_Tp, T>>) {
        let alloc_ = self.__node_alloc_mut();
        allocator_traits::<allocator<__hash_node<_Tp, T>>>::deallocate(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_4(&self, __nd: Ptr<__hash_node<_Tp, T>>) {
        let alloc_: Ptr<allocator<__hash_node<_Tp, T>>> = self.__node_alloc_mut();
        allocator_traits::deallocate_2(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_2(&self, __nd: Ptr<__hash_node<_Tp, T>>)
    where
        Ptr<T>: DestroyAt<()>,
    {
        let alloc_ = self.__node_alloc_mut();
        allocator_traits::<allocator<__hash_node<_Tp, T>>>::destroy::<T, allocator<__hash_node<_Tp, T>>, ()>(
            *alloc_,
            __nd.__get_value(),
        );
        __destroy_at_hash_node(__nd);
        allocator_traits::<allocator<__hash_node<_Tp, T>>>::deallocate(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_3(&self, __nd: Ptr<__hash_node<_Tp, T>>)
    where
        Ptr<T>: DestroyAt<()>,
    {
        let alloc_: Ptr<allocator<__hash_node<_Tp, T>>> = self.__node_alloc_mut();
        allocator_traits::<allocator<__hash_node<_Tp, T>>>::destroy::<T, allocator<__hash_node<_Tp, T>>, ()>(
            *alloc_,
            __nd.__get_value(),
        );
        __destroy_at_hash_node(__nd);
        allocator_traits::deallocate_2(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list(&self, mut __np: Ptr<__hash_node_base<Ptr<__hash_node<_Tp, T>>>>) {
        while !__np.is_null() {
            let next = __np.__next;
            self.__deallocate_node(__np.__upcast());
            __np = next;
        }
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_4(&self, mut __np: Ptr<__hash_node_base<Ptr<__hash_node<_Tp, T>>>>) {
        while !__np.is_null() {
            let next = __np.__next;
            self.__deallocate_node_4(__np.__upcast());
            __np = next;
        }
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_2(&self, mut __np: Ptr<__hash_node_base<Ptr<__hash_node<_Tp, T>>>>)
    where
        Ptr<T>: DestroyAt<()>,
    {
        while !__np.is_null() {
            let next = __np.__next;
            self.__deallocate_node_2(__np.__upcast());
            __np = next;
        }
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_3(&self, mut __np: Ptr<__hash_node_base<Ptr<__hash_node<_Tp, T>>>>)
    where
        Ptr<T>: DestroyAt<()>,
    {
        while !__np.is_null() {
            let next = __np.__next;
            self.__deallocate_node_3(__np.__upcast());
            __np = next;
        }
    }

    pub unsafe fn construct_move(&self, __u: Ptr<Self>) {
        self.m().__bucket_list = UniquePtrArrayArray::new_move(__u.__bucket_list.p());
        self.m().__first_node = __u.__first_node;
        self.m().__size = __u.__size;
        self.m().__max_load_factor = __u.__max_load_factor;
        if *self.size_mut() > 0 {
            *self.__bucket_list.index(__constrain_hash_2(self.__first_node.__next.__hash(), self.bucket_count())).m() =
                self.__first_node.__ptr();
            __u.m().__first_node.__next = Ptr::null();
            *__u.size_mut().m() = 0;
        }
    }

    pub unsafe fn destroy_3(&self) {
        self.__deallocate_node_list(self.__first_node.__next);
        self.__bucket_list.destroy_2();
    }

    pub unsafe fn destroy_2(&self) {
        self.__deallocate_node_list_4(self.__first_node.__next);
        self.__bucket_list.destroy();
    }

    pub unsafe fn destroy_4(&self)
    where
        Ptr<T>: DestroyAt<()>,
    {
        self.__deallocate_node_list_2(self.__first_node.__next);
        self.__bucket_list.destroy_2();
    }

    pub unsafe fn destroy(&self)
    where
        Ptr<T>: DestroyAt<()>,
    {
        self.__deallocate_node_list_3(self.__first_node.__next);
        self.__bucket_list.destroy();
    }

    #[inline]
    pub unsafe fn assign_move(&self, __u: Ptr<Self>) -> Ptr<Self>
    where
        Self: MoveAssign,
    {
        <Self as MoveAssign>::__move_assign(self, __u, rt::zeroed!(false_type));
        self.p()
    }

    #[inline]
    pub unsafe fn begin_mut(&self) -> __hash_iterator<Ptr<__hash_node<_Tp, T>>> {
        __hash_iterator::with_node(self.__first_node.__next)
    }

    #[inline]
    pub unsafe fn end_mut(&self) -> __hash_iterator<Ptr<__hash_node<_Tp, T>>> {
        __hash_iterator::with_node(Ptr::null())
    }

    #[inline]
    pub unsafe fn begin(&self) -> __hash_const_iterator<Ptr<__hash_node<_Tp, T>>> {
        __hash_const_iterator::with_node(self.__first_node.__next)
    }

    #[inline]
    pub unsafe fn end(&self) -> __hash_const_iterator<Ptr<__hash_node<_Tp, T>>> {
        __hash_const_iterator::with_node(Ptr::null())
    }

    pub unsafe fn clear(&self) {
        if *self.size_mut() > 0 {
            self.__deallocate_node_list(self.__first_node.__next);
            self.m().__first_node.__next = Ptr::null();
            let bc = self.bucket_count();
            for __i in 0..bc {
                *self.__bucket_list.index(__i).m() = Ptr::null();
            }
            *self.size_mut().m() = 0;
        }
    }

    pub unsafe fn clear_2(&self)
    where
        Ptr<T>: DestroyAt<()>,
    {
        if *self.size_mut() > 0 {
            self.__deallocate_node_list_2(self.__first_node.__next);
            self.m().__first_node.__next = Ptr::null();
            let bc = self.bucket_count();
            for __i in 0..bc {
                *self.__bucket_list.index(__i).m() = Ptr::null();
            }
            *self.size_mut().m() = 0;
        }
    }

    /// Insert the node __nd into the container by pushing it into the right bucket,
    /// and updating size(). Assumes that __nd->__hash is up-to-date, and that
    /// rehashing has already occurred and that no element with the same key exists
    /// in the map.
    pub unsafe fn __node_insert_unique_perform(&self, __nd: Ptr<__hash_node<_Tp, T>>) {
        let bc = self.bucket_count();
        let chash = __constrain_hash_2(__nd.__hash(), bc);
        // insert_after __bucket_list_[__chash], or __first_node if bucket is null
        let mut pn = *self.__bucket_list.index(chash);
        if pn.is_null() {
            pn = self.__first_node.__ptr();
            __nd.m().__next = pn.__next;
            pn.m().__next = __nd.__ptr();
            // fix up __bucket_list_
            *self.__bucket_list.index(chash).m() = pn;
            if !__nd.__next.is_null() {
                *self.__bucket_list.index(__constrain_hash_2(__nd.__next.__hash(), bc)).m() = __nd.__ptr();
            }
        } else {
            __nd.m().__next = pn.__next;
            pn.m().__next = __nd.__ptr();
        }
        let p = self.size_mut();
        *p.m() = (*p).wrapping_add(1);
    }

    pub unsafe fn __rehash<const UNIQUE_KEYS: bool>(&self, mut __n: usize)
    where
        Self: DoRehash<UNIQUE_KEYS>,
    {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = self.bucket_count();
        if __n > bc {
            <Self as DoRehash<UNIQUE_KEYS>>::__do_rehash(self, __n);
        } else if __n < bc {
            __n = __n.max(if __is_hash_power2_2(bc) {
                __next_hash_pow2_2(rt::f32_to_usize(ceil_2(*self.size_mut() as f32 / *self.max_load_factor_mut())))
            } else {
                __next_prime(rt::f32_to_usize(ceil_2(*self.size_mut() as f32 / *self.max_load_factor_mut())))
            });
            if __n < bc {
                <Self as DoRehash<UNIQUE_KEYS>>::__do_rehash(self, __n);
            }
        }
    }

    pub unsafe fn __rehash_2(&self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc: usize = self.bucket_count();
        if __n > bc {
            self.__do_rehash(__n);
        } else if __n < bc {
            __n = __n.max(if __is_hash_power2(bc) {
                __next_hash_pow2(rt::f32_to_usize(ceil(*self.size_mut() as f32 / *self.max_load_factor_mut())))
            } else {
                __next_prime(rt::f32_to_usize(ceil(*self.size_mut() as f32 / *self.max_load_factor_mut())))
            });
            if __n < bc {
                self.__do_rehash(__n);
            }
        }
    }

    pub unsafe fn __do_rehash_unique_keys(&self, __bucket_count: usize) {
        let ptr_alloc = self.__bucket_list.get_deleter_mut().__alloc_mut();
        self.__bucket_list.reset_with_ptr(if __bucket_count > 0 {
            allocator_traits::<allocator<Ptr<__hash_node_base<Ptr<__hash_node<_Tp, T>>>>>>::allocate(
                ptr_alloc,
                __bucket_count,
            )
        } else {
            Ptr::null()
        });
        *self.__bucket_list.get_deleter_mut().size_mut().m() = __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *self.__bucket_list.index(__i).m() = Ptr::null();
        }
        let mut pp = self.__first_node.__ptr();
        let mut cp = pp.__next;
        if cp.is_null() {
            return;
        }
        let mut chash = __constrain_hash_2(cp.__hash(), __bucket_count);
        *self.__bucket_list.index(chash).m() = pp;
        let mut phash = chash;
        pp = cp;
        cp = cp.__next;
        while !cp.is_null() {
            chash = __constrain_hash_2(cp.__hash(), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*self.__bucket_list.index(chash)).is_null() {
                *self.__bucket_list.index(chash).m() = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                pp.m().__next = np.__next;
                np.m().__next = (*self.__bucket_list.index(chash)).__next;
                (*self.__bucket_list.index(chash)).m().__next = cp;
            }
            cp = pp.__next;
        }
    }

    pub unsafe fn __do_rehash(&self, __bucket_count: usize) {
        let ptr_alloc: Ptr<allocator<Ptr<__hash_node_base<Ptr<__hash_node<_Tp, T>>>>>> =
            self.__bucket_list.get_deleter_mut().__alloc_mut();
        self.__bucket_list.reset_with_ptr_2(if __bucket_count > 0 {
            allocator_traits::allocate_2(ptr_alloc, __bucket_count)
        } else {
            Ptr::null()
        });
        *self.__bucket_list.get_deleter_mut().size_mut().m() = __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *self.__bucket_list.index(__i).m() = Ptr::null();
        }
        let mut pp: Ptr<__hash_node_base<Ptr<__hash_node<_Tp, T>>>> = self.__first_node.__ptr();
        let mut cp = pp.__next;
        if cp.is_null() {
            return;
        }
        let mut chash: usize = __constrain_hash(cp.__hash(), __bucket_count);
        *self.__bucket_list.index(chash).m() = pp;
        let mut phash = chash;
        pp = cp;
        cp = cp.__next;
        while !cp.is_null() {
            chash = __constrain_hash(cp.__hash(), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*self.__bucket_list.index(chash)).is_null() {
                *self.__bucket_list.index(chash).m() = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                pp.m().__next = np.__next;
                np.m().__next = (*self.__bucket_list.index(chash)).__next;
                (*self.__bucket_list.index(chash)).m().__next = cp;
            }
            cp = pp.__next;
        }
    }

    pub unsafe fn __construct_node_hash<_Args0: Copy, U: Copy, const N: bool>(
        &self,
        __hash: usize,
        __args: U,
    ) -> unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>
    where
        unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>: rt::Destroy,
        Ptr<T>: ConstructAtChunkSourceChunk<U, _Args0, 0, 0, N>,
    {
        let na = self.__node_alloc_mut();
        let mut h =
            <unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>>::with_ptr_move(
                allocator_traits::<allocator<__hash_node<_Tp, T>>>::allocate(na, 1),
                __hash_node_destructor::new(na, false),
            );
        let _h = rt::guard(h.p());
        __construct_at_with_3_args::<_, _, _, _, allocator<__hash_node<_Tp, T>>, _Args0, _, N>(
            h.deref(),
            /* hash = */ __hash,
            *na,
            __args,
        );
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn __construct_node_hash_2<_Args0: Copy, U: Copy>(
        &self,
        __hash: usize,
        __args: U,
    ) -> unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>
    where
        unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>: rt::Destroy,
        Ptr<__hash_node<_Tp, T>>: ConstructAtFn<
                usize,
                allocator<__hash_node<_Tp, T>>,
                U,
                Ptr<usize>,
                Ptr<allocator<__hash_node<_Tp, T>>>,
                _Args0,
            >,
    {
        let na: Ptr<allocator<__hash_node<_Tp, T>>> = self.__node_alloc_mut();
        let mut h: unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>> =
            <unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>>::with_ptr_move(
                allocator_traits::allocate_2(na, 1),
                __hash_node_destructor::new(na, false),
            );
        let _h = rt::guard(h.p());
        __construct_at_with_3_args_2::<
            __hash_node<_Tp, T>,
            Ptr<usize>,
            Ptr<allocator<__hash_node<_Tp, T>>>,
            _Args0,
            usize,
            allocator<__hash_node<_Tp, T>>,
            U,
        >(h.deref(), /* hash = */ __hash, *na, __args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn erase(
        &self,
        __p: __hash_const_iterator<Ptr<__hash_node<_Tp, T>>>,
    ) -> __hash_iterator<Ptr<__hash_node<_Tp, T>>>
    where
        unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>: rt::Destroy,
    {
        let np = __p.__node;
        rt::check!(ne_hash_const_iterator(__p, __hash_const_iterator::from___hash_node(self.end_mut())), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:1869: libc++ Hardening assertion __p != end() failed: unordered container::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr() as *mut i8));
        let r = __hash_iterator::with_node(np);
        r.inc();
        Ptr::to(&mut rt::scoped(self.remove(__p)).0);
        r
    }

    pub unsafe fn __erase_unique<_Key: Copy>(&self, __k: Ptr<_Key>) -> usize
    where
        unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>: rt::Destroy,
        Self: Find<_Key, _Tp, T>,
    {
        let i = <Self as Find<_Key, _Tp, T>>::find(self, __k);
        if eq(i, self.end_mut()) {
            return 0;
        }
        self.erase(__hash_const_iterator::from___hash_node(i));
        1
    }

    pub unsafe fn remove(
        &self,
        __p: __hash_const_iterator<Ptr<__hash_node<_Tp, T>>>,
    ) -> unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>> {
        // current node
        let cn = __p.__node;
        let bc = self.bucket_count();
        let chash = __constrain_hash_2(cn.__hash(), bc);
        // find previous node
        let mut pn = *self.__bucket_list.index(chash);
        while pn.__next != cn {
            pn = pn.__next;
        }
        // Fix up __bucket_list_
        // if __pn is not in same bucket (before begin is not in same bucket) &&
        //    if __cn->__next_ is not in same bucket (nullptr is not in same bucket)
        if pn == self.__first_node.__ptr() || __constrain_hash_2(pn.__hash(), bc) != chash {
            if cn.__next.is_null() || __constrain_hash_2(cn.__next.__hash(), bc) != chash {
                *self.__bucket_list.index(chash).m() = Ptr::null();
            }
        }
        // if __cn->__next_ is not in same bucket (nullptr is in same bucket)
        if !cn.__next.is_null() {
            let nhash = __constrain_hash_2(cn.__next.__hash(), bc);
            if nhash != chash {
                *self.__bucket_list.index(nhash).m() = pn;
            }
        }
        // remove __cn
        pn.m().__next = cn.__next;
        cn.m().__next = Ptr::null();
        let p = self.size_mut();
        *p.m() = (*p).wrapping_sub(1);
        unique_ptr_2::with_ptr_move(cn.__upcast(), __hash_node_destructor::new(self.__node_alloc_mut(), true))
    }

    #[inline]
    pub unsafe fn __count_unique<_Key: Copy>(&self, __k: Ptr<_Key>) -> usize
    where
        Self: FindBasicBlock<_Key, _Tp, T>,
    {
        ne_hash_const_iterator(<Self as FindBasicBlock<_Key, _Tp, T>>::find(self, __k), self.end()) as usize
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Hash: Copy, _Equal: Copy, T: Copy> HashTableZoneAllocator<_Tp, _Hash, _Equal, T> {
    #[inline]
    pub unsafe fn size_mut(&self) -> Ptr<usize> { self.__size.p() }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.__size }

    #[inline]
    pub unsafe fn hash_function_mut(&self) -> Ptr<_Hash> { self.__bucket_list.p().cast() }

    #[inline]
    pub unsafe fn hash_function(&self) -> Ptr<_Hash> { self.__bucket_list.p().cast() }

    #[inline]
    pub unsafe fn max_load_factor_mut(&self) -> Ptr<f32> { self.__max_load_factor.p() }

    #[inline]
    pub unsafe fn key_eq_mut(&self) -> Ptr<_Equal> { self.__bucket_list.p().cast() }

    #[inline]
    pub unsafe fn key_eq(&self) -> Ptr<_Equal> { self.__bucket_list.p().cast() }

    #[inline]
    pub unsafe fn __node_alloc_mut(&self) -> Ptr<ZoneAllocator<__hash_node<_Tp, T>>> { self.__node_alloc.p() }

    #[inline]
    pub unsafe fn __node_alloc(&self) -> Ptr<ZoneAllocator<__hash_node<_Tp, T>>> { self.__node_alloc.p() }

    #[inline]
    pub unsafe fn __rehash_unique(&self, __n: usize) { self.__rehash(__n); }

    #[inline]
    pub unsafe fn bucket_count(&self) -> usize { self.__bucket_list.get_deleter().size() }

    pub unsafe fn new(__hf: Ptr<_Hash>, __eql: Ptr<_Equal>, __a: Ptr<ZoneAllocator<T>>) -> Self {
        Self {
            __bucket_list: UniquePtrArrayArray::<
                BucketListDeallocatorHashNodePtrHashNodeBasePtr<
                    ZoneAllocator<Ptr<__hash_node_base<Ptr<__hash_node<_Tp, T>>>>>,
                >,
                Ptr<__hash_node_base<Ptr<__hash_node<_Tp, T>>>>,
            >::with_ptrrtcvoid(
                Ptr::null(),
                Ptr::to(&mut BucketListDeallocatorHashNodePtrHashNodeBasePtr::new(
                    ZoneAllocator::<Ptr<__hash_node_base<Ptr<__hash_node<_Tp, T>>>>>::from_other(*__a),
                    0,
                )),
            ),
            __first_node: __hash_node_base::new(),
            __node_alloc: ZoneAllocator::from_other(*__a),
            __size: 0,
            __max_load_factor: 1.0,
            _of: PhantomData,
        }
    }

    pub unsafe fn destroy(&self) { self.__bucket_list.destroy_2(); }

    #[inline]
    pub unsafe fn begin_mut(&self) -> __hash_iterator<Ptr<__hash_node<_Tp, T>>> {
        __hash_iterator::with_node(self.__first_node.__next)
    }

    #[inline]
    pub unsafe fn end_mut(&self) -> __hash_iterator<Ptr<__hash_node<_Tp, T>>> {
        __hash_iterator::with_node(Ptr::null())
    }

    #[inline]
    pub unsafe fn begin(&self) -> __hash_const_iterator<Ptr<__hash_node<_Tp, T>>> {
        __hash_const_iterator::with_node(self.__first_node.__next)
    }

    #[inline]
    pub unsafe fn end(&self) -> __hash_const_iterator<Ptr<__hash_node<_Tp, T>>> {
        __hash_const_iterator::with_node(Ptr::null())
    }

    pub unsafe fn clear(&self) {
        if *self.size_mut() > 0 {
            self.m().__first_node.__next = Ptr::null();
            let bc = self.bucket_count();
            for __i in 0..bc {
                *self.__bucket_list.index(__i).m() = Ptr::null();
            }
            *self.size_mut().m() = 0;
        }
    }

    pub unsafe fn __node_insert_unique_perform(&self, __nd: Ptr<__hash_node<_Tp, T>>) {
        let bc = self.bucket_count();
        let chash = __constrain_hash_2(__nd.__hash(), bc);
        // insert_after __bucket_list_[__chash], or __first_node if bucket is null
        let mut pn = *self.__bucket_list.index(chash);
        if pn.is_null() {
            pn = self.__first_node.__ptr();
            __nd.m().__next = pn.__next;
            pn.m().__next = __nd.__ptr();
            // fix up __bucket_list_
            *self.__bucket_list.index(chash).m() = pn;
            if !__nd.__next.is_null() {
                *self.__bucket_list.index(__constrain_hash_2(__nd.__next.__hash(), bc)).m() = __nd.__ptr();
            }
        } else {
            __nd.m().__next = pn.__next;
            pn.m().__next = __nd.__ptr();
        }
        let p = self.size_mut();
        *p.m() = (*p).wrapping_add(1);
    }

    pub unsafe fn __rehash(&self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = self.bucket_count();
        if __n > bc {
            self.__do_rehash(__n);
        } else if __n < bc {
            __n = __n.max(if __is_hash_power2_2(bc) {
                __next_hash_pow2_2(rt::f32_to_usize(ceil_2(*self.size_mut() as f32 / *self.max_load_factor_mut())))
            } else {
                __next_prime(rt::f32_to_usize(ceil_2(*self.size_mut() as f32 / *self.max_load_factor_mut())))
            });
            if __n < bc {
                self.__do_rehash(__n);
            }
        }
    }

    pub unsafe fn __do_rehash(&self, __bucket_count: usize) {
        let ptr_alloc = self.__bucket_list.get_deleter_mut().__alloc_mut();
        self.__bucket_list.reset_with_ptr(if __bucket_count > 0 {
            allocator_traits::<ZoneAllocator<Ptr<__hash_node_base<Ptr<__hash_node<_Tp, T>>>>>>::allocate(
                ptr_alloc,
                __bucket_count,
            )
        } else {
            Ptr::null()
        });
        *self.__bucket_list.get_deleter_mut().size_mut().m() = __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *self.__bucket_list.index(__i).m() = Ptr::null();
        }
        let mut pp = self.__first_node.__ptr();
        let mut cp = pp.__next;
        if cp.is_null() {
            return;
        }
        let mut chash = __constrain_hash_2(cp.__hash(), __bucket_count);
        *self.__bucket_list.index(chash).m() = pp;
        let mut phash = chash;
        pp = cp;
        cp = cp.__next;
        while !cp.is_null() {
            chash = __constrain_hash_2(cp.__hash(), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*self.__bucket_list.index(chash)).is_null() {
                *self.__bucket_list.index(chash).m() = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                pp.m().__next = np.__next;
                np.m().__next = (*self.__bucket_list.index(chash)).__next;
                (*self.__bucket_list.index(chash)).m().__next = cp;
            }
            cp = pp.__next;
        }
    }

    pub unsafe fn __construct_node_hash<_Args0: Copy>(
        &self,
        __hash: usize,
        __args: Ptr<T>,
    ) -> unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, T>>>>
    where
        unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, T>>>>: rt::Destroy,
        Ptr<T>: ConstructAtChunkSourceChunk<T, _Args0, 0, 0, false>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, T>>>>>::with_ptr_move(allocator_traits::<ZoneAllocator<__hash_node<_Tp, T>>>::allocate(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(h.p());
        __construct_at_with_3_args::<_, _, _, _, ZoneAllocator<__hash_node<_Tp, T>>, _Args0, _, false>(
            h.deref(),
            /* hash = */ __hash,
            na,
            *__args,
        );
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn remove(
        &self,
        __p: __hash_const_iterator<Ptr<__hash_node<_Tp, T>>>,
    ) -> unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, T>>>> {
        // current node
        let cn = __p.__node;
        let bc = self.bucket_count();
        let chash = __constrain_hash_2(cn.__hash(), bc);
        // find previous node
        let mut pn = *self.__bucket_list.index(chash);
        while pn.__next != cn {
            pn = pn.__next;
        }
        // Fix up __bucket_list_
        // if __pn is not in same bucket (before begin is not in same bucket) &&
        //    if __cn->__next_ is not in same bucket (nullptr is not in same bucket)
        if pn == self.__first_node.__ptr() || __constrain_hash_2(pn.__hash(), bc) != chash {
            if cn.__next.is_null() || __constrain_hash_2(cn.__next.__hash(), bc) != chash {
                *self.__bucket_list.index(chash).m() = Ptr::null();
            }
        }
        // if __cn->__next_ is not in same bucket (nullptr is in same bucket)
        if !cn.__next.is_null() {
            let nhash = __constrain_hash_2(cn.__next.__hash(), bc);
            if nhash != chash {
                *self.__bucket_list.index(nhash).m() = pn;
            }
        }
        // remove __cn
        pn.m().__next = cn.__next;
        cn.m().__next = Ptr::null();
        let p = self.size_mut();
        *p.m() = (*p).wrapping_sub(1);
        unique_ptr_2::with_ptr_move(cn.__upcast(), __hash_node_destructor::new(self.__node_alloc_mut(), true))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyConstructClosure<_Tp, _Hash, _Equal, _Alloc, T = __hash_table<_Tp, _Hash, _Equal, _Tp>> {
    pub this_: Ptr<T>,
    pub _of: PhantomData<(_Tp, _Hash, _Equal, _Alloc)>,
}

impl<_Tp: Copy, _Hash: Copy, _Equal: Copy> __hash_table<_Tp, _Hash, _Equal> {
    #[inline]
    pub unsafe fn __emplace_unique<_Args0: Copy, T: Copy>(
        &self,
        __args: Ptr<_Tp>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<_Tp, _Tp>>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        HashTableEmplaceUniqueClosure<_Tp, _Hash, _Equal, allocator<_Tp>, _Args0, Self>: CallWithKey<_Tp>,
        Self: ConstructNode<T, _Tp, _Args0> + NodeInsertUnique<_Tp>,
    {
        __try_key_extraction_emplace_unique_closure_2::<
            _Tp,
            _Args0,
            _Hash,
            _Equal,
            allocator<_Tp>,
            __hash_table<_Tp, _Hash, _Equal>,
            T,
        >(
            HashTableEmplaceUniqueClosure::<
                _Tp,
                _Hash,
                _Equal,
                allocator<_Tp>,
                _Args0,
                __hash_table<_Tp, _Hash, _Equal>,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            move |__args2: T| -> pair<__hash_iterator<Ptr<__hash_node<_Tp, _Tp>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>,
                    h = <Self as ConstructNode<T, _Tp, _Args0>>::__construct_node(self, __args2)
                );
                let r = <Self as NodeInsertUnique<_Tp>>::__node_insert_unique(self, h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn new_2() -> Self {
        Self {
            __bucket_list: UniquePtrArrayArray::new(),
            __first_node: __hash_node_base::new(),
            __size: 0,
            __max_load_factor: 1.0,
            _of: PhantomData,
        }
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Hash: Copy, _Equal: Copy> HashTableZoneAllocator<_Tp, _Hash, _Equal, _Tp> {
    #[inline]
    pub unsafe fn __emplace_unique<_Args0: Copy>(
        &self,
        __args: Ptr<_Tp>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<_Tp, _Tp>>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        HashTableEmplaceUniqueClosure<_Tp, _Hash, _Equal, ZoneAllocator<_Tp>, _Args0, Self>: CallWithKey<_Tp>,
        Self: ConstructNodeOperation<_Tp, _Args0> + NodeInsertUniqueOperation<_Tp>,
    {
        __try_key_extraction_emplace_unique_closure_2::<
            _Tp,
            _Args0,
            _Hash,
            _Equal,
            ZoneAllocator<_Tp>,
            HashTableZoneAllocator<_Tp, _Hash, _Equal, _Tp>,
            Ptr<_Tp>,
        >(
            HashTableEmplaceUniqueClosure::<
                _Tp,
                _Hash,
                _Equal,
                ZoneAllocator<_Tp>,
                _Args0,
                HashTableZoneAllocator<_Tp, _Hash, _Equal, _Tp>,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            move |__args2: Ptr<_Tp>| -> pair<__hash_iterator<Ptr<__hash_node<_Tp, _Tp>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, _Tp>>>>,
                    h = <Self as ConstructNodeOperation<_Tp, _Args0>>::__construct_node(self, __args2)
                );
                let r = <Self as NodeInsertUniqueOperation<_Tp>>::__node_insert_unique(self, h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __count_unique(&self, __k: Ptr<_Tp>) -> usize
    where
        Self: FindOperation<_Tp>,
    {
        ne_hash_const_iterator(<Self as FindOperation<_Tp>>::find(self, __k), self.end()) as usize
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy>
    HashTableZoneAllocator<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, W>,
        __unordered_map_equal<T, pair<T, U>, W, V>,
        pair<T, U>,
    >
{
    #[inline]
    pub unsafe fn __emplace_unique_pair_2(
        &self,
        __args: Ptr<pair<T, U>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        HashTableEmplaceUniqueClosure<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, W>,
            __unordered_map_equal<T, pair<T, U>, W, V>,
            ZoneAllocator<pair<T, U>>,
            pair<T, U>,
            Self,
        >: CallWithKeyBlock<T, U>,
        Ptr<pair<T, U>>: ConstructAtChunkSourceChunk<Ptr<pair<T, U>>, pair<T, U>, 0, 0, false>,
        __unordered_map_hasher<T, pair<T, U>, V, W>: CallPair<T, U>,
        __unordered_map_equal<T, pair<T, U>, W, V>: CallBlockPair<T, U>,
    {
        __try_key_extraction_emplace_unique_closure_pair::<T, pair<T, U>, U, __unordered_map_hasher<T, pair<T, U>, V, W>, W, V, ZoneAllocator<pair<T, U>>, HashTableZoneAllocator<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, W>, __unordered_map_equal<T, pair<T, U>, W, V>, pair<T, U>>, Ptr<pair<T, U>>>(HashTableEmplaceUniqueClosure::<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, W>, __unordered_map_equal<T, pair<T, U>, W, V>, ZoneAllocator<pair<T, U>>, pair<T, U>, HashTableZoneAllocator<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, W>, __unordered_map_equal<T, pair<T, U>, W, V>, pair<T, U>>> { this_: self.p(), _of: PhantomData }, move |__args2: Ptr<pair<T, U>>| -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool> {
            rt::scoped!(unique_ptr_2<__hash_node<__hash_value_type<T, U>, pair<T, U>>, __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>, h = self.__construct_node_pair(__args2));
            let r = self.__node_insert_unique(h.get());
            if r.second {
                h.release();
            }
            r
        }, __args)
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair<X: Copy>(
        &self,
        __args: Ptr<pair<T, X>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, W>: CallBlock<T> + CallLoadOp<T, U>,
        __unordered_map_equal<T, pair<T, U>, W, V>: CallLoadOpWithLoadOp<T, U> + CallLoadOpWithLoadOpPair<T, U>,
        Self: ConstructNodeHashCompilationDependency<pair<T, X>, __hash_value_type<T, U>, pair<T, U>, pair<T, X>>,
        Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>: ConstructAt<
                Ptr<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                pair<T, X>,
                Ptr<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                pair<T, X>,
            >,
    {
        __try_key_extraction_emplace_unique_closure_pair_pair::<T, U, V, W, X>(HashTableEmplaceUniqueClosure::<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, W>, __unordered_map_equal<T, pair<T, U>, W, V>, ZoneAllocator<pair<T, U>>, pair<T, X>, HashTableZoneAllocator<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, W>, __unordered_map_equal<T, pair<T, U>, W, V>, pair<T, U>>> { this_: self.p(), _of: PhantomData }, move |__args2: Ptr<pair<T, X>>| -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool> {
            rt::scoped!(unique_ptr_2<__hash_node<__hash_value_type<T, U>, pair<T, U>>, __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>, h = self.__construct_node_pair_2::<X>(__args2));
            let r = self.__node_insert_unique_hash_value_type___hash_node_ptr(h.get());
            if r.second {
                h.release();
            }
            r
        }, __args)
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_3(
        &self,
        __args: Ptr<pair<T, U>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, W>: CallString<T> + CallPair<T, U>,
        __unordered_map_equal<T, pair<T, U>, W, V>: CallBlockPairBlock<T, U> + CallBlockPair<T, U>,
        Ptr<pair<T, U>>: ConstructAtChunkSourceChunk<Ptr<pair<T, U>>, pair<T, U>, 0, 0, false>,
    {
        __try_key_extraction_emplace_unique_closure_pair_pair_5(HashTableEmplaceUniqueClosure::<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, W>, __unordered_map_equal<T, pair<T, U>, W, V>, ZoneAllocator<pair<T, U>>, pair<T, U>, HashTableZoneAllocator<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, W>, __unordered_map_equal<T, pair<T, U>, W, V>, pair<T, U>>> { this_: self.p(), _of: PhantomData }, move |__args2: Ptr<pair<T, U>>| -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool> {
            rt::scoped!(unique_ptr_2<__hash_node<__hash_value_type<T, U>, pair<T, U>>, __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>, h = self.__construct_node_pair(__args2));
            let r = self.__node_insert_unique(h.get());
            if r.second {
                h.release();
            }
            r
        }, __args)
    }

    #[inline]
    pub unsafe fn __deallocate_node(&self, __nd: Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>) {
        __destroy_at_hash_node(__nd);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list(
        &self,
        mut __np: Ptr<__hash_node_base<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>,
    ) {
        while !__np.is_null() {
            let next = __np.__next;
            self.__deallocate_node(__np.__upcast());
            __np = next;
        }
    }

    pub unsafe fn destroy_2(&self) {
        self.__deallocate_node_list(self.__first_node.__next);
        self.__bucket_list.destroy_2();
    }

    /// Prepare the container for an insertion of the value __value with the hash
    /// __hash. This does a lookup into the container to see if __value is already
    /// present, and performs a rehash if necessary. Returns a pointer to the
    /// existing element if it exists, otherwise nullptr.
    ///
    /// Note that this function does forward exceptions if key_eq() throws, and never
    /// mutates __value or actually inserts into the map.
    pub unsafe fn __node_insert_unique_prepare_pair_ref(
        &self,
        __hash: usize,
        __value: Ptr<pair<T, U>>,
    ) -> Ptr<__hash_node_base<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>
    where
        __unordered_map_equal<T, pair<T, U>, W, V>: CallBlockPair<T, U>,
    {
        let bc = self.bucket_count();
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *self.__bucket_list.index(chash);
            if !ndptr.is_null() {
                ndptr = ndptr.__next;
                while !ndptr.is_null() && (ndptr.__hash() == __hash || __constrain_hash_2(ndptr.__hash(), bc) == chash)
                {
                    if ndptr.__hash() == __hash
                        && <__unordered_map_equal<T, pair<T, U>, W, V> as CallBlockPair<T, U>>::call(
                            &self.key_eq_mut(),
                            ndptr.__upcast().__get_value(),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = ndptr.__next;
                }
            }
        }
        if (*self.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.max_load_factor_mut() || bc == 0 {
            self.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                rt::f32_to_usize(ceil_2((*self.size_mut()).wrapping_add(1) as f32 / *self.max_load_factor_mut())),
            ));
        }
        Ptr::null()
    }

    pub unsafe fn __node_insert_unique_prepare(
        &self,
        __hash: usize,
        __value: Ptr<pair<T, U>>,
    ) -> Ptr<__hash_node_base<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>
    where
        __unordered_map_equal<T, pair<T, U>, W, V>: CallLoadOpWithLoadOpPair<T, U>,
    {
        let bc = self.bucket_count();
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *self.__bucket_list.index(chash);
            if !ndptr.is_null() {
                ndptr = ndptr.__next;
                while !ndptr.is_null() && (ndptr.__hash() == __hash || __constrain_hash_2(ndptr.__hash(), bc) == chash)
                {
                    if ndptr.__hash() == __hash
                        && <__unordered_map_equal<T, pair<T, U>, W, V> as CallLoadOpWithLoadOpPair<T, U>>::call(
                            &self.key_eq_mut(),
                            *ndptr.__upcast().__get_value(),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = ndptr.__next;
                }
            }
        }
        if (*self.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.max_load_factor_mut() || bc == 0 {
            self.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                rt::f32_to_usize(ceil_2((*self.size_mut()).wrapping_add(1) as f32 / *self.max_load_factor_mut())),
            ));
        }
        Ptr::null()
    }

    pub unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        __unordered_map_hasher<T, pair<T, U>, V, W>: CallPair<T, U>,
        __unordered_map_equal<T, pair<T, U>, W, V>: CallBlockPair<T, U>,
    {
        __nd.m().__hash = <__unordered_map_hasher<T, pair<T, U>, V, W> as CallPair<T, U>>::call(
            &self.hash_function_mut(),
            __nd.__get_value(),
        );
        let mut existing_node = self.__node_insert_unique_prepare_pair_ref(__nd.__hash(), __nd.__get_value());
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn __node_insert_unique_hash_value_type___hash_node_ptr(
        &self,
        __nd: Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        __unordered_map_hasher<T, pair<T, U>, V, W>: CallLoadOp<T, U>,
        __unordered_map_equal<T, pair<T, U>, W, V>: CallLoadOpWithLoadOpPair<T, U>,
    {
        __nd.m().__hash = <__unordered_map_hasher<T, pair<T, U>, V, W> as CallLoadOp<T, U>>::call(
            &self.hash_function_mut(),
            *__nd.__get_value(),
        );
        let mut existing_node = self.__node_insert_unique_prepare(__nd.__hash(), __nd.__get_value());
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn __construct_node_pair(
        &self,
        __args: Ptr<pair<T, U>>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        Ptr<pair<T, U>>: ConstructAtChunkSourceChunk<Ptr<pair<T, U>>, pair<T, U>, 0, 0, false>,
        __unordered_map_hasher<T, pair<T, U>, V, W>: CallPair<T, U>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node_2::<
            pair<T, U>,
            _,
            _,
            _,
            _,
            ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            false,
        >(h.deref(), /* hash = */ 0, na, __args);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = <__unordered_map_hasher<T, pair<T, U>, V, W> as CallPair<T, U>>::call(
            &self.hash_function_mut(),
            h.arrow().__get_value(),
        );
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_pair_2<X: Copy>(
        &self,
        __args: Ptr<pair<T, X>>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>: ConstructAt<
                Ptr<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                pair<T, X>,
                Ptr<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                pair<T, X>,
            >,
        __unordered_map_hasher<T, pair<T, U>, V, W>: CallLoadOp<T, U>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        <Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>> as ConstructAt<
            Ptr<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
            pair<T, X>,
            Ptr<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
            pair<T, X>,
        >>::__construct_at(h.deref(), /* hash = */ 0, na, *__args);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = <__unordered_map_hasher<T, pair<T, U>, V, W> as CallLoadOp<T, U>>::call(
            &self.hash_function_mut(),
            *h.arrow().__get_value(),
        );
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_usize<_Args0: Copy>(
        &self,
        __hash: usize,
        __args: Ptr<pair<T, U>>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        Ptr<pair<T, U>>: ConstructAtChunkSourceChunk<Ptr<pair<T, U>>, _Args0, 0, 0, false>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_with_3_args::<
            _,
            _,
            _,
            _,
            ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            _Args0,
            _,
            false,
        >(h.deref(), /* hash = */ __hash, na, __args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    HashTableZoneAllocator<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
        pair<T, U>,
    >
{
    #[inline]
    pub unsafe fn __emplace_unique_tuple(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>: CallBlock<T> + CallLoadOp<T, U>,
        equal_to<T>: operator::Call<T>,
        pair<T, U>: New<T, Ptr<T>>,
    {
        __try_key_extraction_tuple_2::<
            T,
            tuple_0,
            U,
            hash<T>,
            equal_to<T>,
            ZoneAllocator<pair<T, U>>,
            HashTableZoneAllocator<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
                pair<T, U>,
            >,
            Ptr<piecewise_construct_t>,
            Ptr<tuple_1<Ptr<T>>>,
            Ptr<tuple_0>,
        >(
            HashTableEmplaceUniqueClosureTuple::<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
                ZoneAllocator<pair<T, U>>,
                tuple_1<Ptr<T>>,
                tuple_0,
                HashTableZoneAllocator<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
                    pair<T, U>,
                >,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            move |__args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<T>>>,
                  __args2_3: Ptr<tuple_0>|
                  -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = self.__construct_node_tuple_2(__args2, __args2_2, __args2_3)
                );
                let r = self.__node_insert_unique_hash_value_type___hash_node_ptr(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_3<V: Copy, W: Copy>(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<V>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>: CallBlock<T> + CallLoadOp<T, U>,
        equal_to<T>: operator::Call<T>,
        pair<T, U>: iterator::New<T, V, Ptr<T>, Ptr<W>>,
    {
        __try_key_extraction_4(
            HashTableEmplaceUniqueClosure_2::<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
                ZoneAllocator<pair<T, U>>,
                Ptr<T>,
                Ptr<W>,
                HashTableZoneAllocator<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
                    pair<T, U>,
                >,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            move |__args2: Ptr<T>,
                  __args2_2: Ptr<V>|
                  -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = self.__construct_node::<V, W>(__args2, __args2_2)
                );
                let r = self.__node_insert_unique_hash_value_type___hash_node_ptr(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_2<_Args1: Copy>(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<U>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>: CallBlock<T> + CallPair<T, U>,
        equal_to<T>: operator::Call<T>,
        Self: ConstructNodeHashNode<T, U, U, Ptr<T>, _Args1> + ConstructNodeNode<T, U, Ptr<T>, _Args1>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>: CallBlockPair<T, U>,
    {
        __try_key_extraction_3::<
            T,
            Ptr<T>,
            _Args1,
            U,
            hash<T>,
            equal_to<T>,
            ZoneAllocator<pair<T, U>>,
            HashTableZoneAllocator<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
                pair<T, U>,
            >,
            Ptr<T>,
            Ptr<U>,
            U,
        >(
            HashTableEmplaceUniqueClosure_2::<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
                ZoneAllocator<pair<T, U>>,
                Ptr<T>,
                _Args1,
                HashTableZoneAllocator<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
                    pair<T, U>,
                >,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            move |__args2: Ptr<T>,
                  __args2_2: Ptr<U>|
                  -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = <Self as ConstructNodeNode<T, U, Ptr<T>, _Args1>>::__construct_node(self, __args2, __args2_2)
                );
                let r = self.__node_insert_unique(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_tuple_2(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        pair<T, U>: New<T, Ptr<T>>,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>: CallLoadOp<T, U>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_tuple_3::<
            tuple_0,
            T,
            U,
            Ptr<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
            tuple_0,
            ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
        >(h.deref(), /* hash = */ 0, na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = <__unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>> as CallLoadOp<T, U>>::call(
            &self.hash_function_mut(),
            *h.arrow().__get_value(),
        );
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node<V: Copy, W: Copy>(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<V>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        pair<T, U>: iterator::New<T, V, Ptr<T>, Ptr<W>>,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>: CallLoadOp<T, U>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node::<
            Ptr<T>,
            Ptr<W>,
            _,
            _,
            _,
            _,
            _,
            _,
            ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
        >(h.deref(), /* hash = */ 0, na, *__args, *__args_2);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = <__unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>> as CallLoadOp<T, U>>::call(
            &self.hash_function_mut(),
            *h.arrow().__get_value(),
        );
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_tuple(
        &self,
        __hash: usize,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        pair<T, U>: New<T, Ptr<T>>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_with_5_args::<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            usize,
            Ptr<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
            piecewise_construct_t,
            tuple_1<Ptr<T>>,
            tuple_0,
            ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            tuple_0,
        >(h.deref(), /* hash = */ __hash, na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_2<V: Copy, W: Copy>(
        &self,
        __hash: usize,
        __args: Ptr<T>,
        __args_2: Ptr<V>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        pair<T, U>: iterator::New<T, V, Ptr<T>, Ptr<W>>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_with_4_args::<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            usize,
            Ptr<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
            T,
            V,
            ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            Ptr<T>,
            Ptr<W>,
        >(h.deref(), /* hash = */ __hash, na, *__args, *__args_2);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    __hash_table<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, W>,
        __unordered_map_equal<T, pair<T, U>, W, V>,
        pair<T, U>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_tuple_tuple_2(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, W>: Call<T> + CallBasicBlock<T, U>,
        __unordered_map_equal<T, pair<T, U>, W, V>: CallLoadOpWithLoadOp<T, U> + CallLoadOpWithLoadOpPair<T, U>,
        Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>: ConstructAtLoadOp<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                tuple_1<Ptr<T>>,
                tuple_0,
                Ptr<usize>,
                Ptr<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                Ptr<piecewise_construct_t>,
                tuple_1<Ptr<T>>,
                tuple_0,
                (),
                (),
            >,
        pair<T, U>: New<T, Ptr<T>>,
    {
        __try_key_extraction_tuple_tuple_2::<T, U, V, W>(
            HashTableEmplaceUniqueClosureTuple::<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, W>,
                __unordered_map_equal<T, pair<T, U>, W, V>,
                allocator<pair<T, U>>,
                tuple_1<Ptr<T>>,
                tuple_0,
                __hash_table<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, V, W>,
                    __unordered_map_equal<T, pair<T, U>, W, V>,
                    pair<T, U>,
                >,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1<Ptr<T>>,
                  __args2_3: tuple_0|
                  -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = self.__construct_node_tuple_tuple_3(__args2, __args2_2, __args2_3)
                );
                let r = self.__node_insert_unique_hash_value_type(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_3<_Args0: Copy, _Args1: Copy, X: Copy>(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<X>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, W>: Call<T> + CallBasicBlock<T, U>,
        __unordered_map_equal<T, pair<T, U>, W, V>: CallLoadOpWithLoadOp<T, U> + CallLoadOpWithLoadOpPair<T, U>,
        Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>: ConstructAtBasicBlock<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                T,
                X,
                Ptr<usize>,
                Ptr<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                _Args0,
                _Args1,
            >,
        pair<T, U>: iterator::New<T, X, _Args0, _Args1>,
    {
        __try_key_extraction_3::<
            T,
            _Args0,
            _Args1,
            U,
            V,
            W,
            allocator<pair<T, U>>,
            __hash_table<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, W>,
                __unordered_map_equal<T, pair<T, U>, W, V>,
                pair<T, U>,
            >,
            T,
            X,
            X,
        >(
            HashTableEmplaceUniqueClosure_2::<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, W>,
                __unordered_map_equal<T, pair<T, U>, W, V>,
                allocator<pair<T, U>>,
                _Args0,
                _Args1,
                __hash_table<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, V, W>,
                    __unordered_map_equal<T, pair<T, U>, W, V>,
                    pair<T, U>,
                >,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            move |__args2: T,
                  __args2_2: X|
                  -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = self.__construct_node::<_Args0, _Args1, T, X>(__args2, __args2_2)
                );
                let r = self.__node_insert_unique_hash_value_type(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list: UniquePtrArrayArray::new(),
            __first_node: __hash_node_base::new(),
            __size: 0,
            __max_load_factor: 0.0,
            _of: PhantomData,
        };
        _ = __unordered_map_hasher::<T, pair<T, U>, V, W>::new();
        this.__max_load_factor = 1.0;
        _ = __unordered_map_equal::<T, pair<T, U>, W, V>::new();
        this
    }

    pub unsafe fn __node_insert_unique_prepare(
        &self,
        __hash: usize,
        __value: Ptr<pair<T, U>>,
    ) -> Ptr<__hash_node_base<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>
    where
        __unordered_map_equal<T, pair<T, U>, W, V>: CallLoadOpWithLoadOpPair<T, U>,
    {
        let bc = self.bucket_count();
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *self.__bucket_list.index(chash);
            if !ndptr.is_null() {
                ndptr = ndptr.__next;
                while !ndptr.is_null() && (ndptr.__hash() == __hash || __constrain_hash_2(ndptr.__hash(), bc) == chash)
                {
                    if ndptr.__hash() == __hash
                        && <__unordered_map_equal<T, pair<T, U>, W, V> as CallLoadOpWithLoadOpPair<T, U>>::call(
                            &self.key_eq_mut(),
                            *ndptr.__upcast().__get_value(),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = ndptr.__next;
                }
            }
        }
        if (*self.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.max_load_factor_mut() || bc == 0 {
            self.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                rt::f32_to_usize(ceil_2((*self.size_mut()).wrapping_add(1) as f32 / *self.max_load_factor_mut())),
            ));
        }
        Ptr::null()
    }

    pub unsafe fn __node_insert_unique_prepare_pair(
        &self,
        __hash: usize,
        __value: Ptr<pair<T, U>>,
    ) -> Ptr<__hash_node_base<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>
    where
        __unordered_map_equal<T, pair<T, U>, W, V>: CallBlockPair<T, U>,
    {
        let bc = self.bucket_count();
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *self.__bucket_list.index(chash);
            if !ndptr.is_null() {
                ndptr = ndptr.__next;
                while !ndptr.is_null() && (ndptr.__hash() == __hash || __constrain_hash_2(ndptr.__hash(), bc) == chash)
                {
                    if ndptr.__hash() == __hash
                        && <__unordered_map_equal<T, pair<T, U>, W, V> as CallBlockPair<T, U>>::call(
                            &self.key_eq_mut(),
                            ndptr.__upcast().__get_value(),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = ndptr.__next;
                }
            }
        }
        if (*self.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.max_load_factor_mut() || bc == 0 {
            self.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                rt::f32_to_usize(ceil_2((*self.size_mut()).wrapping_add(1) as f32 / *self.max_load_factor_mut())),
            ));
        }
        Ptr::null()
    }

    pub unsafe fn __node_insert_unique_hash_value_type(
        &self,
        __nd: Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        __unordered_map_hasher<T, pair<T, U>, V, W>: CallBasicBlock<T, U>,
        __unordered_map_equal<T, pair<T, U>, W, V>: CallLoadOpWithLoadOpPair<T, U>,
    {
        __nd.m().__hash = <__unordered_map_hasher<T, pair<T, U>, V, W> as CallBasicBlock<T, U>>::call(
            &self.hash_function_mut(),
            *__nd.__get_value(),
        );
        let mut existing_node = self.__node_insert_unique_prepare(__nd.__hash(), __nd.__get_value());
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        __unordered_map_hasher<T, pair<T, U>, V, W>: CallPair<T, U>,
        __unordered_map_equal<T, pair<T, U>, W, V>: CallBlockPair<T, U>,
    {
        __nd.m().__hash = <__unordered_map_hasher<T, pair<T, U>, V, W> as CallPair<T, U>>::call(
            &self.hash_function_mut(),
            __nd.__get_value(),
        );
        let mut existing_node = self.__node_insert_unique_prepare_pair(__nd.__hash(), __nd.__get_value());
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_tuple_tuple_3(
        &self,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<T>>,
        __args_3: tuple_0,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        pair<T, U>: New<T, Ptr<T>>,
        __unordered_map_hasher<T, pair<T, U>, V, W>: CallBasicBlock<T, U>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_tuple_3::<
            tuple_0,
            T,
            U,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            tuple_0,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
        >(h.deref(), /* hash = */ 0, *na, __args, __args_2, __args_3);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = <__unordered_map_hasher<T, pair<T, U>, V, W> as CallBasicBlock<T, U>>::call(
            &self.hash_function_mut(),
            *h.arrow().__get_value(),
        );
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node<_Args0: Copy, _Args1: Copy, X: Copy, Y: Copy>(
        &self,
        __args: X,
        __args_2: Y,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        pair<T, U>: iterator::New<X, Y, _Args0, _Args1>,
        __unordered_map_hasher<T, pair<T, U>, V, W>: CallBasicBlock<T, U>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node::<
            _Args0,
            _Args1,
            _,
            _,
            _,
            _,
            _,
            _,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
        >(h.deref(), /* hash = */ 0, *na, __args, __args_2);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = <__unordered_map_hasher<T, pair<T, U>, V, W> as CallBasicBlock<T, U>>::call(
            &self.hash_function_mut(),
            *h.arrow().__get_value(),
        );
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_tuple_tuple(
        &self,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<T>>,
        __args_3: tuple_0,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        pair<T, U>: New<T, Ptr<T>>,
        __unordered_map_hasher<T, pair<T, U>, V, W>: CallPair<T, U>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_tuple_3::<
            tuple_0,
            T,
            U,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            tuple_0,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
        >(h.deref(), /* hash = */ 0, *na, __args, __args_2, __args_3);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = <__unordered_map_hasher<T, pair<T, U>, V, W> as CallPair<T, U>>::call(
            &self.hash_function_mut(),
            h.arrow().__get_value(),
        );
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_hash_piecewise_construct_t_tuple_2<_Args2: Copy>(
        &self,
        __hash: usize,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<T>>,
        __args_3: _Args2,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>: ConstructAtLoadOp<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                tuple_1<Ptr<T>>,
                _Args2,
                Ptr<usize>,
                Ptr<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                Ptr<piecewise_construct_t>,
                tuple_1<Ptr<T>>,
                _Args2,
                (),
                (),
            >,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        <Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>> as ConstructAtLoadOp<
            usize,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            piecewise_construct_t,
            tuple_1<Ptr<T>>,
            _Args2,
            Ptr<usize>,
            Ptr<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
            Ptr<piecewise_construct_t>,
            tuple_1<Ptr<T>>,
            _Args2,
            (),
            (),
        >>::__construct_at(h.deref(), /* hash = */ __hash, *na, __args, __args_2, __args_3);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_hash_3<_Args0: Copy, _Args1: Copy, X: Copy, Y: Copy>(
        &self,
        __hash: usize,
        __args: X,
        __args_2: Y,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>: ConstructAtBasicBlock<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                X,
                Y,
                Ptr<usize>,
                Ptr<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                _Args0,
                _Args1,
            >,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        <Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>> as ConstructAtBasicBlock<
            usize,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            X,
            Y,
            Ptr<usize>,
            Ptr<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
            _Args0,
            _Args1,
        >>::__construct_at(h.deref(), /* hash = */ __hash, *na, __args, __args_2);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl<T: Copy, U: Copy, V: Copy>
    __hash_table<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
        pair<T, U>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_tuple_tuple(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            allocator<pair<T, U>>,
            tuple_1<Ptr<T>>,
            tuple_0,
            Self,
        >: TryKeyExtractionPiecewiseConstructT<
                Ptr<piecewise_construct_t>,
                Ptr<tuple_1<Ptr<T>>>,
                Ptr<tuple_0>,
                T,
                U,
                tuple_0,
            >,
        pair<T, U>: New<T, Ptr<T>>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: CallPair<T, U>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>: CallBlockPair<T, U>,
    {
        <HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            allocator<pair<T, U>>,
            tuple_1<Ptr<T>>,
            tuple_0,
            Self,
        > as TryKeyExtractionPiecewiseConstructT<
            Ptr<piecewise_construct_t>,
            Ptr<tuple_1<Ptr<T>>>,
            Ptr<tuple_0>,
            T,
            U,
            tuple_0,
        >>::__try_key_extraction(
            HashTableEmplaceUniqueClosureTuple::<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                allocator<pair<T, U>>,
                tuple_1<Ptr<T>>,
                tuple_0,
                __hash_table<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                    pair<T, U>,
                >,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            move |__args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<T>>>,
                  __args2_3: Ptr<tuple_0>|
                  -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = self.__construct_node_tuple_tuple_2(__args2, __args2_2, __args2_3)
                );
                let r = self.__node_insert_unique(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_tuple_tuple_3(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            allocator<pair<T, U>>,
            tuple_1<Ptr<T>>,
            tuple_0,
            Self,
        >: CallWithKeyString<T, U>,
    {
        __try_key_extraction_piecewise_construct_t::<
            T,
            HashTableEmplaceUniqueClosureTuple<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                allocator<pair<T, U>>,
                tuple_1<Ptr<T>>,
                tuple_0,
                __hash_table<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                    pair<T, U>,
                >,
            >,
            HashTableEmplaceUniqueClosureTupleTuple<
                __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                T,
                U,
            >,
            __hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >(
            HashTableEmplaceUniqueClosureTuple::<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                allocator<pair<T, U>>,
                tuple_1<Ptr<T>>,
                tuple_0,
                __hash_table<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                    pair<T, U>,
                >,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            HashTableEmplaceUniqueClosureTupleTuple::<
                __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                T,
                U,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_tuple_tuple_6(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: Call<T> + CallBasicBlock<T, U>,
        equal_to<T>: operator::Call<T>,
        Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>: ConstructAtLoadOp<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                tuple_1<Ptr<T>>,
                tuple_0,
                Ptr<usize>,
                Ptr<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                Ptr<piecewise_construct_t>,
                tuple_1<Ptr<T>>,
                tuple_0,
                (),
                (),
            >,
        pair<T, U>: New<T, Ptr<T>>,
    {
        __try_key_extraction_tuple_tuple_3::<T, U, V>(
            HashTableEmplaceUniqueClosureTuple::<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                allocator<pair<T, U>>,
                tuple_1<Ptr<T>>,
                tuple_0,
                __hash_table<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                    pair<T, U>,
                >,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            move |__args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<T>>>,
                  __args2_3: Ptr<tuple_0>|
                  -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = self.__construct_node_tuple_tuple_4(__args2, __args2_2, __args2_3)
                );
                let r = self.__node_insert_unique_hash_value_type(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_pair_2<const N: bool>(
        &self,
        __args: Ptr<pair<T, U>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: Call<T> + CallPair<T, U>,
        equal_to<T>: operator::Call<T>,
        Ptr<pair<T, U>>: ConstructAtChunkSourceChunk<Ptr<pair<T, U>>, pair<T, U>, 0, 0, N>,
        Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>: ConstructAt<
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                Ptr<pair<T, U>>,
                Ptr<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                pair<T, U>,
            >,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>: CallBlockPair<T, U>,
    {
        __try_key_extraction_emplace_unique_closure_pair_pair_2::<_, _, _, N>(HashTableEmplaceUniqueClosure::<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>, __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>, allocator<pair<T, U>>, pair<T, U>, __hash_table<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>, __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>, pair<T, U>>> { this_: self.p(), _of: PhantomData }, move |__args2: Ptr<pair<T, U>>| -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool> {
            rt::scoped!(unique_ptr_2<__hash_node<__hash_value_type<T, U>, pair<T, U>>, __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>, h = self.__construct_node_pair::<T>(__args2));
            let r = self.__node_insert_unique(h.get());
            if r.second {
                h.release();
            }
            r
        }, __args)
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair<_Args0: Copy>(
        &self,
        __args: Ptr<pair<T, U>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: Call<T> + CallBasicBlock<T, U>,
        equal_to<T>: operator::Call<T>,
        Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>: ConstructAt<
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                pair<T, U>,
                Ptr<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                _Args0,
            >,
    {
        __try_key_extraction_emplace_unique_closure_pair::<_, _, _, _, _, _, _, _, pair<T, U>>(HashTableEmplaceUniqueClosure::<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>, __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>, allocator<pair<T, U>>, _Args0, __hash_table<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>, __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>, pair<T, U>>> { this_: self.p(), _of: PhantomData }, move |__args2: pair<T, U>| -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool> {
            rt::scoped!(unique_ptr_2<__hash_node<__hash_value_type<T, U>, pair<T, U>>, __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>, h = self.__construct_node_3::<_Args0, pair<T, U>>(__args2));
            let r = self.__node_insert_unique_hash_value_type(h.get());
            if r.second {
                h.release();
            }
            r
        }, __args)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_pair_3(
        &self,
        __args: Ptr<pair<T, U>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: Call<T> + CallBasicBlock<T, U>,
        equal_to<T>: operator::Call<T>,
    {
        __try_key_extraction_emplace_unique_closure_pair_pair_3(HashTableEmplaceUniqueClosure::<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>, __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>, allocator<pair<T, U>>, pair<T, U>, __hash_table<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>, __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>, pair<T, U>>> { this_: self.p(), _of: PhantomData }, move |__args2: pair<T, U>| -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool> {
            rt::scoped!(unique_ptr_2<__hash_node<__hash_value_type<T, U>, pair<T, U>>, __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>, h = self.__construct_node_pair_2(__args2));
            let r = self.__node_insert_unique_hash_value_type(h.get());
            if r.second {
                h.release();
            }
            r
        }, __args)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_tuple_tuple_4(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            allocator<pair<T, U>>,
            tuple_1<Ptr<T>>,
            tuple_0,
            Self,
        >: TryKeyExtractionPiecewiseConstructT<
                Ptr<piecewise_construct_t>,
                Ptr<tuple_1<Ptr<T>>>,
                Ptr<tuple_0>,
                T,
                U,
                tuple_0,
            >,
        pair<T, U>: utility::Construct<T, Ptr<T>>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: CallPair<T, U>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>: CallBlockPair<T, U>,
    {
        <HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            allocator<pair<T, U>>,
            tuple_1<Ptr<T>>,
            tuple_0,
            Self,
        > as TryKeyExtractionPiecewiseConstructT<
            Ptr<piecewise_construct_t>,
            Ptr<tuple_1<Ptr<T>>>,
            Ptr<tuple_0>,
            T,
            U,
            tuple_0,
        >>::__try_key_extraction(
            HashTableEmplaceUniqueClosureTuple::<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                allocator<pair<T, U>>,
                tuple_1<Ptr<T>>,
                tuple_0,
                __hash_table<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                    pair<T, U>,
                >,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            move |__args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<T>>>,
                  __args2_3: Ptr<tuple_0>|
                  -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = self.__construct_node_tuple_tuple_5(__args2, __args2_2, __args2_3)
                );
                let r = self.__node_insert_unique(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_pair_4(
        &self,
        __args: Ptr<pair<T, U>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: Call<T> + CallBasicBlock<T, U>,
        equal_to<T>: operator::Call<T>,
        U: NewWithZone<Ptr<U>, false, (), (), (), false>,
        Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>: ConstructAt<
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                Ptr<pair<T, U>>,
                Ptr<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                pair<T, U>,
            >,
    {
        __try_key_extraction_emplace_unique_closure_pair_pair_4(HashTableEmplaceUniqueClosure::<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>, __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>, allocator<pair<T, U>>, pair<T, U>, __hash_table<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>, __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>, pair<T, U>>> { this_: self.p(), _of: PhantomData }, move |__args2: Ptr<pair<T, U>>| -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool> {
            rt::scoped!(unique_ptr_2<__hash_node<__hash_value_type<T, U>, pair<T, U>>, __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>, h = self.__construct_node_3::<pair<T, U>, Ptr<pair<T, U>>>(__args2));
            let r = self.__node_insert_unique_hash_value_type(h.get());
            if r.second {
                h.release();
            }
            r
        }, __args)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_tuple_tuple_5(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: CallBlock<Ptr<T>> + CallPair<T, U>,
        equal_to<T>: operator::Call<T>,
        Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>: ConstructAtLoadOp<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                tuple_1<Ptr<T>>,
                tuple_0,
                Ptr<usize>,
                Ptr<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                Ptr<piecewise_construct_t>,
                tuple_1<Ptr<T>>,
                tuple_0,
                (),
                (),
            >,
        pair<T, U>: New<T, Ptr<T>>,
    {
        __try_key_extraction_tuple_3::<T, tuple_0, U, V>(
            HashTableEmplaceUniqueClosureTuple::<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                allocator<pair<T, U>>,
                tuple_1<Ptr<T>>,
                tuple_0,
                __hash_table<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                    pair<T, U>,
                >,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1<Ptr<T>>,
                  __args2_3: tuple_0|
                  -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = self.__construct_node_tuple_tuple(__args2, __args2_2, __args2_3)
                );
                let r = self.__node_insert_unique_hash_value_type_2(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_move<_Args1: Copy, W: Copy>(
        &self,
        __args: Ptr<W>,
        __args_2: Ptr<_Args1>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        pair<T, U>: iterator::New<W, Ptr<_Args1>, Ptr<W>, _Args1>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: CallPair<T, U>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>: CallBlockPair<T, U>,
    {
        __try_key_extraction_2::<T, _, _, _, _, _, _, _, _, _>(
            HashTableEmplaceUniqueClosure_2::<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                allocator<pair<T, U>>,
                Ptr<W>,
                _Args1,
                __hash_table<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                    pair<T, U>,
                >,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            move |__args2: Ptr<W>,
                  __args2_2: Ptr<_Args1>|
                  -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = self.__construct_node_move::<_Args1, W>(__args2, __args2_2)
                );
                let r = self.__node_insert_unique(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
            __args_2,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_2<_Args0: Copy, _Args1: Copy, W: Copy, X: Copy>(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<U>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        HashTableEmplaceUniqueClosure_2<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            allocator<pair<T, U>>,
            _Args0,
            _Args1,
            Self,
        >: TryKeyExtraction<W, X, T, U>,
        pair<T, U>: iterator::New<W, X, _Args0, _Args1>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: CallPair<T, U>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>: CallBlockPair<T, U>,
    {
        <HashTableEmplaceUniqueClosure_2<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            allocator<pair<T, U>>,
            _Args0,
            _Args1,
            Self,
        > as TryKeyExtraction<W, X, T, U>>::__try_key_extraction(
            HashTableEmplaceUniqueClosure_2::<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                allocator<pair<T, U>>,
                _Args0,
                _Args1,
                __hash_table<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                    pair<T, U>,
                >,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            move |__args2: W,
                  __args2_2: X|
                  -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = self.__construct_node_2::<_Args0, _Args1, W, X>(__args2, __args2_2)
                );
                let r = self.__node_insert_unique(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
            __args_2,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_tuple_move_tuple<_Args2: Copy>(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<_Args2>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: Call<T> + CallPair<T, U>,
        equal_to<T>: operator::Call<T>,
        Self: ConstructNodeHashPiecewiseConstructT<T, _Args2, U, tuple_1<Ptr<T>>>,
        pair<T, U>: NewWith3Values<piecewise_construct_t, tuple_1<Ptr<T>>, _Args2>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>: CallBlockPair<T, U>,
    {
        __try_key_extraction_tuple_2::<
            T,
            _Args2,
            U,
            V,
            equal_to<T>,
            allocator<pair<T, U>>,
            __hash_table<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                pair<T, U>,
            >,
            Ptr<piecewise_construct_t>,
            Ptr<tuple_1<Ptr<T>>>,
            Ptr<_Args2>,
        >(
            HashTableEmplaceUniqueClosureTuple::<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                allocator<pair<T, U>>,
                tuple_1<Ptr<T>>,
                _Args2,
                __hash_table<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                    pair<T, U>,
                >,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            move |__args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<T>>>,
                  __args2_3: Ptr<_Args2>|
                  -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = self.__construct_node_tuple_move_tuple::<_Args2>(__args2, __args2_2, __args2_3)
                );
                let r = self.__node_insert_unique(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __move_assign(&self, __u: Ptr<Self>, p2: false_type)
    where
        pair<T, U>: Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: AssignMove,
    {
        self.clear_2();
        self.__bucket_list.reset_with_ptr(__u.__bucket_list.release());
        *self.__bucket_list.get_deleter_mut().size_mut().m() = *__u.__bucket_list.get_deleter_mut().size_mut();
        *__u.__bucket_list.get_deleter_mut().size_mut().m() = 0;
        self.__move_assign_alloc(__u);
        *self.size_mut().m() = *__u.size_mut();
        <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as AssignMove>::assign_move(
            &self.hash_function_mut(),
            __u.hash_function_mut(),
        );
        *self.max_load_factor_mut().m() = *__u.max_load_factor_mut();
        self.key_eq_mut().assign_move(__u.key_eq_mut());
        self.m().__first_node.__next = __u.__first_node.__next;
        if *self.size_mut() > 0 {
            *self.__bucket_list.index(__constrain_hash_2(self.__first_node.__next.__hash(), self.bucket_count())).m() =
                self.__first_node.__ptr();
            __u.m().__first_node.__next = Ptr::null();
            *__u.size_mut().m() = 0;
        }
    }

    pub unsafe fn __node_insert_unique_hash_value_type_2(
        &self,
        __nd: Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: CallPair<T, U>,
        equal_to<T>: operator::Call<T>,
    {
        __nd.m().__hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as CallPair<T, U>>::call(
            &self.hash_function_mut(),
            __nd.__get_value(),
        );
        let mut existing_node = self.__node_insert_unique_prepare(__nd.__hash(), __nd.__get_value());
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_tuple_tuple_2(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        pair<T, U>: New<T, Ptr<T>>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: CallPair<T, U>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_tuple_3::<
            tuple_0,
            T,
            U,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            tuple_0,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
        >(h.deref(), /* hash = */ 0, *na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as CallPair<T, U>>::call(
            &self.hash_function_mut(),
            h.arrow().__get_value(),
        );
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_tuple_tuple_4(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        pair<T, U>: New<T, Ptr<T>>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: CallBasicBlock<T, U>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_tuple_3::<
            tuple_0,
            T,
            U,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            tuple_0,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
        >(h.deref(), /* hash = */ 0, *na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as CallBasicBlock<T, U>>::call(
            &self.hash_function_mut(),
            *h.arrow().__get_value(),
        );
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_pair<W: Copy>(
        &self,
        __args: Ptr<pair<W, U>>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>: ConstructAt<
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                Ptr<pair<W, U>>,
                Ptr<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                pair<W, U>,
            >,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: CallPair<T, U>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        <Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>> as ConstructAt<
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            Ptr<pair<W, U>>,
            Ptr<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
            pair<W, U>,
        >>::__construct_at(h.deref(), /* hash = */ 0, *na, __args);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as CallPair<T, U>>::call(
            &self.hash_function_mut(),
            h.arrow().__get_value(),
        );
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_3<_Args0: Copy, W: Copy>(
        &self,
        __args: W,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>: ConstructAt<
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                W,
                Ptr<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                _Args0,
            >,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: CallBasicBlock<T, U>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        <Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>> as ConstructAt<
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            W,
            Ptr<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
            _Args0,
        >>::__construct_at(h.deref(), /* hash = */ 0, *na, __args);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as CallBasicBlock<T, U>>::call(
            &self.hash_function_mut(),
            *h.arrow().__get_value(),
        );
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_pair_2(
        &self,
        __args: pair<T, U>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: CallBasicBlock<T, U>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_value_type_i32_ref::<_, _, _, _, allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>(
            h.deref(),
            /* hash = */ 0,
            *na,
            __args,
        );
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as CallBasicBlock<T, U>>::call(
            &self.hash_function_mut(),
            *h.arrow().__get_value(),
        );
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_tuple_tuple_5(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        pair<T, U>: utility::Construct<T, Ptr<T>>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: CallPair<T, U>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_tuple_tuple_i32(h.deref(), /* hash = */ 0, *na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as CallPair<T, U>>::call(
            &self.hash_function_mut(),
            h.arrow().__get_value(),
        );
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_move<_Args1: Copy, W: Copy>(
        &self,
        __args: Ptr<W>,
        __args_2: Ptr<_Args1>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        pair<T, U>: iterator::New<W, Ptr<_Args1>, Ptr<W>, _Args1>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: CallPair<T, U>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node::<
            Ptr<W>,
            _Args1,
            _,
            _,
            _,
            _,
            _,
            _,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
        >(h.deref(), /* hash = */ 0, *na, *__args, __args_2);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as CallPair<T, U>>::call(
            &self.hash_function_mut(),
            h.arrow().__get_value(),
        );
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_2<_Args0: Copy, _Args1: Copy, W: Copy, X: Copy>(
        &self,
        __args: W,
        __args_2: X,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        pair<T, U>: iterator::New<W, X, _Args0, _Args1>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: CallPair<T, U>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node::<
            _Args0,
            _Args1,
            _,
            _,
            _,
            _,
            _,
            _,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
        >(h.deref(), /* hash = */ 0, *na, __args, __args_2);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as CallPair<T, U>>::call(
            &self.hash_function_mut(),
            h.arrow().__get_value(),
        );
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_tuple_move_tuple<_Args2: Copy>(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<_Args2>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        pair<T, U>: NewWith3Values<piecewise_construct_t, tuple_1<Ptr<T>>, _Args2>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: CallPair<T, U>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_tuple_move_tuple_i32(h.deref(), /* hash = */ 0, *na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as CallPair<T, U>>::call(
            &self.hash_function_mut(),
            h.arrow().__get_value(),
        );
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_hash_piecewise_construct_t_tuple<_Args2: Copy>(
        &self,
        __hash: usize,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<_Args2>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>: ConstructAtLoadOp<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                tuple_1<Ptr<T>>,
                _Args2,
                Ptr<usize>,
                Ptr<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                Ptr<piecewise_construct_t>,
                tuple_1<Ptr<T>>,
                _Args2,
                (),
                (),
            >,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        <Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>> as ConstructAtLoadOp<
            usize,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            piecewise_construct_t,
            tuple_1<Ptr<T>>,
            _Args2,
            Ptr<usize>,
            Ptr<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
            Ptr<piecewise_construct_t>,
            tuple_1<Ptr<T>>,
            _Args2,
            (),
            (),
        >>::__construct_at(h.deref(), /* hash = */ __hash, *na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_hash_pair<W: Copy>(
        &self,
        __hash: usize,
        __args: W,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        pair<T, U>: NewWithI32<W>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_hash_value_type_usize_ref::<
            _,
            _,
            _,
            _,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
        >(h.deref(), /* hash = */ __hash, *na, __args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_hash_pair_2(
        &self,
        __hash: usize,
        __args: Ptr<pair<T, U>>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        U: NewWithZone<Ptr<U>, false, (), (), (), false>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_hash_value_type_usize_hash_value_type(h.deref(), /* hash = */ __hash, *na, __args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn __construct_node_hash_piecewise_construct_t_tuple_tuple(
        &self,
        __hash: usize,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>: ConstructAtInstantiationInfo<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                tuple_1<Ptr<T>>,
                tuple_0,
                Ptr<usize>,
                Ptr<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                Ptr<piecewise_construct_t>,
            >,
    {
        let na: Ptr<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>> = self.__node_alloc_mut();
        let mut h: unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        > = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(allocator_traits::allocate_2(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(h.p());
        __construct_at_ref::<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            Ptr<usize>,
            Ptr<piecewise_construct_t>,
            tuple_1<Ptr<T>>,
            tuple_0,
            usize,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            piecewise_construct_t,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
        >(h.deref(), /* hash = */ __hash, *na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl<T: Copy, _Args1: Copy, U: Copy>
    __hash_table<
        __hash_value_type<T, _Args1>,
        __unordered_map_hasher<T, pair<T, _Args1>, U, equal_to<T>>,
        __unordered_map_equal<T, pair<T, _Args1>, equal_to<T>, U>,
        pair<T, _Args1>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_ref(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<_Args1>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, _Args1>, U, equal_to<T>>: Call<T> + CallPair<T, _Args1>,
        equal_to<T>: operator::Call<T>,
        Self: ConstructNodeHashWasmCode<T, _Args1, _Args1, Ptr<T>, _Args1>,
        pair<T, _Args1>: ConstructWithU1<T, _Args1, Ptr<T>, _Args1>,
        __unordered_map_equal<T, pair<T, _Args1>, equal_to<T>, U>: CallBlockPair<T, _Args1>,
    {
        __try_key_extraction_ref::<T, _Args1, _Args1, U, equal_to<T>, _Args1>(HashTableEmplaceUniqueClosure_2::<__hash_value_type<T, _Args1>, __unordered_map_hasher<T, pair<T, _Args1>, U, equal_to<T>>, __unordered_map_equal<T, pair<T, _Args1>, equal_to<T>, U>, allocator<pair<T, _Args1>>, Ptr<T>, _Args1, __hash_table<__hash_value_type<T, _Args1>, __unordered_map_hasher<T, pair<T, _Args1>, U, equal_to<T>>, __unordered_map_equal<T, pair<T, _Args1>, equal_to<T>, U>, pair<T, _Args1>>> { this_: self.p(), _of: PhantomData }, move |__args2: Ptr<T>, __args2_2: Ptr<_Args1>| -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>>, bool> {
            rt::scoped!(unique_ptr_2<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>, __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>>>, h = self.__construct_node_ref(__args2, __args2_2));
            let r = self.__node_insert_unique(h.get());
            if r.second {
                h.release();
            }
            r
        }, __args, __args_2)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_ref_2(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<_Args1>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, _Args1>, U, equal_to<T>>: Call<T> + CallPair<T, _Args1>,
        equal_to<T>: operator::Call<T>,
        Self: ConstructNodeHashWasmCode<T, _Args1, _Args1, Ptr<T>, _Args1>,
        pair<T, _Args1>: iterator::New<T, Ptr<_Args1>, Ptr<T>, _Args1>,
        __unordered_map_equal<T, pair<T, _Args1>, equal_to<T>, U>: CallBlockPair<T, _Args1>,
    {
        __try_key_extraction_ref::<T, _Args1, _Args1, U, equal_to<T>, _Args1>(HashTableEmplaceUniqueClosure_2::<__hash_value_type<T, _Args1>, __unordered_map_hasher<T, pair<T, _Args1>, U, equal_to<T>>, __unordered_map_equal<T, pair<T, _Args1>, equal_to<T>, U>, allocator<pair<T, _Args1>>, Ptr<T>, _Args1, __hash_table<__hash_value_type<T, _Args1>, __unordered_map_hasher<T, pair<T, _Args1>, U, equal_to<T>>, __unordered_map_equal<T, pair<T, _Args1>, equal_to<T>, U>, pair<T, _Args1>>> { this_: self.p(), _of: PhantomData }, move |__args2: Ptr<T>, __args2_2: Ptr<_Args1>| -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>>, bool> {
            rt::scoped!(unique_ptr_2<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>, __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>>>, h = self.__construct_node_move::<_Args1, T>(__args2, __args2_2));
            let r = self.__node_insert_unique(h.get());
            if r.second {
                h.release();
            }
            r
        }, __args, __args_2)
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_ref(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<_Args1>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>>,
        >: rt::Destroy,
        pair<T, _Args1>: ConstructWithU1<T, _Args1, Ptr<T>, _Args1>,
        __unordered_map_hasher<T, pair<T, _Args1>, U, equal_to<T>>: CallPair<T, _Args1>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_value_type_i32::<
            _,
            _,
            _,
            allocator<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>,
        >(h.deref(), /* hash = */ 0, *na, *__args, __args_2);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash =
            <__unordered_map_hasher<T, pair<T, _Args1>, U, equal_to<T>> as CallPair<T, _Args1>>::call(
                &self.hash_function_mut(),
                h.arrow().__get_value(),
            );
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_hash_move<V: Copy>(
        &self,
        __hash: usize,
        __args: Ptr<T>,
        __args_2: Ptr<_Args1>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>>,
        >: rt::Destroy,
        Ptr<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>: ConstructAtBasicBlock<
                usize,
                allocator<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>,
                T,
                Ptr<_Args1>,
                Ptr<usize>,
                Ptr<allocator<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>>,
                Ptr<V>,
                _Args1,
            >,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        <Ptr<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>> as ConstructAtBasicBlock<
            usize,
            allocator<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>,
            T,
            Ptr<_Args1>,
            Ptr<usize>,
            Ptr<allocator<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>>,
            Ptr<V>,
            _Args1,
        >>::__construct_at(h.deref(), /* hash = */ __hash, *na, *__args, __args_2);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl<T: Copy, U: Copy, V: Copy>
    __hash_table<
        __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
        __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, unique_ptr<U, default_delete<U>>>, V, equal_to<Ptr<T>>>,
        __unordered_map_equal<Ptr<T>, pair<Ptr<T>, unique_ptr<U, default_delete<U>>>, equal_to<Ptr<T>>, V>,
        pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_unique_ptr<W: Copy>(
        &self,
        __args: Ptr<Ptr<T>>,
        __args_2: Ptr<unique_ptr<U, default_delete<U>>>,
    ) -> pair<
        __hash_iterator<
            Ptr<
                __hash_node<
                    __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                    pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __hash_node<
                __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                        pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
        __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, unique_ptr<U, default_delete<U>>>, V, equal_to<Ptr<T>>>:
            Call<Ptr<T>> + CallBasicBlock<Ptr<T>, unique_ptr<U, default_delete<U>>>,
    {
        __try_key_extraction_unique_ptr(
            HashTableEmplaceUniqueClosure_2::<
                __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, unique_ptr<U, default_delete<U>>>, V, equal_to<Ptr<T>>>,
                __unordered_map_equal<Ptr<T>, pair<Ptr<T>, unique_ptr<U, default_delete<U>>>, equal_to<Ptr<T>>, V>,
                allocator<pair<Ptr<T>, unique_ptr<U, default_delete<U>>>>,
                Ptr<W>,
                unique_ptr<U, default_delete<U>>,
                __hash_table<
                    __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                    __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, unique_ptr<U, default_delete<U>>>, V, equal_to<Ptr<T>>>,
                    __unordered_map_equal<Ptr<T>, pair<Ptr<T>, unique_ptr<U, default_delete<U>>>, equal_to<Ptr<T>>, V>,
                    pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                >,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            move |__args2: Ptr<Ptr<T>>,
                  __args2_2: Ptr<unique_ptr<U, default_delete<U>>>|
                  -> pair<
                __hash_iterator<
                    Ptr<
                        __hash_node<
                            __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                            pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                        >,
                    >,
                >,
                bool,
            > {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<
                            __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                            pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                        >,
                        __hash_node_destructor<
                            allocator<
                                __hash_node<
                                    __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                                    pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                                >,
                            >,
                        >,
                    >,
                    h = self.__construct_node_unique_ptr::<W>(__args2, __args2_2)
                );
                let r = self.__node_insert_unique_hash_value_type(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
            __args_2,
        )
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_unique_ptr<W: Copy>(
        &self,
        __args: Ptr<Ptr<T>>,
        __args_2: Ptr<unique_ptr<U, default_delete<U>>>,
    ) -> unique_ptr_2<
        __hash_node<
            __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
            pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                    pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >,
    >
    where
        unique_ptr_2<
            __hash_node<
                __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                        pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
        __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, unique_ptr<U, default_delete<U>>>, V, equal_to<Ptr<T>>>:
            CallBasicBlock<Ptr<T>, unique_ptr<U, default_delete<U>>>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<
                __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                        pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                    >,
                >,
            >,
        >>::with_ptr_move(
            allocator_traits::<
                allocator<
                    __hash_node<
                        __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                        pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                    >,
                >,
            >::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node::<
            Ptr<W>,
            unique_ptr<U, default_delete<U>>,
            _,
            _,
            _,
            _,
            _,
            _,
            allocator<
                __hash_node<
                    __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                    pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >(h.deref(), /* hash = */ 0, *na, *__args, __args_2);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = <__unordered_map_hasher<
            Ptr<T>,
            pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
            V,
            equal_to<Ptr<T>>,
        > as CallBasicBlock<Ptr<T>, unique_ptr<U, default_delete<U>>>>::call(
            &self.hash_function_mut(),
            *h.arrow().__get_value(),
        );
        core::mem::forget(_h);
        h
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    __hash_table<
        __hash_value_type<T, weak_ptr<U>>,
        __unordered_map_hasher<T, pair<T, weak_ptr<U>>, V, W>,
        __unordered_map_equal<T, pair<T, weak_ptr<U>>, W, V>,
        pair<T, weak_ptr<U>>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_shared_ptr(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<shared_ptr<U>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, weak_ptr<U>>, V, W>: Call<T> + CallPair<T, weak_ptr<U>>,
        __unordered_map_equal<T, pair<T, weak_ptr<U>>, W, V>:
            CallBlockPairBlock<T, weak_ptr<U>> + CallBlockPair<T, weak_ptr<U>>,
    {
        __try_key_extraction_ref(
            HashTableEmplaceUniqueClosure_2::<
                __hash_value_type<T, weak_ptr<U>>,
                __unordered_map_hasher<T, pair<T, weak_ptr<U>>, V, W>,
                __unordered_map_equal<T, pair<T, weak_ptr<U>>, W, V>,
                allocator<pair<T, weak_ptr<U>>>,
                Ptr<T>,
                Ptr<shared_ptr<U>>,
                __hash_table<
                    __hash_value_type<T, weak_ptr<U>>,
                    __unordered_map_hasher<T, pair<T, weak_ptr<U>>, V, W>,
                    __unordered_map_equal<T, pair<T, weak_ptr<U>>, W, V>,
                    pair<T, weak_ptr<U>>,
                >,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            move |__args2: Ptr<T>,
                  __args2_2: Ptr<shared_ptr<U>>|
                  -> pair<
                __hash_iterator<Ptr<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>,
                bool,
            > {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
                        __hash_node_destructor<
                            allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>,
                        >,
                    >,
                    h = self.__construct_node_shared_ptr(__args2, __args2_2)
                );
                let r = self.__node_insert_unique(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
            __args_2,
        )
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_shared_ptr(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<shared_ptr<U>>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, weak_ptr<U>>, V, W>: CallPair<T, weak_ptr<U>>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>, __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>>>::with_ptr_move(allocator_traits::<allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>::allocate(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node::<
            Ptr<T>,
            Ptr<shared_ptr<U>>,
            _,
            _,
            _,
            _,
            _,
            _,
            allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>,
        >(h.deref(), /* hash = */ 0, *na, *__args, *__args_2);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash =
            <__unordered_map_hasher<T, pair<T, weak_ptr<U>>, V, W> as CallPair<T, weak_ptr<U>>>::call(
                &self.hash_function_mut(),
                h.arrow().__get_value(),
            );
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_hash_shared_ptr(
        &self,
        __hash: usize,
        __args: Ptr<T>,
        __args_2: Ptr<shared_ptr<U>>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>,
        >: rt::Destroy,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>, __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>>>::with_ptr_move(allocator_traits::<allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>::allocate(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(h.p());
        __construct_at_with_4_args::<
            __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
            usize,
            allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>,
            T,
            shared_ptr<U>,
            allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>,
            Ptr<T>,
            Ptr<shared_ptr<U>>,
        >(h.deref(), /* hash = */ __hash, *na, *__args, *__args_2);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    HashTableZoneAllocator<
        __hash_value_type<T, Ptr<U>>,
        __unordered_map_hasher<T, pair<T, Ptr<U>>, hash<T>, equal_to<T>>,
        __unordered_map_equal<T, pair<T, Ptr<U>>, equal_to<T>, hash<T>>,
        pair<T, Ptr<U>>,
    >
{
    #[inline]
    pub unsafe fn __emplace_unique_tuple_2<V: Copy, W: Copy>(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, Ptr<U>>, pair<T, Ptr<U>>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, Ptr<U>>, pair<T, Ptr<U>>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, Ptr<U>>, pair<T, Ptr<U>>>>>,
        >: rt::Destroy,
        HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<T, Ptr<U>>,
            __unordered_map_hasher<T, pair<T, Ptr<U>>, hash<T>, equal_to<T>>,
            __unordered_map_equal<T, pair<T, Ptr<U>>, equal_to<T>, hash<T>>,
            ZoneAllocator<pair<T, Ptr<U>>>,
            tuple_1<Ptr<T>>,
            tuple_0,
            Self,
        >: TryKeyExtractionPiecewiseConstructTIsize<T, U>,
        pair<T, Ptr<U>>: New<T, Ptr<T>>,
        Ptr<T>: HashValueNode<V, W>,
        __unordered_map_hasher<T, pair<T, Ptr<U>>, hash<T>, equal_to<T>>: CallPair<T, Ptr<U>>,
        __unordered_map_equal<T, pair<T, Ptr<U>>, equal_to<T>, hash<T>>: CallBlockPair<T, Ptr<U>>,
    {
        <HashTableEmplaceUniqueClosureTuple<__hash_value_type<T, Ptr<U>>, __unordered_map_hasher<T, pair<T, Ptr<U>>, hash<T>, equal_to<T>>, __unordered_map_equal<T, pair<T, Ptr<U>>, equal_to<T>, hash<T>>, ZoneAllocator<pair<T, Ptr<U>>>, tuple_1<Ptr<T>>, tuple_0, Self> as TryKeyExtractionPiecewiseConstructTIsize<T, U>>::__try_key_extraction(HashTableEmplaceUniqueClosureTuple::<__hash_value_type<T, Ptr<U>>, __unordered_map_hasher<T, pair<T, Ptr<U>>, hash<T>, equal_to<T>>, __unordered_map_equal<T, pair<T, Ptr<U>>, equal_to<T>, hash<T>>, ZoneAllocator<pair<T, Ptr<U>>>, tuple_1<Ptr<T>>, tuple_0, HashTableZoneAllocator<__hash_value_type<T, Ptr<U>>, __unordered_map_hasher<T, pair<T, Ptr<U>>, hash<T>, equal_to<T>>, __unordered_map_equal<T, pair<T, Ptr<U>>, equal_to<T>, hash<T>>, pair<T, Ptr<U>>>> { this_: self.p(), _of: PhantomData }, move |__args2: Ptr<piecewise_construct_t>, __args2_2: Ptr<tuple_1<Ptr<T>>>, __args2_3: Ptr<tuple_0>| -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, Ptr<U>>, pair<T, Ptr<U>>>>>, bool> {
            rt::scoped!(unique_ptr_2<__hash_node<__hash_value_type<T, Ptr<U>>, pair<T, Ptr<U>>>, __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, Ptr<U>>, pair<T, Ptr<U>>>>>>, h = self.__construct_node_tuple::<V, W>(__args2, __args2_2, __args2_3));
            let r = self.__node_insert_unique(h.get());
            if r.second {
                h.release();
            }
            r
        }, __args, __args_2, __args_3)
    }

    pub unsafe fn __construct_node_tuple<V: Copy, W: Copy>(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, Ptr<U>>, pair<T, Ptr<U>>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, Ptr<U>>, pair<T, Ptr<U>>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, Ptr<U>>, pair<T, Ptr<U>>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, Ptr<U>>, pair<T, Ptr<U>>>>>,
        >: rt::Destroy,
        pair<T, Ptr<U>>: New<T, Ptr<T>>,
        Ptr<T>: HashValueNode<V, W>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, Ptr<U>>, pair<T, Ptr<U>>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, Ptr<U>>, pair<T, Ptr<U>>>>>,
        >>::with_ptr_move(
            allocator_traits::<ZoneAllocator<__hash_node<__hash_value_type<T, Ptr<U>>, pair<T, Ptr<U>>>>>::allocate(
                na, 1,
            ),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_tuple_3::<
            tuple_0,
            T,
            Ptr<U>,
            Ptr<ZoneAllocator<__hash_node<__hash_value_type<T, Ptr<U>>, pair<T, Ptr<U>>>>>,
            tuple_0,
            ZoneAllocator<__hash_node<__hash_value_type<T, Ptr<U>>, pair<T, Ptr<U>>>>,
        >(h.deref(), /* hash = */ 0, na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = self.hash_function_mut().call_pair::<V, W>(h.arrow().__get_value());
        core::mem::forget(_h);
        h
    }
}

impl HashTableI32String {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_string_tuple(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<string>>>,
        __args_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<HashNodeI32String>>, bool> {
        __try_key_extraction_string_tuple(
            HashTableEmplaceUniqueClosureTuple::<
                __hash_value_type<string, i32>,
                UnorderedMapHasherI8CharTraitsI32,
                UnorderedMapEqualI8CharTraitsI32,
                allocator<pair<string, i32>>,
                tuple_1<Ptr<string>>,
                tuple_0,
                Self,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            move |__args2: Ptr<piecewise_construct_t>,
                  __args2_2: Ptr<tuple_1<Ptr<string>>>,
                  __args2_3: Ptr<tuple_0>|
                  -> pair<__hash_iterator<Ptr<HashNodeI32String>>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>>, h = self.__construct_node_string_tuple(__args2, __args2_2, __args2_3));
                let r = self.__node_insert_unique(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_string_tuple(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<string>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>> {
        let na = self.__node_alloc_mut();
        let mut h =
            <unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>>>::with_ptr_move(
                allocator_traits::<allocator<HashNodeI32String>>::allocate(na, 1),
                __hash_node_destructor::new(na, false),
            );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_string_tuple_i32(h.deref(), /* hash = */ 0, *na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = self.hash_function_mut().call(h.arrow().__get_value());
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_hash_piecewise_construct_t_string(
        &self,
        __hash: usize,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<string>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>> {
        let na = self.__node_alloc_mut();
        let mut h =
            <unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>>>::with_ptr_move(
                allocator_traits::<allocator<HashNodeI32String>>::allocate(na, 1),
                __hash_node_destructor::new(na, false),
            );
        let _h = rt::guard(h.p());
        __construct_at_string_tuple_usize(h.deref(), /* hash = */ __hash, *na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl<_Tp: Copy, _Hash: Copy> __hash_table<_Tp, _Hash, equal_to<_Tp>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_2(&self, __args: Ptr<_Tp>) -> pair<__hash_iterator<Ptr<__hash_node<_Tp, _Tp>>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        __hash_impl_2<_Tp>: CallWithValue<_Tp>,
        equal_to<_Tp>: operator::Call<_Tp>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, Ptr<_Tp>, 0, 0, false>,
    {
        __try_key_extraction_emplace_unique_closure_4(
            HashTableEmplaceUniqueClosure::<
                _Tp,
                _Hash,
                equal_to<_Tp>,
                allocator<_Tp>,
                Ptr<_Tp>,
                __hash_table<_Tp, _Hash, equal_to<_Tp>>,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            move |__args2: _Tp| -> pair<__hash_iterator<Ptr<__hash_node<_Tp, _Tp>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>,
                    h = self.__construct_node_2(__args2)
                );
                let r = self.__node_insert_unique_hash_node(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
        )
    }

    pub unsafe fn __node_insert_unique_prepare(
        &self,
        __hash: usize,
        __value: Ptr<_Tp>,
    ) -> Ptr<__hash_node_base<Ptr<__hash_node<_Tp, _Tp>>>>
    where
        equal_to<_Tp>: operator::Call<_Tp>,
    {
        let bc = self.bucket_count();
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *self.__bucket_list.index(chash);
            if !ndptr.is_null() {
                ndptr = ndptr.__next;
                while !ndptr.is_null() && (ndptr.__hash() == __hash || __constrain_hash_2(ndptr.__hash(), bc) == chash)
                {
                    if ndptr.__hash() == __hash
                        && <equal_to<_Tp> as operator::Call<_Tp>>::call(
                            &self.key_eq_mut(),
                            *ndptr.__upcast().__get_value(),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = ndptr.__next;
                }
            }
        }
        if (*self.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.max_load_factor_mut() || bc == 0 {
            self.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                rt::f32_to_usize(ceil_2((*self.size_mut()).wrapping_add(1) as f32 / *self.max_load_factor_mut())),
            ));
        }
        Ptr::null()
    }

    pub unsafe fn __node_insert_unique_prepare_ref(
        &self,
        __hash: usize,
        __value: Ptr<_Tp>,
    ) -> Ptr<__hash_node_base<Ptr<__hash_node<_Tp, _Tp>>>>
    where
        equal_to<_Tp>: operator::Call<Ptr<_Tp>>,
    {
        let bc = self.bucket_count();
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *self.__bucket_list.index(chash);
            if !ndptr.is_null() {
                ndptr = ndptr.__next;
                while !ndptr.is_null() && (ndptr.__hash() == __hash || __constrain_hash_2(ndptr.__hash(), bc) == chash)
                {
                    if ndptr.__hash() == __hash
                        && <equal_to<_Tp> as operator::Call<Ptr<_Tp>>>::call(
                            &self.key_eq_mut(),
                            ndptr.__upcast().__get_value(),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = ndptr.__next;
                }
            }
        }
        if (*self.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.max_load_factor_mut() || bc == 0 {
            self.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                rt::f32_to_usize(ceil_2((*self.size_mut()).wrapping_add(1) as f32 / *self.max_load_factor_mut())),
            ));
        }
        Ptr::null()
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __node_insert_unique_hash_node(
        &self,
        __nd: Ptr<__hash_node<_Tp, _Tp>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<_Tp, _Tp>>>, bool>
    where
        __hash_impl_2<_Tp>: CallWithValue<_Tp>,
        equal_to<_Tp>: operator::Call<_Tp>,
    {
        __nd.m().__hash = <__hash_impl_2<_Tp> as CallWithValue<_Tp>>::call(
            &self.hash_function_mut().cast::<__hash_impl_2<_Tp>>(),
            *__nd.__get_value(),
        );
        let mut existing_node = self.__node_insert_unique_prepare(__nd.__hash(), __nd.__get_value());
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    #[cfg(feature = "v8")]
    pub unsafe fn find(&self, __k: Ptr<_Tp>) -> __hash_const_iterator<Ptr<__hash_node<_Tp, _Tp>>>
    where
        __hash_impl_2<_Tp>: CallWithValue<_Tp>,
        equal_to<_Tp>: operator::Call<_Tp>,
    {
        let bc = self.bucket_count();
        if bc != 0 && self.size() != 0 {
            let hash = <__hash_impl_2<_Tp> as CallWithValue<_Tp>>::call(
                &self.hash_function().cast::<__hash_impl_2<_Tp>>(),
                *__k,
            );
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (hash == nd.__hash() || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash
                        && <equal_to<_Tp> as operator::Call<_Tp>>::call(
                            &self.key_eq(),
                            *nd.__upcast().__get_value(),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end()
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_2(
        &self,
        __args: _Tp,
    ) -> unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, Ptr<_Tp>, 0, 0, false>,
        __hash_impl_2<_Tp>: CallWithValue<_Tp>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>>::with_ptr_move(allocator_traits::<allocator<__hash_node<_Tp, _Tp>>>::allocate(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node_2::<Ptr<_Tp>, _, _, _, _, allocator<__hash_node<_Tp, _Tp>>, false>(
            h.deref(),
            /* hash = */ 0,
            *na,
            __args,
        );
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = <__hash_impl_2<_Tp> as CallWithValue<_Tp>>::call(
            &self.hash_function_mut().cast::<__hash_impl_2<_Tp>>(),
            *h.arrow().__get_value(),
        );
        core::mem::forget(_h);
        h
    }
}

impl<_Tp: Copy> __hash_table<_Tp, hash<_Tp>, equal_to<_Tp>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_ref(
        &self,
        __args: Ptr<_Tp>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<_Tp, _Tp>>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        Ptr<_Tp>: HashValue<_Tp> + ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>,
        equal_to<_Tp>: operator::Call<Ptr<_Tp>>,
    {
        __try_key_extraction_emplace_unique_closure_ref(
            HashTableEmplaceUniqueClosure::<
                _Tp,
                hash<_Tp>,
                equal_to<_Tp>,
                allocator<_Tp>,
                Ptr<_Tp>,
                __hash_table<_Tp, hash<_Tp>, equal_to<_Tp>>,
            > {
                this_: self.p(),
                _of: PhantomData,
            },
            move |__args2: Ptr<_Tp>| -> pair<__hash_iterator<Ptr<__hash_node<_Tp, _Tp>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>,
                    h = self.__construct_node(__args2)
                );
                let r = self.__node_insert_unique(h.get());
                if r.second {
                    h.release();
                }
                r
            },
            __args,
        )
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn construct_move_2(&self, __u: Ptr<Self>) {
        self.m().__bucket_list = UniquePtrArrayArray::new_move(__u.__bucket_list.p());
        self.m().__first_node = __u.__first_node;
        self.m().__size = __u.__size;
        self.m().__max_load_factor = __u.__max_load_factor;
        if *self.size_mut() > 0 {
            *self.__bucket_list.index(__constrain_hash(self.__first_node.__next.__hash(), self.bucket_count())).m() =
                self.__first_node.__ptr();
            __u.m().__first_node.__next = Ptr::null();
            *__u.size_mut().m() = 0;
        }
    }

    pub unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<_Tp, _Tp>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<_Tp, _Tp>>>, bool>
    where
        Ptr<_Tp>: HashValue<_Tp>,
        equal_to<_Tp>: operator::Call<Ptr<_Tp>>,
    {
        __nd.m().__hash = self.hash_function_mut().call_2::<_, _Tp>(__nd.__get_value());
        let mut existing_node = self.__node_insert_unique_prepare_ref(__nd.__hash(), __nd.__get_value());
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn find_2(&self, __k: Ptr<_Tp>) -> __hash_const_iterator<Ptr<__hash_node<_Tp, _Tp>>>
    where
        Ptr<_Tp>: HashValue<_Tp>,
        equal_to<_Tp>: operator::Call<Ptr<_Tp>>,
    {
        let bc = self.bucket_count();
        if bc != 0 && self.size() != 0 {
            let hash = self.hash_function().call_2::<_, _Tp>(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (hash == nd.__hash() || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash
                        && <equal_to<_Tp> as operator::Call<Ptr<_Tp>>>::call(
                            &self.key_eq(),
                            nd.__upcast().__get_value(),
                            __k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end()
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node(
        &self,
        __args: Ptr<_Tp>,
    ) -> unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false> + HashValue<_Tp>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>>::with_ptr_move(allocator_traits::<allocator<__hash_node<_Tp, _Tp>>>::allocate(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node_2::<Ptr<_Tp>, _, _, _, _, allocator<__hash_node<_Tp, _Tp>>, false>(
            h.deref(),
            /* hash = */ 0,
            *na,
            __args,
        );
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = self.hash_function_mut().call_2::<_, _Tp>(h.arrow().__get_value());
        core::mem::forget(_h);
        h
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTableEmplaceUniqueClosureTuple<_Tp, _Hash, _Equal, _Alloc, _Args1, _Args2, T> {
    pub this_: Ptr<T>,
    pub _of: PhantomData<(_Tp, _Hash, _Equal, _Alloc, _Args1, _Args2)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTableEmplaceUniqueClosure<_Tp, _Hash, _Equal, _Alloc, _Args0, T> {
    pub this_: Ptr<T>,
    pub _of: PhantomData<(_Tp, _Hash, _Equal, _Alloc, _Args0)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTableEmplaceUniqueClosure_2<_Tp, _Hash, _Equal, _Alloc, _Args0, _Args1, T> {
    pub this_: Ptr<T>,
    pub _of: PhantomData<(_Tp, _Hash, _Equal, _Alloc, _Args0, _Args1)>,
}

impl<T: Copy, U: Copy>
    HashTableEmplaceUniqueClosure<
        Ptr<T>,
        HashPtr<Ptr<T>>,
        equal_to<Ptr<T>>,
        allocator<Ptr<T>>,
        Ptr<U>,
        __hash_table<Ptr<T>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call(
        &self,
        __key: Ptr<Ptr<T>>,
        __args2: Ptr<Ptr<T>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<Ptr<T>, Ptr<T>>>>, bool>
    where
        unique_ptr_2<__hash_node<Ptr<T>, Ptr<T>>, __hash_node_destructor<allocator<__hash_node<Ptr<T>, Ptr<T>>>>>:
            rt::Destroy,
        Ptr<Ptr<T>>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<U>, 0, 0, false>,
    {
        let hash = self.this_.hash_function_mut().call(*__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<Ptr<T>, Ptr<T>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash && self.this_.key_eq_mut().call_2(*nd.__upcast().__get_value(), *__key) {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                unique_ptr_2<
                    __hash_node<Ptr<T>, Ptr<T>>,
                    __hash_node_destructor<allocator<__hash_node<Ptr<T>, Ptr<T>>>>,
                >,
                h = self.this_.__construct_node_hash::<Ptr<U>, Ptr<T>, false>(hash, *__args2)
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call_ptr(
        &self,
        __key: Ptr<Ptr<T>>,
        __args2: Ptr<Ptr<T>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<Ptr<T>, Ptr<T>>>>, bool>
    where
        unique_ptr_2<__hash_node<Ptr<T>, Ptr<T>>, __hash_node_destructor<allocator<__hash_node<Ptr<T>, Ptr<T>>>>>:
            rt::Destroy,
        Ptr<Ptr<T>>: ConstructAtJsonObject<Ptr<T>, Ptr<U>>,
    {
        let hash: usize = self.this_.hash_function_mut().call(*__key);
        let mut bc: usize = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<Ptr<T>, Ptr<T>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash && self.this_.key_eq_mut().call_2(*nd.__upcast().__get_value(), *__key) {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<Ptr<T>, Ptr<T>>,
                        __hash_node_destructor<allocator<__hash_node<Ptr<T>, Ptr<T>>>>,
                    >,
                    h = self.this_.__construct_node_hash_2::<Ptr<U>, Ptr<T>>(hash, *__args2)
                );
                if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                    self.this_.__rehash_unique_2(
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil((*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut()),
                        )),
                    );
                    bc = self.this_.bucket_count();
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *self.this_.__bucket_list.index(chash);
                if pn.is_null() {
                    pn = self.this_.__first_node.__ptr();
                    h.arrow().m().__next = pn.__next;
                    pn.m().__next = h.get().__ptr();
                    // fix up __bucket_list_
                    *self.this_.__bucket_list.index(chash).m() = pn;
                    if !h.arrow().__next.is_null() {
                        *self.this_.__bucket_list.index(__constrain_hash(h.arrow().__next.__hash(), bc)).m() =
                            h.get().__ptr();
                    }
                } else {
                    h.arrow().m().__next = pn.__next;
                    pn.m().__next = h.get().cast();
                }
                nd = h.release().cast();
                // increment size
                let p = self.this_.size_mut();
                *p.m() = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    HashTableEmplaceUniqueClosure<
        Ptr<T>,
        hash<Ptr<T>>,
        equal_to<Ptr<T>>,
        ZoneAllocator<Ptr<T>>,
        Ptr<U>,
        HashTableZoneAllocator<Ptr<T>, hash<Ptr<T>>, equal_to<Ptr<T>>, Ptr<T>>,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        __key: Ptr<Ptr<T>>,
        __args2: Ptr<Ptr<T>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<Ptr<T>, Ptr<T>>>>, bool>
    where
        unique_ptr_2<__hash_node<Ptr<T>, Ptr<T>>, __hash_node_destructor<ZoneAllocator<__hash_node<Ptr<T>, Ptr<T>>>>>:
            rt::Destroy,
        Ptr<T>: HashValue<T>,
        Ptr<Ptr<T>>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<U>, 0, 0, false>,
    {
        let hash = self.this_.hash_function_mut().call_2::<_, T>(*__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<Ptr<T>, Ptr<T>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash && self.this_.key_eq_mut().call_2(*nd.__upcast().__get_value(), *__key) {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                unique_ptr_2<
                    __hash_node<Ptr<T>, Ptr<T>>,
                    __hash_node_destructor<ZoneAllocator<__hash_node<Ptr<T>, Ptr<T>>>>,
                >,
                h = self.this_.__construct_node_hash::<Ptr<U>>(hash, __args2)
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl<_Tp: Copy, _Args0: Copy>
    HashTableEmplaceUniqueClosure<
        _Tp,
        functional::hash<_Tp>,
        equal_to<_Tp>,
        allocator<_Tp>,
        _Args0,
        __hash_table<_Tp, functional::hash<_Tp>, equal_to<_Tp>>,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        __key: Ptr<_Tp>,
        __args2: Ptr<_Tp>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<_Tp, _Tp>>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        __hash_impl<_Tp>: functional::Call<_Tp>,
        equal_to<_Tp>: operator::Call<_Tp>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, _Args0, 0, 0, false>,
    {
        let hash = <__hash_impl<_Tp> as functional::Call<_Tp>>::call(
            &self.this_.hash_function_mut().cast::<__hash_impl<_Tp>>(),
            *__key,
        );
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<_Tp, _Tp>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && <equal_to<_Tp> as operator::Call<_Tp>>::call(
                                &self.this_.key_eq_mut(),
                                *nd.__upcast().__get_value(),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>,
                h = self.this_.__construct_node_hash::<_Args0, _Tp, false>(hash, *__args2)
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    HashTableEmplaceUniqueClosure<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
        ZoneAllocator<pair<T, U>>,
        pair<T, U>,
        HashTableZoneAllocator<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            pair<T, U>,
        >,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<pair<T, U>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: CallBlock<T>,
        equal_to<T>: operator::Call<T>,
        HashTableZoneAllocator<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            pair<T, U>,
        >: ConstructNodeHashBlock<T, U, pair<T, U>>,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as CallBlock<T>>::call(
            &self.this_.hash_function_mut(),
            *__key,
        );
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value_3(nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                unique_ptr_2<
                    __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                    __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                >,
                h = <HashTableZoneAllocator<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                    pair<T, U>,
                > as ConstructNodeHashBlock<T, U, pair<T, U>>>::__construct_node_hash(
                    &self.this_, hash, __args2
                )
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
        ZoneAllocator<pair<T, U>>,
        tuple_1<Ptr<T>>,
        tuple_0,
        HashTableZoneAllocator<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
            pair<T, U>,
        >,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<piecewise_construct_t>,
        __args2_2: Ptr<tuple_1<Ptr<T>>>,
        __args2_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>: CallBlock<T>,
        equal_to<T>: operator::Call<T>,
        pair<T, U>: New<T, Ptr<T>>,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>> as CallBlock<T>>::call(
            &self.this_.hash_function_mut(),
            *__key,
        );
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value(*nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                unique_ptr_2<
                    __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                    __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                >,
                h = self.this_.__construct_node_hash_tuple(hash, __args2, __args2_2, __args2_3)
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, W>,
        __unordered_map_equal<T, pair<T, U>, W, V>,
        allocator<pair<T, U>>,
        tuple_1<Ptr<T>>,
        tuple_0,
        __hash_table<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, W>,
            __unordered_map_equal<T, pair<T, U>, W, V>,
            pair<T, U>,
        >,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_tuple(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<piecewise_construct_t>,
        __args2_2: Ptr<tuple_1<Ptr<T>>>,
        __args2_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, W>: Call<T>,
        __unordered_map_equal<T, pair<T, U>, W, V>: CallLoadOpWithLoadOp<T, U>,
        Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>: ConstructAtLoadOp<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                tuple_1<Ptr<T>>,
                tuple_0,
                Ptr<usize>,
                Ptr<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                Ptr<piecewise_construct_t>,
                tuple_1<Ptr<T>>,
                tuple_0,
                (),
                (),
            >,
    {
        let hash =
            <__unordered_map_hasher<T, pair<T, U>, V, W> as Call<T>>::call(&self.this_.hash_function_mut(), *__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && <__unordered_map_equal<T, pair<T, U>, W, V> as CallLoadOpWithLoadOp<T, U>>::call(
                                &self.this_.key_eq_mut(),
                                *nd.__upcast().__get_value(),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                unique_ptr_2<
                    __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                    __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                >,
                h = self.this_.__construct_node_hash_piecewise_construct_t_tuple_2::<tuple_0>(
                    hash, *__args2, *__args2_2, *__args2_3
                )
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl<T: Copy, U: Copy, V: Copy, _Args2: Copy>
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
        allocator<pair<T, U>>,
        tuple_1<Ptr<T>>,
        _Args2,
        __hash_table<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            pair<T, U>,
        >,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_tuple_move(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<piecewise_construct_t>,
        __args2_2: Ptr<tuple_1<Ptr<T>>>,
        __args2_3: Ptr<_Args2>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: Call<T>,
        equal_to<T>: operator::Call<T>,
        __hash_table<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            pair<T, U>,
        >: ConstructNodeHashPiecewiseConstructT<T, _Args2, U, tuple_1<Ptr<T>>>,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as Call<T>>::call(
            &self.this_.hash_function_mut(),
            *__key,
        );
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value_3(nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                unique_ptr_2<
                    __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                    __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                >,
                h = <__hash_table<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                    pair<T, U>,
                > as ConstructNodeHashPiecewiseConstructT<T, _Args2, U, tuple_1<Ptr<T>>>>::__construct_node_hash(
                    &self.this_,
                    hash,
                    __args2,
                    __args2_2,
                    __args2_3
                )
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_tuple_move_2(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<piecewise_construct_t>,
        __args2_2: Ptr<tuple_1<Ptr<T>>>,
        __args2_3: Ptr<_Args2>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: CallBlock<Ptr<T>>,
        equal_to<T>: operator::Call<T>,
        Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>: ConstructAtLoadOp<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                tuple_1<Ptr<T>>,
                _Args2,
                Ptr<usize>,
                Ptr<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                Ptr<piecewise_construct_t>,
                tuple_1<Ptr<T>>,
                _Args2,
                (),
                (),
            >,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as CallBlock<Ptr<T>>>::call(
            &self.this_.hash_function_mut(),
            __key,
        );
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value(*nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                unique_ptr_2<
                    __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                    __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                >,
                h = self.this_.__construct_node_hash_piecewise_construct_t_tuple_2::<_Args2>(
                    hash, *__args2, *__args2_2, *__args2_3
                )
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    HashTableEmplaceUniqueClosure_2<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
        ZoneAllocator<pair<T, U>>,
        Ptr<T>,
        Ptr<V>,
        HashTableZoneAllocator<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
            pair<T, U>,
        >,
    >
{
    #[inline]
    pub unsafe fn call_2<W: Copy>(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<T>,
        __args2_2: Ptr<W>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>: CallBlock<T>,
        equal_to<T>: operator::Call<T>,
        pair<T, U>: iterator::New<T, W, Ptr<T>, Ptr<V>>,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>> as CallBlock<T>>::call(
            &self.this_.hash_function_mut(),
            *__key,
        );
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value(*nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                unique_ptr_2<
                    __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                    __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                >,
                h = self.this_.__construct_node_hash_2::<W, V>(hash, __args2, __args2_2)
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy>
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<Ptr<T>, Ptr<U>>,
        __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, Ptr<U>>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>,
        __unordered_map_equal<Ptr<T>, pair<Ptr<T>, Ptr<U>>, equal_to<Ptr<T>>, HashPtr<Ptr<T>>>,
        allocator<pair<Ptr<T>, Ptr<U>>>,
        tuple_1<Ptr<Ptr<T>>>,
        tuple_0,
        __hash_table<
            __hash_value_type<Ptr<T>, Ptr<U>>,
            __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, Ptr<U>>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>,
            __unordered_map_equal<Ptr<T>, pair<Ptr<T>, Ptr<U>>, equal_to<Ptr<T>>, HashPtr<Ptr<T>>>,
            pair<Ptr<T>, Ptr<U>>,
        >,
    >
{
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call_tuple_ptr(
        &self,
        __key: Ptr<Ptr<T>>,
        __args2: Ptr<piecewise_construct_t>,
        __args2_2: Ptr<tuple_1<Ptr<Ptr<T>>>>,
        __args2_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<Ptr<T>, Ptr<U>>, pair<Ptr<T>, Ptr<U>>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<Ptr<T>, Ptr<U>>, pair<Ptr<T>, Ptr<U>>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<Ptr<T>, Ptr<U>>, pair<Ptr<T>, Ptr<U>>>>>,
        >: rt::Destroy,
        pair<Ptr<T>, Ptr<U>>: New<Ptr<T>, Ptr<Ptr<T>>>,
    {
        let hash: usize = self.this_.hash_function_mut().call_value(*__key);
        let mut bc: usize = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd =
            Ptr::<__hash_node_base<Ptr<__hash_node<__hash_value_type<Ptr<T>, Ptr<U>>, pair<Ptr<T>, Ptr<U>>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value(*nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<Ptr<T>, Ptr<U>>, pair<Ptr<T>, Ptr<U>>>,
                        __hash_node_destructor<
                            allocator<__hash_node<__hash_value_type<Ptr<T>, Ptr<U>>, pair<Ptr<T>, Ptr<U>>>>,
                        >,
                    >,
                    h = self.this_.__construct_node_hash_piecewise_construct_t_tuple_tuple_2(
                        hash, *__args2, *__args2_2, *__args2_3
                    )
                );
                if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                    self.this_.__rehash_unique_2(
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil((*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut()),
                        )),
                    );
                    bc = self.this_.bucket_count();
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *self.this_.__bucket_list.index(chash);
                if pn.is_null() {
                    pn = self.this_.__first_node.__ptr();
                    h.arrow().m().__next = pn.__next;
                    pn.m().__next = h.get().__ptr();
                    // fix up __bucket_list_
                    *self.this_.__bucket_list.index(chash).m() = pn;
                    if !h.arrow().__next.is_null() {
                        *self.this_.__bucket_list.index(__constrain_hash(h.arrow().__next.__hash(), bc)).m() =
                            h.get().__ptr();
                    }
                } else {
                    h.arrow().m().__next = pn.__next;
                    pn.m().__next = h.get().cast();
                }
                nd = h.release().cast();
                // increment size
                let p = self.this_.size_mut();
                *p.m() = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy>
    HashTableEmplaceUniqueClosure<
        __hash_value_type<T, usize>,
        __unordered_map_hasher<T, pair<T, usize>, U, equal_to<T>>,
        __unordered_map_equal<T, pair<T, usize>, equal_to<T>, U>,
        allocator<pair<T, usize>>,
        pair<T, usize>,
        __hash_table<
            __hash_value_type<T, usize>,
            __unordered_map_hasher<T, pair<T, usize>, U, equal_to<T>>,
            __unordered_map_equal<T, pair<T, usize>, equal_to<T>, U>,
            pair<T, usize>,
        >,
    >
{
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call_pair(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<pair<T, usize>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, usize>, pair<T, usize>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, usize>, pair<T, usize>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, usize>, pair<T, usize>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, usize>, U, equal_to<T>>: Call<T>,
        equal_to<T>: operator::Call<T>,
    {
        let hash: usize = <__unordered_map_hasher<T, pair<T, usize>, U, equal_to<T>> as Call<T>>::call(
            &self.this_.hash_function_mut(),
            *__key,
        );
        let mut bc: usize = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<__hash_value_type<T, usize>, pair<T, usize>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value(*nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, usize>, pair<T, usize>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, usize>, pair<T, usize>>>>,
                    >,
                    h = self.this_.__construct_node_hash_2::<pair<T, usize>, pair<T, usize>>(hash, *__args2)
                );
                if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                    self.this_.__rehash_unique_2(
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil((*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut()),
                        )),
                    );
                    bc = self.this_.bucket_count();
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *self.this_.__bucket_list.index(chash);
                if pn.is_null() {
                    pn = self.this_.__first_node.__ptr();
                    h.arrow().m().__next = pn.__next;
                    pn.m().__next = h.get().__ptr();
                    // fix up __bucket_list_
                    *self.this_.__bucket_list.index(chash).m() = pn;
                    if !h.arrow().__next.is_null() {
                        *self.this_.__bucket_list.index(__constrain_hash(h.arrow().__next.__hash(), bc)).m() =
                            h.get().__ptr();
                    }
                } else {
                    h.arrow().m().__next = pn.__next;
                    pn.m().__next = h.get().cast();
                }
                nd = h.release().cast();
                // increment size
                let p = self.this_.size_mut();
                *p.m() = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
        allocator<pair<T, U>>,
        tuple_1<Ptr<T>>,
        tuple_0,
        __hash_table<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            pair<T, U>,
        >,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_tuple_3(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<piecewise_construct_t>,
        __args2_2: Ptr<tuple_1<Ptr<T>>>,
        __args2_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: Call<T>,
        equal_to<T>: operator::Call<T>,
        Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>: ConstructAtLoadOp<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                tuple_1<Ptr<T>>,
                tuple_0,
                Ptr<usize>,
                Ptr<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                Ptr<piecewise_construct_t>,
                tuple_1<Ptr<T>>,
                tuple_0,
                (),
                (),
            >,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as Call<T>>::call(
            &self.this_.hash_function_mut(),
            *__key,
        );
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value(*nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                unique_ptr_2<
                    __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                    __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                >,
                h = self
                    .this_
                    .__construct_node_hash_piecewise_construct_t_tuple::<tuple_0>(hash, __args2, __args2_2, __args2_3)
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<piecewise_construct_t>,
        __args2_2: Ptr<tuple_1<Ptr<T>>>,
        __args2_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: CallString<T>,
        equal_to<T>: operator::Call<Ptr<T>>,
        Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>: ConstructAtInstantiationInfo<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                tuple_1<Ptr<T>>,
                tuple_0,
                Ptr<usize>,
                Ptr<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                Ptr<piecewise_construct_t>,
            >,
    {
        let hash: usize = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as CallString<T>>::call(
            &self.this_.hash_function_mut(),
            __key,
        );
        let mut bc: usize = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value_2(nd.__upcast().__get_value(), __key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = self
                        .this_
                        .__construct_node_hash_piecewise_construct_t_tuple_tuple(hash, __args2, __args2_2, __args2_3)
                );
                if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                    self.this_.__rehash_unique_2(
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil((*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut()),
                        )),
                    );
                    bc = self.this_.bucket_count();
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *self.this_.__bucket_list.index(chash);
                if pn.is_null() {
                    pn = self.this_.__first_node.__ptr();
                    h.arrow().m().__next = pn.__next;
                    pn.m().__next = h.get().__ptr();
                    // fix up __bucket_list_
                    *self.this_.__bucket_list.index(chash).m() = pn;
                    if !h.arrow().__next.is_null() {
                        *self.this_.__bucket_list.index(__constrain_hash(h.arrow().__next.__hash(), bc)).m() =
                            h.get().__ptr();
                    }
                } else {
                    h.arrow().m().__next = pn.__next;
                    pn.m().__next = h.get().cast();
                }
                nd = h.release().cast();
                // increment size
                let p = self.this_.size_mut();
                *p.m() = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_tuple_2(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<piecewise_construct_t>,
        __args2_2: Ptr<tuple_1<Ptr<T>>>,
        __args2_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: CallString<T>,
        equal_to<T>: operator::Call<Ptr<T>>,
        __hash_table<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            pair<T, U>,
        >: ConstructNodeHashPiecewiseConstructT<T, tuple_0, U, tuple_1<Ptr<T>>>,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as CallString<T>>::call(
            &self.this_.hash_function_mut(),
            __key,
        );
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value_2(nd.__upcast().__get_value(), __key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                unique_ptr_2<
                    __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                    __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                >,
                h = <__hash_table<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                    pair<T, U>,
                > as ConstructNodeHashPiecewiseConstructT<T, tuple_0, U, tuple_1<Ptr<T>>>>::__construct_node_hash(
                    &self.this_,
                    hash,
                    __args2,
                    __args2_2,
                    __args2_3
                )
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, _Args1: Copy>
    HashTableEmplaceUniqueClosure_2<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, W>,
        __unordered_map_equal<T, pair<T, U>, W, V>,
        allocator<pair<T, U>>,
        Ptr<T>,
        _Args1,
        __hash_table<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, W>,
            __unordered_map_equal<T, pair<T, U>, W, V>,
            pair<T, U>,
        >,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_ref<X: Copy>(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<T>,
        __args2_2: Ptr<X>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, W>: Call<T>,
        __unordered_map_equal<T, pair<T, U>, W, V>: CallBlockPairBlock<T, U>,
        __hash_table<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, W>,
            __unordered_map_equal<T, pair<T, U>, W, V>,
            pair<T, U>,
        >: ConstructNodeHashWasmCode<T, X, U, Ptr<T>, _Args1>,
    {
        let hash =
            <__unordered_map_hasher<T, pair<T, U>, V, W> as Call<T>>::call(&self.this_.hash_function_mut(), *__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && <__unordered_map_equal<T, pair<T, U>, W, V> as CallBlockPairBlock<T, U>>::call(
                                &self.this_.key_eq_mut(),
                                nd.__upcast().__get_value(),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                unique_ptr_2<
                    __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                    __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                >,
                h = <__hash_table<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, V, W>,
                    __unordered_map_equal<T, pair<T, U>, W, V>,
                    pair<T, U>,
                > as ConstructNodeHashWasmCode<T, X, U, Ptr<T>, _Args1>>::__construct_node_hash(
                    &self.this_,
                    hash,
                    __args2,
                    __args2_2
                )
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, _Args0: Copy, _Args1: Copy>
    HashTableEmplaceUniqueClosure_2<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, W>,
        __unordered_map_equal<T, pair<T, U>, W, V>,
        allocator<pair<T, U>>,
        _Args0,
        _Args1,
        __hash_table<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, W>,
            __unordered_map_equal<T, pair<T, U>, W, V>,
            pair<T, U>,
        >,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call<X: Copy>(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<T>,
        __args2_2: Ptr<X>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, W>: Call<T>,
        __unordered_map_equal<T, pair<T, U>, W, V>: CallLoadOpWithLoadOp<T, U>,
        Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>: ConstructAtBasicBlock<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                T,
                X,
                Ptr<usize>,
                Ptr<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                _Args0,
                _Args1,
            >,
    {
        let hash =
            <__unordered_map_hasher<T, pair<T, U>, V, W> as Call<T>>::call(&self.this_.hash_function_mut(), *__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && <__unordered_map_equal<T, pair<T, U>, W, V> as CallLoadOpWithLoadOp<T, U>>::call(
                                &self.this_.key_eq_mut(),
                                *nd.__upcast().__get_value(),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                unique_ptr_2<
                    __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                    __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                >,
                h = self.this_.__construct_node_hash_3::<_Args0, _Args1, T, X>(hash, *__args2, *__args2_2)
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    HashTableEmplaceUniqueClosure<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
        allocator<pair<T, U>>,
        pair<T, U>,
        __hash_table<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            pair<T, U>,
        >,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_pair_2<const N: bool>(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<pair<T, U>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: Call<T>,
        equal_to<T>: operator::Call<T>,
        Ptr<pair<T, U>>: ConstructAtChunkSourceChunk<Ptr<pair<T, U>>, pair<T, U>, 0, 0, N>,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as Call<T>>::call(
            &self.this_.hash_function_mut(),
            *__key,
        );
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value_3(nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                unique_ptr_2<
                    __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                    __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                >,
                h = self.this_.__construct_node_hash::<pair<T, U>, Ptr<pair<T, U>>, N>(hash, __args2)
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_pair_3(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<pair<T, U>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: Call<T>,
        equal_to<T>: operator::Call<T>,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as Call<T>>::call(
            &self.this_.hash_function_mut(),
            *__key,
        );
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value(*nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                unique_ptr_2<
                    __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                    __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                >,
                h = self.this_.__construct_node_hash_pair(hash, *__args2)
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_pair_4(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<pair<T, U>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: Call<T>,
        equal_to<T>: operator::Call<T>,
        U: NewWithZone<Ptr<U>, false, (), (), (), false>,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as Call<T>>::call(
            &self.this_.hash_function_mut(),
            *__key,
        );
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value(*nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                unique_ptr_2<
                    __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                    __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                >,
                h = self.this_.__construct_node_hash_pair_2(hash, __args2)
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl<T: Copy, U: Copy, V: Copy, _Args0: Copy>
    HashTableEmplaceUniqueClosure<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
        allocator<pair<T, U>>,
        _Args0,
        __hash_table<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            pair<T, U>,
        >,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<pair<T, U>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: Call<T>,
        equal_to<T>: operator::Call<T>,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as Call<T>>::call(
            &self.this_.hash_function_mut(),
            *__key,
        );
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value(*nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                unique_ptr_2<
                    __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                    __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                >,
                h = self.this_.__construct_node_hash::<_Args0, _, false>(hash, *__args2)
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    HashTableEmplaceUniqueClosure_2<
        __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
        __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, unique_ptr<U, default_delete<U>>>, V, equal_to<Ptr<T>>>,
        __unordered_map_equal<Ptr<T>, pair<Ptr<T>, unique_ptr<U, default_delete<U>>>, equal_to<Ptr<T>>, V>,
        allocator<pair<Ptr<T>, unique_ptr<U, default_delete<U>>>>,
        Ptr<W>,
        unique_ptr<U, default_delete<U>>,
        __hash_table<
            __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
            __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, unique_ptr<U, default_delete<U>>>, V, equal_to<Ptr<T>>>,
            __unordered_map_equal<Ptr<T>, pair<Ptr<T>, unique_ptr<U, default_delete<U>>>, equal_to<Ptr<T>>, V>,
            pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
        >,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_ptr(
        &self,
        __key: Ptr<Ptr<T>>,
        __args2: Ptr<Ptr<T>>,
        __args2_2: Ptr<unique_ptr<U, default_delete<U>>>,
    ) -> pair<
        __hash_iterator<
            Ptr<
                __hash_node<
                    __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                    pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __hash_node<
                __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                        pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
        __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, unique_ptr<U, default_delete<U>>>, V, equal_to<Ptr<T>>>:
            Call<Ptr<T>>,
    {
        let hash = <__unordered_map_hasher<Ptr<T>, pair<Ptr<T>, unique_ptr<U, default_delete<U>>>, V, equal_to<Ptr<T>>> as Call<Ptr<T>>>::call(&self.this_.hash_function_mut(), *__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<
            __hash_node_base<
                Ptr<
                    __hash_node<
                        __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                        pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                    >,
                >,
            >,
        >::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value(*nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                unique_ptr_2<
                    __hash_node<
                        __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                        pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                    >,
                    __hash_node_destructor<
                        allocator<
                            __hash_node<
                                __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                                pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                            >,
                        >,
                    >,
                >,
                h = self.this_.__construct_node_hash_move::<W>(hash, __args2, __args2_2)
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, _Args1: Copy>
    HashTableEmplaceUniqueClosure_2<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
        ZoneAllocator<pair<T, U>>,
        Ptr<T>,
        _Args1,
        HashTableZoneAllocator<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
            pair<T, U>,
        >,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<T>,
        __args2_2: Ptr<U>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>: CallBlock<T>,
        equal_to<T>: operator::Call<T>,
        HashTableZoneAllocator<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
            pair<T, U>,
        >: ConstructNodeHashNode<T, U, U, Ptr<T>, _Args1>,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>> as CallBlock<T>>::call(
            &self.this_.hash_function_mut(),
            *__key,
        );
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value_3(nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                unique_ptr_2<
                    __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                    __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                >,
                h = <HashTableZoneAllocator<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
                    pair<T, U>,
                > as ConstructNodeHashNode<T, U, U, Ptr<T>, _Args1>>::__construct_node_hash(
                    &self.this_,
                    hash,
                    __args2,
                    __args2_2
                )
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    HashTableEmplaceUniqueClosure<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, W>,
        __unordered_map_equal<T, pair<T, U>, W, V>,
        ZoneAllocator<pair<T, U>>,
        pair<T, X>,
        HashTableZoneAllocator<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, W>,
            __unordered_map_equal<T, pair<T, U>, W, V>,
            pair<T, U>,
        >,
    >
{
    #[inline]
    pub unsafe fn call_pair(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<pair<T, X>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, W>: CallBlock<T>,
        __unordered_map_equal<T, pair<T, U>, W, V>: CallLoadOpWithLoadOp<T, U>,
        HashTableZoneAllocator<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, W>,
            __unordered_map_equal<T, pair<T, U>, W, V>,
            pair<T, U>,
        >: ConstructNodeHashCompilationDependency<pair<T, X>, __hash_value_type<T, U>, pair<T, U>, pair<T, X>>,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, V, W> as CallBlock<T>>::call(
            &self.this_.hash_function_mut(),
            *__key,
        );
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && <__unordered_map_equal<T, pair<T, U>, W, V> as CallLoadOpWithLoadOp<T, U>>::call(
                                &self.this_.key_eq_mut(),
                                *nd.__upcast().__get_value(),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                unique_ptr_2<
                    __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                    __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                >,
                h = <HashTableZoneAllocator<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, V, W>,
                    __unordered_map_equal<T, pair<T, U>, W, V>,
                    pair<T, U>,
                > as ConstructNodeHashCompilationDependency<
                    pair<T, X>,
                    __hash_value_type<T, U>,
                    pair<T, U>,
                    pair<T, X>,
                >>::__construct_node_hash(&self.this_, hash, __args2)
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<string, i32>,
        UnorderedMapHasherI8CharTraitsI32,
        UnorderedMapEqualI8CharTraitsI32,
        allocator<pair<string, i32>>,
        tuple_1<Ptr<string>>,
        tuple_0,
        HashTableI32String,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_tuple_string(
        &self,
        __key: Ptr<string>,
        __args2: Ptr<piecewise_construct_t>,
        __args2_2: Ptr<tuple_1<Ptr<string>>>,
        __args2_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<HashNodeI32String>>, bool> {
        let hash = self.this_.hash_function_mut().call_value(__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<HashNodeI32String>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value_2(nd.__upcast().__get_value(), __key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>>, h = self.this_.__construct_node_hash_piecewise_construct_t_string(hash, __args2, __args2_2, __args2_3));
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl<T: Copy, _Args0: Copy, _Args1: Copy>
    HashTableEmplaceUniqueClosure_2<
        __hash_value_type<string, T>,
        __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
        __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
        allocator<pair<string, T>>,
        _Args0,
        _Args1,
        __hash_table<
            __hash_value_type<string, T>,
            __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
            __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
            pair<string, T>,
        >,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_string(
        &self,
        __key: Ptr<string>,
        __args2: Ptr<string>,
        __args2_2: Ptr<T>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<string, T>, pair<string, T>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<string, T>, pair<string, T>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<string, T>, pair<string, T>>>>,
        >: rt::Destroy,
        Ptr<__hash_node<__hash_value_type<string, T>, pair<string, T>>>: ConstructAtBasicBlock<
                usize,
                allocator<__hash_node<__hash_value_type<string, T>, pair<string, T>>>,
                Ptr<string>,
                Ptr<T>,
                Ptr<usize>,
                Ptr<allocator<__hash_node<__hash_value_type<string, T>, pair<string, T>>>>,
                _Args0,
                _Args1,
            >,
    {
        let hash = self.this_.hash_function_mut().call_value(__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<__hash_value_type<string, T>, pair<string, T>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value_2(nd.__upcast().__get_value(), __key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                unique_ptr_2<
                    __hash_node<__hash_value_type<string, T>, pair<string, T>>,
                    __hash_node_destructor<allocator<__hash_node<__hash_value_type<string, T>, pair<string, T>>>>,
                >,
                h = self.this_.__construct_node_hash_3::<_Args0, _Args1, Ptr<string>, Ptr<T>>(hash, __args2, __args2_2)
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

#[cfg(feature = "v8")]
impl<_Args0: Copy>
    HashTableEmplaceUniqueClosure_2<
        __hash_value_type<TaggedHeapObject, NativeContextTagInfo>,
        UnorderedMapHasherHeapObjectTaggedNativeContextTagInfo,
        UnorderedMapEqualHeapObjectTaggedNativeContextTagInfo,
        allocator<pair<TaggedHeapObject, NativeContextTagInfo>>,
        _Args0,
        NativeContextTagInfo,
        HashTableNativeContextTagInfo,
    >
{
    #[inline]
    pub unsafe fn call_heap_object(
        &self,
        __key: Ptr<TaggedHeapObject>,
        __args2: Ptr<TaggedHeapObject>,
        __args2_2: Ptr<NativeContextTagInfo>,
    ) -> pair<__hash_iterator<Ptr<HashNodeNativeContextTagInfo>>, bool> {
        let hash = self.this_.hash_function_mut().call_value(*__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<HashNodeNativeContextTagInfo>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_value_3(nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(unique_ptr_2<HashNodeNativeContextTagInfo, __hash_node_destructor<allocator<HashNodeNativeContextTagInfo>>>, h = self.this_.__construct_node_hash_3::<_Args0, NativeContextTagInfo, TaggedHeapObject, NativeContextTagInfo>(hash, *__args2, *__args2_2));
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.__next.__hash(), bc)).m() = h.get().__ptr();
                }
            } else {
                h.m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy>
    HashTableEmplaceUniqueClosure<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, W>,
        __unordered_map_equal<T, pair<T, U>, W, V>,
        ZoneAllocator<pair<T, U>>,
        pair<T, U>,
        HashTableZoneAllocator<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, W>,
            __unordered_map_equal<T, pair<T, U>, W, V>,
            pair<T, U>,
        >,
    >
{
    #[inline]
    pub unsafe fn call_pair_2(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<pair<T, U>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, W>: CallString<T>,
        __unordered_map_equal<T, pair<T, U>, W, V>: CallBlockPairBlock<T, U>,
        Ptr<pair<T, U>>: ConstructAtChunkSourceChunk<Ptr<pair<T, U>>, pair<T, U>, 0, 0, false>,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, V, W> as CallString<T>>::call(
            &self.this_.hash_function_mut(),
            __key,
        );
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && <__unordered_map_equal<T, pair<T, U>, W, V> as CallBlockPairBlock<T, U>>::call(
                                &self.this_.key_eq_mut(),
                                nd.__upcast().__get_value(),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                unique_ptr_2<
                    __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                    __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                >,
                h = self.this_.__construct_node_hash_usize::<pair<T, U>>(hash, __args2)
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl<T: Copy, _Args0: Copy>
    HashTableEmplaceUniqueClosure<
        shared_ptr<T>,
        HashSharedPtr<shared_ptr<T>>,
        equal_to<shared_ptr<T>>,
        allocator<shared_ptr<T>>,
        _Args0,
        __hash_table<shared_ptr<T>, HashSharedPtr<shared_ptr<T>>, equal_to<shared_ptr<T>>>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call(
        &self,
        __key: Ptr<shared_ptr<T>>,
        __args2: Ptr<shared_ptr<T>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<shared_ptr<T>, shared_ptr<T>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<shared_ptr<T>, shared_ptr<T>>,
            __hash_node_destructor<allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>>,
        >: rt::Destroy,
        __hash_table<shared_ptr<T>, HashSharedPtr<shared_ptr<T>>, equal_to<shared_ptr<T>>>:
            ConstructNodeHash<Ptr<shared_ptr<T>>, shared_ptr<T>, shared_ptr<T>, _Args0, false>,
    {
        let hash = self.this_.hash_function_mut().call(*__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<shared_ptr<T>, shared_ptr<T>>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_3::<T, T>(*nd.__upcast().__get_value(), *__key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(unique_ptr_2<__hash_node<shared_ptr<T>, shared_ptr<T>>, __hash_node_destructor<allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>>>, h = <__hash_table<shared_ptr<T>, HashSharedPtr<shared_ptr<T>>, equal_to<shared_ptr<T>>> as ConstructNodeHash<Ptr<shared_ptr<T>>, shared_ptr<T>, shared_ptr<T>, _Args0, false>>::__construct_node_hash(&self.this_, hash, __args2));
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl<_Args0: Copy>
    HashTableEmplaceUniqueClosure<
        string,
        HashBasicString,
        equal_to<string>,
        allocator<string>,
        _Args0,
        __hash_table<string, HashBasicString, equal_to<string>>,
    >
{
    #[inline]
    pub unsafe fn call(&self, __key: Ptr<string>, __args2: Ptr<string>) -> PairStringHashNodeHashIterator
    where
        Ptr<string>: ConstructAtChunkSourceChunk<Ptr<string>, _Args0, 0, 0, false>,
    {
        let hash = self.this_.hash_function_mut().call(__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<string, string>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call_string(nd.__upcast().__get_value(), __key)
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                UniquePtrStringHashNode,
                h = self.this_.__construct_node_hash::<_Args0, Ptr<string>, false>(hash, __args2)
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.__next.__hash(), bc)).m() = h.get().__ptr();
                }
            } else {
                h.m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        PairStringHashNodeHashIterator::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl<_Tp: Copy, _Hash: Copy>
    HashTableEmplaceUniqueClosure<
        _Tp,
        _Hash,
        equal_to<_Tp>,
        allocator<_Tp>,
        Ptr<_Tp>,
        __hash_table<_Tp, _Hash, equal_to<_Tp>>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_2(
        &self,
        __key: Ptr<_Tp>,
        __args2: Ptr<_Tp>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<_Tp, _Tp>>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        __hash_impl_2<_Tp>: CallWithValue<_Tp>,
        equal_to<_Tp>: operator::Call<_Tp>,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, Ptr<_Tp>, 0, 0, false>,
    {
        let hash = <__hash_impl_2<_Tp> as CallWithValue<_Tp>>::call(
            &self.this_.hash_function_mut().cast::<__hash_impl_2<_Tp>>(),
            *__key,
        );
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<_Tp, _Tp>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && <equal_to<_Tp> as operator::Call<_Tp>>::call(
                                &self.this_.key_eq_mut(),
                                *nd.__upcast().__get_value(),
                                *__key,
                            )
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>,
                h = self.this_.__construct_node_hash::<Ptr<_Tp>, _Tp, false>(hash, *__args2)
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

#[cfg(feature = "v8")]
impl<_Args0: Copy>
    HashTableEmplaceUniqueClosure<
        Handle_2<Module>,
        ModuleHandleHash,
        ModuleHandleEqual,
        ZoneAllocator<Handle_2<Module>>,
        _Args0,
        HashTableModule,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        __key: Ptr<Handle_2<Module>>,
        __args2: Ptr<Handle_2<Module>>,
    ) -> pair<HashIteratorModule, bool> {
        let hash = self.this_.hash_function_mut().call(DirectHandle::from_handle(*__key));
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<HashNodeBaseModule>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call(
                                DirectHandle::from_handle(*nd.__upcast().__get_value()),
                                DirectHandle::from_handle(*__key),
                            )
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(UniquePtrModuleZoneAllocator, h = self.this_.__construct_node_hash::<_Args0>(hash, __args2));
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.__next.__hash(), bc)).m() = h.get().__ptr();
                }
            } else {
                h.m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(HashIteratorModule::with_node(nd), inserted)
    }
}

#[cfg(feature = "v8")]
impl HashTableEmplaceUniqueClosureHeapObjectTaggedKeyEqualSafe {
    #[inline]
    pub unsafe fn call(
        &self,
        __key: Ptr<TaggedHeapObject>,
        __args2: Ptr<TaggedHeapObject>,
    ) -> PairHeapObjectHashIterator {
        let hash = self.this_.hash_function_mut().call(TaggedObject::from_tagged_impl(__key.base));
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<TaggedHeapObject, TaggedHeapObject>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && self.this_.key_eq_mut().call(
                                TaggedObject::from_tagged_impl(nd.__upcast().__get_value().base),
                                TaggedObject::from_tagged_impl(__key.base),
                            )
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                UniquePtrHeapObjectTagged,
                h = self.this_.__construct_node_hash::<Ptr<TaggedHeapObject>, _, false>(hash, *__args2)
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.__next.__hash(), bc)).m() = h.get().__ptr();
                }
            } else {
                h.m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        PairHeapObjectHashIterator::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<_Tp: Copy>
    HashTableEmplaceUniqueClosure<
        _Tp,
        hash<_Tp>,
        equal_to<_Tp>,
        allocator<_Tp>,
        _Tp,
        __hash_table<_Tp, hash<_Tp>, equal_to<_Tp>>,
    >
{
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call(
        &self,
        __key: Ptr<_Tp>,
        __args2: Ptr<_Tp>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<_Tp, _Tp>>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        Ptr<_Tp>: HashValueWithValue + ConstructAtJsonObject<Ptr<_Tp>, _Tp>,
        equal_to<_Tp>: CallBuiltinPointerType<_Tp>,
    {
        let hash: usize = self.this_.hash_function_mut().call_3(__key);
        let mut bc: usize = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<_Tp, _Tp>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && <equal_to<_Tp> as CallBuiltinPointerType<_Tp>>::call(
                                &self.this_.key_eq_mut(),
                                nd.__upcast().__get_value(),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            {
                rt::scoped!(
                    unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>,
                    h = self.this_.__construct_node_hash_2::<_Tp, Ptr<_Tp>>(hash, __args2)
                );
                if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                    self.this_.__rehash_unique_2(
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil((*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut()),
                        )),
                    );
                    bc = self.this_.bucket_count();
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *self.this_.__bucket_list.index(chash);
                if pn.is_null() {
                    pn = self.this_.__first_node.__ptr();
                    h.arrow().m().__next = pn.__next;
                    pn.m().__next = h.get().__ptr();
                    // fix up __bucket_list_
                    *self.this_.__bucket_list.index(chash).m() = pn;
                    if !h.arrow().__next.is_null() {
                        *self.this_.__bucket_list.index(__constrain_hash(h.arrow().__next.__hash(), bc)).m() =
                            h.get().__ptr();
                    }
                } else {
                    h.arrow().m().__next = pn.__next;
                    pn.m().__next = h.get().cast();
                }
                nd = h.release().cast();
                // increment size
                let p = self.this_.size_mut();
                *p.m() = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl<_Tp: Copy>
    HashTableEmplaceUniqueClosure<
        _Tp,
        hash<_Tp>,
        equal_to<_Tp>,
        allocator<_Tp>,
        Ptr<_Tp>,
        __hash_table<_Tp, hash<_Tp>, equal_to<_Tp>>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_ref(
        &self,
        __key: Ptr<_Tp>,
        __args2: Ptr<_Tp>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<_Tp, _Tp>>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        Ptr<_Tp>: HashValue<_Tp> + ConstructAtChunkSourceChunk<Ptr<_Tp>, Ptr<_Tp>, 0, 0, false>,
        equal_to<_Tp>: operator::Call<Ptr<_Tp>>,
    {
        let hash = self.this_.hash_function_mut().call_2::<_, _Tp>(__key);
        let mut bc = self.this_.bucket_count();
        let mut inserted = false;
        let mut nd = Ptr::<__hash_node_base<Ptr<__hash_node<_Tp, _Tp>>>>::null();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *self.this_.__bucket_list.index(chash);
                if !nd.is_null() {
                    nd = nd.__next;
                    while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                        if nd.__hash() == hash
                            && <equal_to<_Tp> as operator::Call<Ptr<_Tp>>>::call(
                                &self.this_.key_eq_mut(),
                                nd.__upcast().__get_value(),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = nd.__next;
                    }
                }
            }
            rt::scoped!(
                unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>,
                h = self.this_.__construct_node_hash::<Ptr<_Tp>, Ptr<_Tp>, false>(hash, __args2)
            );
            if (*self.this_.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.this_.max_load_factor_mut() {
                self.this_.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                    rt::f32_to_usize(ceil_2(
                        (*self.this_.size_mut()).wrapping_add(1) as f32 / *self.this_.max_load_factor_mut(),
                    )),
                ));
                bc = self.this_.bucket_count();
                chash = __constrain_hash_2(hash, bc);
            }
            // insert_after __bucket_list_[__chash], or __first_node if bucket is null
            let mut pn = *self.this_.__bucket_list.index(chash);
            if pn.is_null() {
                pn = self.this_.__first_node.__ptr();
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().__ptr();
                // fix up __bucket_list_
                *self.this_.__bucket_list.index(chash).m() = pn;
                if !h.arrow().__next.is_null() {
                    *self.this_.__bucket_list.index(__constrain_hash_2(h.arrow().__next.__hash(), bc)).m() =
                        h.get().__ptr();
                }
            } else {
                h.arrow().m().__next = pn.__next;
                pn.m().__next = h.get().cast();
            }
            nd = h.release().cast();
            // increment size
            let p = self.this_.size_mut();
            *p.m() = (*p).wrapping_add(1);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTableEmplaceUniqueClosureAllocator<_Tp, _Hash, _Equal, _Args0, T = _Tp> {
    pub this_: Ptr<__hash_table<_Tp, _Hash, _Equal, T>>,
    pub _of: PhantomData<(_Tp, _Hash, _Equal, _Args0, T)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTableEmplaceUniqueClosureTupleTuple<_Hash, _Equal, T, U> {
    pub this_: Ptr<__hash_table<__hash_value_type<T, U>, _Hash, _Equal, pair<T, U>>>,
    pub _of: PhantomData<(_Hash, _Equal, T, U)>,
}

pub type CopyConstructClosureI32 = CopyConstructClosure<
    __hash_value_type<i32, i32>,
    UnorderedMapHasherI32I32,
    UnorderedMapEqualI32I32,
    allocator<pair<i32, i32>>,
    HashTableI32I32Allocator,
>;

#[cfg(feature = "v8")]
pub type CopyConstructClosureBuiltin = CopyConstructClosure<Builtin, HashBuiltin, equal_to<i32>, allocator<i32>>;

#[cfg(feature = "v8")]
pub type CopyConstructClosureValueNode = CopyConstructClosure<
    __hash_value_type<tuple_3<Ptr<ValueNode>>, Ptr<maglev_ir::Node>>,
    UnorderedMapHasherI32ValueNode,
    UnorderedMapEqualI32ValueNode,
    ZoneAllocator<pair<tuple_3<Ptr<ValueNode>>, Ptr<maglev_ir::Node>>>,
    HashTableNodeValueNode,
>;

pub type CopyConstructClosureTraceStateObserver = CopyConstructClosure<
    Ptr<TraceStateObserver>,
    HashPtr<Ptr<TraceStateObserver>>,
    equal_to<Ptr<TraceStateObserver>>,
    allocator<Ptr<TraceStateObserver>>,
>;

pub trait NodeInsertUnique<_Tp>: Sized {
    unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<_Tp, _Tp>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<_Tp, _Tp>>>, bool>;
}

pub trait NodeInsertUniqueOperation<_Tp>: Sized {
    unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<_Tp, _Tp>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<_Tp, _Tp>>>, bool>;
}

pub trait ConstructNode<T, _Tp, _Args0>: Sized {
    unsafe fn __construct_node(
        &self,
        __args: T,
    ) -> unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>;
}

#[cfg(feature = "v8")]
pub trait ConstructNodeOperation<_Tp, _Args0>: Sized {
    unsafe fn __construct_node(
        &self,
        __args: Ptr<_Tp>,
    ) -> unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, _Tp>>>>;
}

#[cfg(feature = "v8")]
pub trait ConstructNodeNode<T, U, _Args0, _Args1>: Sized {
    unsafe fn __construct_node(
        &self,
        __args: _Args0,
        __args_2: Ptr<U>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >;
}

pub trait TryKeyExtractionPiecewiseConstructT<T, U, V, _KeyT, W, _Args2>: Sized {
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: impl Fn(
            T,
            U,
            V,
        )
            -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<_KeyT, W>, pair<_KeyT, W>>>>, bool>
        + Copy,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<_KeyT>>>,
        __args_3: Ptr<_Args2>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<_KeyT, W>, pair<_KeyT, W>>>>, bool>;
}

pub trait TryKeyExtractionPiecewiseConstructTIsize<_KeyT, T>: Sized {
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: impl Fn(
            Ptr<piecewise_construct_t>,
            Ptr<tuple_1<Ptr<_KeyT>>>,
            Ptr<tuple_0>,
        ) -> pair<
            __hash_iterator<Ptr<__hash_node<__hash_value_type<_KeyT, Ptr<T>>, pair<_KeyT, Ptr<T>>>>>,
            bool,
        > + Copy,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<_KeyT>>>,
        __args_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<_KeyT, Ptr<T>>, pair<_KeyT, Ptr<T>>>>>, bool>;
}

pub trait TryKeyExtraction<T, U, _KeyT, V>: Sized {
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: impl Fn(
            T,
            U,
        )
            -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<_KeyT, V>, pair<_KeyT, V>>>>, bool>
        + Copy,
        __args: Ptr<_KeyT>,
        __args_2: Ptr<V>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<_KeyT, V>, pair<_KeyT, V>>>>, bool>;
}

pub trait CallWithValue<_Tp>: Sized {
    unsafe fn call(&self, __v: _Tp) -> usize;
}

pub trait CallBuiltinPointerType<_Tp>: Sized {
    unsafe fn call(&self, __x: Ptr<_Tp>, __y: Ptr<_Tp>) -> bool;
}

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureIsizePair = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<pair<isize, i8>, Ptr<Node>>,
    UnorderedMapHasherI8Isize,
    UnorderedMapEqualI8Isize,
    ZoneAllocatorIsize,
    tuple_1<Ptr<pair<isize, i8>>>,
    tuple_0,
    HashTableNodeIsizePair,
>;

pub type HashTableEmplaceUniqueClosureU32TupleI32 = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<u32, i32>,
    UnorderedMapHasherI32U32,
    UnorderedMapEqualI32U32,
    allocator<pair<u32, i32>>,
    tuple_1<Ptr<u32>>,
    tuple_0,
    HashTableI32U32Allocator,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureStringMoveInstanceType = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<string, InstanceType>,
    UnorderedMapHasherI8CharTraitsInstanceType,
    UnorderedMapEqualI8CharTraitsInstanceType,
    allocator<pair<string, InstanceType>>,
    tuple_1<Ptr<string>>,
    tuple_0,
    HashTableInstanceType,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureStringHandleHash = HashTableEmplaceUniqueClosure<
    Handle_2<String>,
    HandleHash<String>,
    HandleEqualTo<String>,
    ZoneAllocator<Handle_2<String>>,
    Ptr<Handle_2<String>>,
    HashTableStringHandleHash,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureMutablePageTuple = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeTypedSlots,
    UnorderedMapHasherTypedSlots,
    UnorderedMapEqualTypedSlots,
    allocator<PairMutablePage>,
    tuple_1<Ptr<Ptr<MutablePage>>>,
    tuple_0,
    __hash_table<HashValueTypeTypedSlots, UnorderedMapHasherTypedSlots, UnorderedMapEqualTypedSlots, PairMutablePage>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureBlockBlock = HashTableEmplaceUniqueClosure<
    Ptr<cfg::Block>,
    HashPtr<Ptr<cfg::Block>>,
    equal_to<Ptr<cfg::Block>>,
    allocator<Ptr<cfg::Block>>,
    Ptr<Ptr<cfg::Block>>,
    HashTableBlockBlock,
>;

pub type HashTableEmplaceUniqueClosureVoidVoid = HashTableEmplaceUniqueClosure<
    Ptr<rt::c_void>,
    HashPtr<Ptr<rt::c_void>>,
    equal_to<Ptr<rt::c_void>>,
    allocator<Ptr<rt::c_void>>,
    Ptr<Ptr<rt::c_void>>,
    HashTableVoidVoid,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureHeapObjectHandle = HashTableEmplaceUniqueClosure<
    Handle_2<HeapObject>,
    HandleHash<HeapObject>,
    HandleEqualTo<HeapObject>,
    allocator<Handle_2<HeapObject>>,
    Ptr<Handle_2<HeapObject>>,
    HashTableHeapObjectHandle,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureDeoptFrame = HashTableEmplaceUniqueClosure<
    Ptr<DeoptFrame>,
    HashPtr<Ptr<DeoptFrame>>,
    equal_to<Ptr<DeoptFrame>>,
    allocator<Ptr<DeoptFrame>>,
    Ptr<Ptr<DeoptFrame>>,
    HashTableDeoptFrame,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureVirtualObject = HashTableEmplaceUniqueClosure<
    Ptr<VirtualObject>,
    HashPtr<Ptr<VirtualObject>>,
    equal_to<Ptr<VirtualObject>>,
    allocator<Ptr<VirtualObject>>,
    Ptr<Ptr<VirtualObject>>,
    HashTableVirtualObjectVirtualObject,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosurePropertyAccessTarget = HashTableEmplaceUniqueClosure<
    __hash_value_type<PropertyAccessTarget, PropertyAccessInfo>,
    UnorderedMapHasherPropertyAccessInfo,
    UnorderedMapEqualPropertyAccessInfo,
    ZoneAllocator<pair<PropertyAccessTarget, PropertyAccessInfo>>,
    pair<PropertyAccessTarget, PropertyAccessInfo>,
    HashTablePropertyAccessInfo,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureRpoNumber = HashTableEmplaceUniqueClosure<
    __hash_value_type<RpoNumber, ZoneVector<GapJumpRecordRecord>>,
    UnorderedMapHasherGapJumpRecordRecord,
    UnorderedMapEqualGapJumpRecordRecord,
    ZoneAllocator<pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>>,
    pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>,
    HashTableGapJumpRecordRecord,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32HashValueTypeVariable = HashTableEmplaceUniqueClosure<
    __hash_value_type<i32, Variable>,
    UnorderedMapHasherVariable,
    UnorderedMapEqualVariable,
    ZoneAllocator<pair<i32, Variable>>,
    pair<i32, Variable>,
    HashTableVariable,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32MoveVariable = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, Variable>,
    UnorderedMapHasherVariable,
    UnorderedMapEqualVariable,
    ZoneAllocator<pair<i32, Variable>>,
    tuple_1<Ptr<i32>>,
    tuple_0,
    HashTableVariable,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureShufflePackNode = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<OpIndex, ZoneVector<Ptr<ShufflePackNode>>>,
    UnorderedMapHasherShufflePackNode,
    UnorderedMapEqualShufflePackNode,
    ZoneAllocator<pair<OpIndex, ZoneVector<Ptr<ShufflePackNode>>>>,
    Ptr<OpIndex>,
    ZoneVector<Ptr<ShufflePackNode>>,
    HashTableShufflePackNode,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureMap = HashTableEmplaceUniqueClosure<
    __hash_value_type<Tagged<Map>, JSObjectFieldStats>,
    UnorderedMapHasherMap,
    UnorderedMapEqualMap,
    allocator<pair<Tagged<Map>, JSObjectFieldStats>>,
    pair<Tagged<Map>, JSObjectFieldStats>,
    HashTableJSObjectFieldStats,
>;

pub type HashTableEmplaceUniqueClosureI32TupleI32 = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, i32>,
    UnorderedMapHasherI32I32,
    UnorderedMapEqualI32I32,
    allocator<pair<i32, i32>>,
    tuple_1<Ptr<i32>>,
    tuple_0,
    HashTableI32I32Allocator,
>;

pub type HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair = HashTableEmplaceUniqueClosure<
    __hash_value_type<i32, i32>,
    UnorderedMapHasherI32I32,
    UnorderedMapEqualI32I32,
    allocator<pair<i32, i32>>,
    Ptr<pair<i32, i32>>,
    HashTableI32I32Allocator,
>;

pub type HashTableEmplaceUniqueClosureI32HashValueTypeI32 = HashTableEmplaceUniqueClosure<
    __hash_value_type<i32, i32>,
    UnorderedMapHasherI32I32,
    UnorderedMapEqualI32I32,
    allocator<pair<i32, i32>>,
    pair<i32, i32>,
    HashTableI32I32Allocator,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureEphemeronHashTable = HashTableEmplaceUniqueClosure<
    __hash_value_type<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>,
    UnorderedMapHasherEphemeronHashTable,
    UnorderedMapEqualEphemeronHashTable,
    allocator<pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>>,
    pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>,
    HashTableI32FlatHashSet,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32FlatHashSet = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>,
    UnorderedMapHasherEphemeronHashTable,
    UnorderedMapEqualEphemeronHashTable,
    allocator<pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>>,
    Ptr<Tagged<EphemeronHashTable>>,
    FlatHashSetI32Allocator,
    HashTableI32FlatHashSet,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureU32HashValueTypeVariableTrackerState = HashTableEmplaceUniqueClosure<
    __hash_value_type<u32, VariableTrackerState>,
    UnorderedMapHasherVariableTrackerState,
    UnorderedMapEqualVariableTrackerState,
    ZoneAllocator<pair<u32, VariableTrackerState>>,
    pair<u32, VariableTrackerState>,
    HashTableVariableTrackerState,
>;

#[cfg(feature = "unittests")]
pub type HashTableEmplaceUniqueClosureNodeType = HashTableEmplaceUniqueClosure<
    NodeType,
    crate::test_::unittests::copies::lib::functional::HashNodeType,
    equal_to<u32>,
    allocator<u32>,
    Ptr<NodeType>,
    __hash_table<NodeType, crate::test_::unittests::copies::lib::functional::HashNodeType, equal_to<u32>>,
>;

pub type HashTableEmplaceUniqueClosureU32TupleU32 = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<u32, u32>,
    UnorderedMapHasherU32U32,
    UnorderedMapEqualU32U32,
    allocator<pair<u32, u32>>,
    tuple_1<Ptr<u32>>,
    tuple_0,
    HashTableU32U32,
>;

pub type HashTableEmplaceUniqueClosureU32RefU32 = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<u32, u32>,
    UnorderedMapHasherU32U32,
    UnorderedMapEqualU32U32,
    allocator<pair<u32, u32>>,
    Ptr<u32>,
    Ptr<u32>,
    HashTableU32U32,
>;

pub type HashTableEmplaceUniqueClosureU32HashValueTypeU32 = HashTableEmplaceUniqueClosure<
    __hash_value_type<u32, u32>,
    UnorderedMapHasherU32U32,
    UnorderedMapEqualU32U32,
    allocator<pair<u32, u32>>,
    pair<u32, u32>,
    HashTableU32U32,
>;

#[cfg(feature = "unittests")]
pub type HashTableEmplaceUniqueClosureU32MoveBranchHintMap = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<u32, BranchHintMap>,
    UnorderedMapHasherBranchHintMap,
    UnorderedMapEqualBranchHintMap,
    allocator<pair<u32, BranchHintMap>>,
    tuple_1<Ptr<u32>>,
    tuple_0,
    HashTableBranchHintMap,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureBranchHintMap = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<u32, BranchHintMap>,
    UnorderedMapHasherBranchHintMap,
    UnorderedMapEqualBranchHintMap,
    allocator<pair<u32, BranchHintMap>>,
    Ptr<u32>,
    BranchHintMap,
    HashTableBranchHintMap,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureOpIndexZoneAllocator = HashTableEmplaceUniqueClosure<
    OpIndex,
    hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<OpIndex>,
    Ptr<OpIndex>,
    HashTableOpIndexOpIndexZoneAllocator,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNativeModule = HashTableEmplaceUniqueClosure<
    Ptr<NativeModule>,
    HashPtr<Ptr<NativeModule>>,
    equal_to<Ptr<NativeModule>>,
    allocator<Ptr<NativeModule>>,
    Ptr<Ptr<NativeModule>>,
    HashTableNativeModule,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32TupleValue = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, Global<v8_value::Value>>,
    UnorderedMapHasherValueGlobal,
    UnorderedMapEqualValueGlobal,
    allocator<pair<i32, Global<v8_value::Value>>>,
    tuple_1<Ptr<i32>>,
    tuple_0,
    HashTableValue,
>;

pub type HashTableEmplaceUniqueClosureUsizeUsize = HashTableEmplaceUniqueClosure<
    usize,
    functional::hash<usize>,
    equal_to<usize>,
    allocator<usize>,
    Ptr<usize>,
    HashTableUsizeUsize,
>;

pub type HashTableEmplaceUniqueClosureUsizeUsize_2 = HashTableEmplaceUniqueClosure<
    usize,
    functional::hash<usize>,
    equal_to<usize>,
    allocator<usize>,
    usize,
    HashTableUsizeUsize,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureAsyncCompileJob = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeAsyncCompileJob,
    UnorderedMapHasherAsyncCompileJob,
    UnorderedMapEqualAsyncCompileJob,
    allocator<PairAsyncCompileJobConst>,
    tuple_1<Ptr<Ptr<AsyncCompileJob>>>,
    tuple_0,
    __hash_table<
        HashValueTypeAsyncCompileJob,
        UnorderedMapHasherAsyncCompileJob,
        UnorderedMapEqualAsyncCompileJob,
        PairAsyncCompileJobConst,
    >,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureString16TupleValue = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeValue,
    UnorderedMapHasherValueUniquePtr,
    UnorderedMapEqualValueUniquePtr,
    allocator<PairString16ConstValue>,
    tuple_1<Ptr<String16>>,
    tuple_0,
    __hash_table<
        HashValueTypeValue,
        UnorderedMapHasherValueUniquePtr,
        UnorderedMapEqualValueUniquePtr,
        PairString16ConstValue,
    >,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureStringMoveFlag = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeFlag,
    UnorderedMapHasherI8CharTraitsFlag,
    UnorderedMapEqualI8CharTraitsFlag,
    allocator<PairStringBasicStringFlag>,
    tuple_1<Ptr<string>>,
    tuple_0,
    __hash_table<
        HashValueTypeFlag,
        UnorderedMapHasherI8CharTraitsFlag,
        UnorderedMapEqualI8CharTraitsFlag,
        PairStringBasicStringFlag,
    >,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureStackEntryWrapperCacheKey = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>,
    UnorderedMapHasherWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
    UnorderedMapEqualWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
    allocator<pair<StackEntryWrapperCacheKey, weak_ptr<WasmWrapperHandle>>>,
    tuple_1<Ptr<StackEntryWrapperCacheKey>>,
    tuple_0,
    HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNodeNodeZoneAllocator = HashTableEmplaceUniqueClosure<
    Ptr<Node>,
    hash<Ptr<Node>>,
    equal_to<Ptr<Node>>,
    ZoneAllocator<Ptr<Node>>,
    Ptr<Ptr<Node>>,
    HashTableNodeNodeZoneAllocator,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureWasmMemoryAddress = HashTableEmplaceUniqueClosure<
    __hash_value_type<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>,
    UnorderedMapHasherOpIndexSnapshotTableKey,
    UnorderedMapEqualOpIndexSnapshotTableKey,
    ZoneAllocator<pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>>,
    pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>,
    HashTableOpIndexSnapshotTableKey,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureStringHashValueType = HashTableEmplaceUniqueClosure<
    __hash_value_type<Handle_2<String>, Handle<Object>>,
    UnorderedMapHasherString,
    UnorderedMapEqualString,
    ZoneAllocatorStringPair,
    pair<Handle_2<String>, Handle_2<Cell>>,
    HashTableObjectString,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureV8RuntimeAgentImpl = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Ptr<V8RuntimeAgentImpl>, i32>,
    UnorderedMapHasherI32V8RuntimeAgentImpl,
    UnorderedMapEqualI32V8RuntimeAgentImpl,
    allocator<pair<Ptr<V8RuntimeAgentImpl>, i32>>,
    tuple_1<Ptr<Ptr<V8RuntimeAgentImpl>>>,
    tuple_0,
    HashTableI32V8RuntimeAgentImpl,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureCluster = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<Builtin, Ptr<Cluster>>,
    UnorderedMapHasherCluster,
    UnorderedMapEqualCluster,
    allocator<pair<Builtin, Ptr<Cluster>>>,
    Ptr<Builtin>,
    Ptr<Cluster>,
    HashTableCluster,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureBuiltinTupleCluster = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Builtin, Ptr<Cluster>>,
    UnorderedMapHasherCluster,
    UnorderedMapEqualCluster,
    allocator<pair<Builtin, Ptr<Cluster>>>,
    tuple_1<Ptr<i32>>,
    tuple_0,
    HashTableCluster,
>;

#[cfg(feature = "redline")]
pub type HashTableEmplaceUniqueClosureStatementVector = HashTableEmplaceUniqueClosure<
    Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    HashPtr<Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>>,
    equal_to<Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>>,
    allocator<Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>>,
    Ptr<Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>>,
    HashTableStatementVector,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureString16TupleI32UnorderedSet = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<String16, UnorderedSetI32EqualTo>,
    UnorderedMapHasherI32UnorderedSet,
    UnorderedMapEqualI32UnorderedSet,
    allocator<pair<String16, UnorderedSetI32EqualTo>>,
    tuple_1<Ptr<String16>>,
    tuple_0,
    HashTableI32UnorderedSet,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNodeNodeHashCode = HashTableEmplaceUniqueClosure<
    Ptr<Node>,
    NodeHashCode,
    NodeEquals,
    ZoneAllocator<Ptr<Node>>,
    Ptr<Ptr<Node>>,
    HashTableZoneAllocator<Ptr<Node>, NodeHashCode, NodeEquals, Ptr<Node>>,
>;

#[cfg(feature = "redline")]
pub type HashTableEmplaceUniqueClosureStringView = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<string_view, BindingInfo>,
    UnorderedMapHasherI8CharTraitsStringView,
    UnorderedMapEqualI8CharTraitsStringView,
    allocator<pair<string_view, BindingInfo>>,
    tuple_1<Ptr<string_view>>,
    tuple_1<Ptr<BindingInfo>>,
    HashTableBindingInfo,
>;

pub type HashTableEmplaceUniqueClosureStringTupleUsize = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<string, usize>,
    UnorderedMapHasherI8CharTraitsUsize,
    UnorderedMapEqualI8CharTraitsUsize,
    allocator<pair<string, usize>>,
    tuple_1<Ptr<string>>,
    tuple_0,
    HashTableUsizeString,
>;

pub type HashTableEmplaceUniqueClosureUsizeString = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<string, usize>,
    UnorderedMapHasherI8CharTraitsUsize,
    UnorderedMapEqualI8CharTraitsUsize,
    allocator<pair<string, usize>>,
    string,
    usize,
    HashTableUsizeString,
>;

pub type HashTableEmplaceUniqueClosureStringBasicString = HashTableEmplaceUniqueClosure<
    string,
    HashBasicString,
    equal_to<string>,
    allocator<string>,
    Ptr<string>,
    __hash_table<string, HashBasicString, equal_to<string>>,
>;

pub type HashTableEmplaceUniqueClosureStringBasicStringBasicString = HashTableEmplaceUniqueClosure<
    string,
    HashBasicString,
    equal_to<string>,
    allocator<string>,
    string,
    __hash_table<string, HashBasicString, equal_to<string>>,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureMutablePageMove = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Ptr<MutablePage>, isize>,
    UnorderedMapHasherIsize,
    UnorderedMapEqualIsize,
    allocator<pair<Ptr<MutablePage>, isize>>,
    tuple_1<Ptr<Ptr<MutablePage>>>,
    tuple_0,
    HashTableIsizeMutablePage,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureFeedbackSource = HashTableEmplaceUniqueClosure<
    __hash_value_type<FeedbackSource, Ptr<ProcessedFeedback>>,
    UnorderedMapHasherProcessedFeedback,
    UnorderedMapEqualProcessedFeedback,
    ZoneAllocator<pair<FeedbackSource, Ptr<ProcessedFeedback>>>,
    pair<FeedbackSource, Ptr<ProcessedFeedback>>,
    HashTableProcessedFeedback,
>;

pub type HashTableEmplaceUniqueClosureI32TupleI32Vector = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeI32VectorI32,
    UnorderedMapHasherI32VectorI32,
    UnorderedMapEqualI32VectorI32,
    allocator<PairI32ConstI32Vector>,
    tuple_1<Ptr<i32>>,
    tuple_0,
    __hash_table<
        HashValueTypeI32VectorI32,
        UnorderedMapHasherI32VectorI32,
        UnorderedMapEqualI32VectorI32,
        PairI32ConstI32Vector,
    >,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureBytecode = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeBytecodeSequenceNode,
    UnorderedMapHasherBytecodeSequenceNode,
    UnorderedMapEqualBytecodeSequenceNode,
    allocator<PairBytecodeConst>,
    tuple_1<Ptr<Bytecode>>,
    tuple_0,
    __hash_table<
        HashValueTypeBytecodeSequenceNode,
        UnorderedMapHasherBytecodeSequenceNode,
        UnorderedMapEqualBytecodeSequenceNode,
        PairBytecodeConst,
    >,
>;

pub type HashTableEmplaceUniqueClosureUsizeTupleI8 = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeI8,
    UnorderedMapHasherI8Array,
    UnorderedMapEqualI8Array,
    allocator<PairUsizeConstI8>,
    tuple_1<Ptr<usize>>,
    tuple_0,
    __hash_table<HashValueTypeI8, UnorderedMapHasherI8Array, UnorderedMapEqualI8Array, PairUsizeConstI8>,
>;

pub type HashTableEmplaceUniqueClosureUsizeHashValueTypeI8 = HashTableEmplaceUniqueClosure<
    HashValueTypeI8,
    UnorderedMapHasherI8Array,
    UnorderedMapEqualI8Array,
    allocator<PairUsizeConstI8>,
    PairUsizeConstI8,
    __hash_table<HashValueTypeI8, UnorderedMapHasherI8Array, UnorderedMapEqualI8Array, PairUsizeConstI8>,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureConstant = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<i32, Constant>,
    UnorderedMapHasherConstant,
    UnorderedMapEqualConstant,
    ZoneAllocator<pair<i32, Constant>>,
    Ptr<i32>,
    Ptr<Constant>,
    HashTableConstant,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureStringTupleLocalLabel = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<string, optional_2<Ptr<Binding<LocalLabel>>>>,
    UnorderedMapHasherI8CharTraitsLocalLabel,
    UnorderedMapEqualI8CharTraitsLocalLabel,
    AllocatorStringPairLocalLabel,
    tuple_1<Ptr<string>>,
    tuple_0,
    HashTableLocalLabel,
>;

pub type HashTableEmplaceUniqueClosureUsizeHashValueTypeUsize = HashTableEmplaceUniqueClosure<
    __hash_value_type<usize, usize>,
    UnorderedMapHasherUsizeUsize,
    UnorderedMapEqualUsizeUsize,
    allocator<pair<usize, usize>>,
    pair<usize, usize>,
    HashTableUsizeUsizeHashValueType,
>;

pub type HashTableEmplaceUniqueClosureUsizeTupleUsize = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<usize, usize>,
    UnorderedMapHasherUsizeUsize,
    UnorderedMapEqualUsizeUsize,
    allocator<pair<usize, usize>>,
    tuple_1<Ptr<usize>>,
    tuple_0,
    HashTableUsizeUsizeHashValueType,
>;

pub type HashTableEmplaceUniqueClosureUsizeRef = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<usize, usize>,
    UnorderedMapHasherUsizeUsize,
    UnorderedMapEqualUsizeUsize,
    allocator<pair<usize, usize>>,
    Ptr<usize>,
    Ptr<usize>,
    HashTableUsizeUsizeHashValueType,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureString16TupleI32Pair = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<String16, VectorI32PairI32>,
    UnorderedMapHasherI32Pair,
    UnorderedMapEqualI32Pair,
    allocator<pair<String16, VectorI32PairI32>>,
    tuple_1<Ptr<String16>>,
    tuple_0,
    HashTableI32Pair,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32PairTuple = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<pair<i32, i8>, Ptr<Node>>,
    UnorderedMapHasherI8I32,
    UnorderedMapEqualI8I32,
    ZoneAllocatorI32Pair,
    tuple_1<Ptr<pair<i32, i8>>>,
    tuple_0,
    HashTableNodeI32Pair,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureStringStringHandleHash = HashTableEmplaceUniqueClosure<
    Handle_2<String>,
    StringHandleHash,
    StringHandleEqual,
    ZoneAllocator<Handle_2<String>>,
    Ptr<Handle_2<String>>,
    HashTableStringStringHandleHash,
>;

pub type HashTableEmplaceUniqueClosureVoidPtr = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<Ptr<rt::c_void>, Ptr<Ptr<rt::c_void>>>,
    UnorderedMapHasherVoidPtr,
    UnorderedMapEqualVoidPtr,
    allocator<pair<Ptr<rt::c_void>, Ptr<Ptr<rt::c_void>>>>,
    Ptr<Ptr<rt::c_void>>,
    Ptr<Ptr<Ptr<rt::c_void>>>,
    HashTableVoidPtr,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureTypeVectorType = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<TypeVector, Ptr<Type>>,
    UnorderedMapHasherTypeType,
    UnorderedMapEqualTypeType,
    allocator<pair<TypeVector, Ptr<Type>>>,
    tuple_1<Ptr<TypeVector>>,
    tuple_0,
    HashTableType,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureExpression = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Ptr<Expression>, Ptr<Identifier>>,
    UnorderedMapHasherIdentifier,
    UnorderedMapEqualIdentifier,
    allocator<pair<Ptr<Expression>, Ptr<Identifier>>>,
    tuple_1<Ptr<Ptr<Expression>>>,
    tuple_0,
    HashTableIdentifierExpression,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureAllocationObserver = HashTableEmplaceUniqueClosure<
    Ptr<AllocationObserver>,
    HashPtr<Ptr<AllocationObserver>>,
    equal_to<Ptr<AllocationObserver>>,
    allocator<Ptr<AllocationObserver>>,
    Ptr<Ptr<AllocationObserver>>,
    HashTableAllocationObserver,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureWasmCode = HashTableEmplaceUniqueClosure<
    Ptr<WasmCode>,
    HashPtr<Ptr<WasmCode>>,
    equal_to<Ptr<WasmCode>>,
    allocator<Ptr<WasmCode>>,
    Ptr<WasmCode>,
    HashTableWasmCode,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureWasmCode_2 = HashTableEmplaceUniqueClosure<
    Ptr<WasmCode>,
    HashPtr<Ptr<WasmCode>>,
    equal_to<Ptr<WasmCode>>,
    allocator<Ptr<WasmCode>>,
    Ptr<Ptr<WasmCode>>,
    HashTableWasmCode,
>;

#[cfg(feature = "unittests")]
pub type HashTableEmplaceUniqueClosurePtrrtcvoid = HashTableEmplaceUniqueClosure_2<
    HashValueTypeCrashKeyStoreEntry,
    UnorderedMapHasherI8CharTraitsCrashKeyStoreEntry,
    UnorderedMapEqualI8CharTraitsCrashKeyStoreEntry,
    allocator<PairStringBasicStringCrashKeyStoreEntry>,
    Ptr<Ptr<i8>>,
    Ptr<rt::c_void>,
    __hash_table<
        HashValueTypeCrashKeyStoreEntry,
        UnorderedMapHasherI8CharTraitsCrashKeyStoreEntry,
        UnorderedMapEqualI8CharTraitsCrashKeyStoreEntry,
        PairStringBasicStringCrashKeyStoreEntry,
    >,
>;

pub type HashTableEmplaceUniqueClosureI32Ptr = HashTableEmplaceUniqueClosure<
    Ptr<i32>,
    HashPtr<Ptr<i32>>,
    equal_to<Ptr<i32>>,
    allocator<Ptr<i32>>,
    Ptr<Ptr<i32>>,
    HashTableI32Ptr,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureDeclarable = HashTableEmplaceUniqueClosure<
    __hash_value_type<Ptr<Declarable>, usize>,
    UnorderedMapHasherUsizeDeclarable,
    UnorderedMapEqualUsizeDeclarable,
    allocator<pair<Ptr<Declarable>, usize>>,
    pair<Ptr<Declarable>, usize>,
    HashTableUsizeDeclarable,
>;

pub type HashTableEmplaceUniqueClosureVoidUsize = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<usize, Ptr<rt::c_void>>,
    UnorderedMapHasherVoidUsize,
    UnorderedMapEqualVoidUsize,
    allocator<pair<usize, Ptr<rt::c_void>>>,
    Ptr<usize>,
    Ptr<Ptr<rt::c_void>>,
    HashTableVoidUsize,
>;

#[cfg(feature = "shell")]
pub type HashTableEmplaceUniqueClosureDynamicImportData = HashTableEmplaceUniqueClosure<
    Ptr<DynamicImportData>,
    HashPtr<Ptr<DynamicImportData>>,
    equal_to<Ptr<DynamicImportData>>,
    allocator<Ptr<DynamicImportData>>,
    Ptr<Ptr<DynamicImportData>>,
    HashTableDynamicImportData,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureDeoptFrameMove = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Ptr<DeoptFrame>, i32>,
    UnorderedMapHasherI32DeoptFrame,
    UnorderedMapEqualI32DeoptFrame,
    allocator<pair<Ptr<DeoptFrame>, i32>>,
    tuple_1<Ptr<Ptr<DeoptFrame>>>,
    tuple_0,
    HashTableI32DeoptFrame,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureOpIndexMove = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<OpIndex, ValueType>,
    UnorderedMapHasherValueType,
    UnorderedMapEqualValueType,
    ZoneAllocator<pair<OpIndex, ValueType>>,
    tuple_1<Ptr<OpIndex>>,
    tuple_0,
    HashTableValueType,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureStringTupleDeclarable = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeDeclarable,
    UnorderedMapHasherI8CharTraitsDeclarable,
    UnorderedMapEqualI8CharTraitsDeclarable,
    allocator<PairStringBasicStringDeclarable>,
    tuple_1<Ptr<string>>,
    tuple_0,
    __hash_table<
        HashValueTypeDeclarable,
        UnorderedMapHasherI8CharTraitsDeclarable,
        UnorderedMapEqualI8CharTraitsDeclarable,
        PairStringBasicStringDeclarable,
    >,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureIsolateTupleWasmGCForegroundTask = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Ptr<Isolate>, Ptr<WasmGCForegroundTask>>,
    UnorderedMapHasherWasmGCForegroundTask,
    UnorderedMapEqualWasmGCForegroundTask,
    allocator<pair<Ptr<Isolate>, Ptr<WasmGCForegroundTask>>>,
    tuple_1<Ptr<Ptr<Isolate>>>,
    tuple_0,
    HashTableWasmGCForegroundTask,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32MoveObject = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, Handle<Object>>,
    UnorderedMapHasherObject,
    UnorderedMapEqualObject,
    allocator<pair<i32, Handle<Object>>>,
    tuple_1<Ptr<i32>>,
    tuple_0,
    HashTableObjectI32,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureString16TupleI32Vector = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeI32VectorString16,
    UnorderedMapHasherI32VectorString16,
    UnorderedMapEqualI32VectorString16,
    allocator<PairString16ConstI32>,
    tuple_1<Ptr<String16>>,
    tuple_0,
    __hash_table<
        HashValueTypeI32VectorString16,
        UnorderedMapHasherI32VectorString16,
        UnorderedMapEqualI32VectorString16,
        PairString16ConstI32,
    >,
>;

#[cfg(feature = "unittests")]
pub type HashTableEmplaceUniqueClosureScriptType = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<ScriptType, i32>,
    UnorderedMapHasherI32ScriptType,
    UnorderedMapEqualI32ScriptType,
    allocator<pair<ScriptType, i32>>,
    tuple_1<Ptr<ScriptType>>,
    tuple_0,
    HashTableI32ScriptType,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureSourceTextModule = HashTableEmplaceUniqueClosure<
    Tagged<SourceTextModule>,
    ModuleHash,
    equal_to<Tagged<SourceTextModule>>,
    ZoneAllocator<Tagged<SourceTextModule>>,
    Ptr<Tagged<SourceTextModule>>,
    HashTableSourceTextModule,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32UnorderedMap = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<Builtin, UnorderedMapBuiltin>,
    UnorderedMapHasherI32UnorderedMap,
    UnorderedMapEqualI32UnorderedMap,
    allocator<pair<Builtin, UnorderedMapBuiltin>>,
    Ptr<Builtin>,
    UnorderedMapBuiltin,
    HashTableI32UnorderedMap,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureCallProbabilities = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<Builtin, CallProbabilities>,
    UnorderedMapHasherCallProbabilities,
    UnorderedMapEqualCallProbabilities,
    allocator<pair<Builtin, CallProbabilities>>,
    Ptr<Builtin>,
    CallProbabilities,
    HashTableCallProbabilities,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32HashValueTypeV8DebuggerBarrier = HashTableEmplaceUniqueClosure<
    __hash_value_type<i32, weak_ptr<V8DebuggerBarrier>>,
    UnorderedMapHasherV8DebuggerBarrier,
    UnorderedMapEqualV8DebuggerBarrier,
    allocator<pair<i32, weak_ptr<V8DebuggerBarrier>>>,
    pair<i32, weak_ptr<V8DebuggerBarrier>>,
    HashTableV8DebuggerBarrier,
>;

pub type HashTableEmplaceUniqueClosureStr = HashTableEmplaceUniqueClosure<
    Ptr<i8>,
    HashPtr<Ptr<i8>>,
    equal_to<Ptr<i8>>,
    allocator<Ptr<i8>>,
    Ptr<i8>,
    HashTableStrStr,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureCanonicalSingletonGroup = HashTableEmplaceUniqueClosure<
    CanonicalSingletonGroup,
    hash<CanonicalSingletonGroup>,
    equal_to<CanonicalSingletonGroup>,
    allocator<CanonicalSingletonGroup>,
    Ptr<CanonicalSingletonGroup>,
    HashTableCanonicalSingletonGroup,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32TupleString16 = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, String16>,
    UnorderedMapHasherString16,
    UnorderedMapEqualString16,
    allocator<pair<i32, String16>>,
    tuple_1<Ptr<i32>>,
    tuple_0,
    HashTableString16,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureLoadOp = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Ptr<LoadOp>, Ptr<Simd128ReplaceLaneOp>>,
    UnorderedMapHasherSimd128ReplaceLaneOp,
    UnorderedMapEqualSimd128ReplaceLaneOp,
    ZoneAllocator<pair<Ptr<LoadOp>, Ptr<Simd128ReplaceLaneOp>>>,
    tuple_1<Ptr<Ptr<LoadOp>>>,
    tuple_0,
    HashTableSimd128ReplaceLaneOp,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureBasicBlockTupleNodeBase = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeNodeBase,
    UnorderedMapHasherNodeBase,
    UnorderedMapEqualNodeBase,
    allocator<PairBasicBlockConstNodeBase>,
    tuple_1<Ptr<Ptr<BasicBlock>>>,
    tuple_0,
    __hash_table<
        HashValueTypeNodeBase,
        UnorderedMapHasherNodeBase,
        UnorderedMapEqualNodeBase,
        PairBasicBlockConstNodeBase,
    >,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureVoidHashValueTypeBackingStore = HashTableEmplaceUniqueClosure<
    __hash_value_type<Ptr<rt::c_void>, weak_ptr<BackingStore>>,
    UnorderedMapHasherBackingStore,
    UnorderedMapEqualBackingStore,
    allocator<pair<Ptr<rt::c_void>, weak_ptr<BackingStore>>>,
    pair<Ptr<rt::c_void>, weak_ptr<BackingStore>>,
    HashTableBackingStore,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureObject = HashTableEmplaceUniqueClosure<
    TaggedObject,
    ObjectHasher,
    equal_to<TaggedObject>,
    allocator<TaggedObject>,
    TaggedObject,
    __hash_table<TaggedObject, ObjectHasher, equal_to<TaggedObject>>,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32HashValueTypeValueNode = HashTableEmplaceUniqueClosure<
    __hash_value_type<i32, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>,
    UnorderedMapHasherValueNode,
    UnorderedMapEqualValueNode,
    ZoneAllocatorI32ValueNode,
    pair<i32, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>,
    HashTableValueNode,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureOperation = HashTableEmplaceUniqueClosure<
    Ptr<Operation>,
    hash<Ptr<Operation>>,
    equal_to<Ptr<Operation>>,
    ZoneAllocator<Ptr<Operation>>,
    Ptr<Operation>,
    HashTableOperation,
>;

#[cfg(feature = "redline")]
pub type HashTableEmplaceUniqueClosureStringTupleAction = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<string, Action>,
    UnorderedMapHasherI8CharTraitsAction,
    UnorderedMapEqualI8CharTraitsAction,
    allocator<pair<string, Action>>,
    tuple_1<Ptr<string>>,
    tuple_0,
    HashTableAction,
>;

pub type HashTableEmplaceUniqueClosureStringMoveBool = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<string, bool>,
    UnorderedMapHasherI8CharTraitsBool,
    UnorderedMapEqualI8CharTraitsBool,
    allocator<pair<string, bool>>,
    tuple_1<Ptr<string>>,
    tuple_0,
    HashTableBoolString,
>;

pub type HashTableEmplaceUniqueClosureStringHashValueTypeI8 = HashTableEmplaceUniqueClosure<
    __hash_value_type<string, bool>,
    UnorderedMapHasherI8CharTraitsBool,
    UnorderedMapEqualI8CharTraitsBool,
    allocator<pair<string, bool>>,
    pair<Ptr<i8>, bool>,
    HashTableBoolString,
>;

pub type HashTableEmplaceUniqueClosureVoidHashValueTypeUsize = HashTableEmplaceUniqueClosure<
    __hash_value_type<Ptr<rt::c_void>, usize>,
    UnorderedMapHasherUsizeVoid,
    UnorderedMapEqualUsizeVoid,
    allocator<pair<Ptr<rt::c_void>, usize>>,
    pair<Ptr<rt::c_void>, usize>,
    HashTableUsizeVoid,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureOpIndexTuple = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<OpIndex, Ptr<PackNode>>,
    UnorderedMapHasherPackNode,
    UnorderedMapEqualPackNode,
    ZoneAllocator<pair<OpIndex, Ptr<PackNode>>>,
    tuple_1<Ptr<OpIndex>>,
    tuple_0,
    HashTablePackNode,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32HashValueTypeV8ConsoleMessageStorage = HashTableEmplaceUniqueClosure<
    HashValueTypeV8ConsoleMessageStorage,
    UnorderedMapHasherV8ConsoleMessageStorage,
    UnorderedMapEqualV8ConsoleMessageStorage,
    allocator<PairI32ConstV8ConsoleMessageStorage>,
    PairI32ConstV8ConsoleMessageStorage,
    __hash_table<
        HashValueTypeV8ConsoleMessageStorage,
        UnorderedMapHasherV8ConsoleMessageStorage,
        UnorderedMapEqualV8ConsoleMessageStorage,
        PairI32ConstV8ConsoleMessageStorage,
    >,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureHeapObjectTaggedKeyEqualSafe = HashTableEmplaceUniqueClosure<
    TaggedHeapObject,
    ObjectHasher,
    KeyEqualSafe,
    allocator<TaggedHeapObject>,
    Ptr<TaggedHeapObject>,
    __hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureClassType = HashTableEmplaceUniqueClosure<
    Ptr<ClassType>,
    HashPtr<Ptr<ClassType>>,
    equal_to<Ptr<ClassType>>,
    allocator<Ptr<ClassType>>,
    Ptr<ClassType>,
    HashTableClassType,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureModule = HashTableEmplaceUniqueClosure<
    Handle_2<Module>,
    ModuleHandleHash,
    ModuleHandleEqual,
    ZoneAllocator<Handle_2<Module>>,
    Handle_2<Module>,
    HashTableModule,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureModuleHandle_2 = HashTableEmplaceUniqueClosure<
    Handle_2<Module>,
    ModuleHandleHash,
    ModuleHandleEqual,
    ZoneAllocator<Handle_2<Module>>,
    Ptr<Handle_2<Module>>,
    HashTableModule,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureBuiltin = HashTableEmplaceUniqueClosure<
    i32,
    HashBuiltin,
    equal_to<i32>,
    allocator<i32>,
    Ptr<i32>,
    __hash_table<Builtin, HashBuiltin, equal_to<i32>>,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureInstanceType = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<InstanceType, UnorderedMapI32String>,
    UnorderedMapHasherStringUnorderedMap,
    UnorderedMapEqualStringUnorderedMap,
    allocator<pair<InstanceType, UnorderedMapI32String>>,
    tuple_1<Ptr<u16>>,
    tuple_0,
    HashTableStringUnorderedMap,
>;

pub type HashTableEmplaceUniqueClosureU32I32 =
    HashTableEmplaceUniqueClosure<u32, functional::hash<u32>, equal_to<u32>, allocator<u32>, Ptr<i32>, HashTableU32>;

pub type HashTableEmplaceUniqueClosureU32U32 =
    HashTableEmplaceUniqueClosure<u32, functional::hash<u32>, equal_to<u32>, allocator<u32>, Ptr<u32>, HashTableU32>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNodeVector = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<Ptr<Node>, NodeVector>,
    UnorderedMapHasherNodeVector,
    UnorderedMapEqualNodeVector,
    ZoneAllocator<pair<Ptr<Node>, NodeVector>>,
    Ptr<Ptr<Node>>,
    NodeVector,
    HashTableNodeVector,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureModuleTypeIndex = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<FunctionSig, ModuleTypeIndex>,
    UnorderedMapHasherFunctionSig,
    UnorderedMapEqualFunctionSig,
    ZoneAllocator<pair<FunctionSig, ModuleTypeIndex>>,
    Ptr<FunctionSig>,
    Ptr<ModuleTypeIndex>,
    HashTableModuleTypeIndex,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureZone = HashTableEmplaceUniqueClosure<
    Ptr<Zone>,
    HashPtr<Ptr<Zone>>,
    equal_to<Ptr<Zone>>,
    allocator<Ptr<Zone>>,
    Ptr<Ptr<Zone>>,
    HashTableZone,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureMemoryChunk = HashTableEmplaceUniqueClosure<
    Ptr<MemoryChunk>,
    HashMemoryChunk,
    equal_to<Ptr<MemoryChunk>>,
    allocator<Ptr<MemoryChunk>>,
    Ptr<MemoryChunk>,
    __hash_table<Ptr<MemoryChunk>, HashMemoryChunk, equal_to<Ptr<MemoryChunk>>>,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32TupleNode = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, Ptr<Node>>,
    UnorderedMapHasherNodeI32,
    UnorderedMapEqualNodeI32,
    ZoneAllocator<pair<i32, Ptr<Node>>>,
    tuple_1<Ptr<i32>>,
    tuple_0,
    HashTableNodeI32ZoneAllocator,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureProfileStackTrace = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<i32, ProfileStackTrace>,
    UnorderedMapHasherProfileStackTrace,
    UnorderedMapEqualProfileStackTrace,
    allocator<pair<i32, ProfileStackTrace>>,
    Ptr<i32>,
    ProfileStackTrace,
    HashTableProfileStackTrace,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureString16Move = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<String16, Ptr<PropertyPreview>>,
    UnorderedMapHasherPropertyPreview,
    UnorderedMapEqualPropertyPreview,
    allocator<pair<String16, Ptr<PropertyPreview>>>,
    tuple_1<Ptr<String16>>,
    tuple_0,
    HashTablePropertyPreview,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNodeTupleBool = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Ptr<Node>, bool>,
    UnorderedMapHasherBool,
    UnorderedMapEqualBool,
    ZoneAllocator<pair<Ptr<Node>, bool>>,
    tuple_1<Ptr<Ptr<Node>>>,
    tuple_0,
    HashTableBoolNode,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNodeNodeAllocator = HashTableEmplaceUniqueClosure<
    Ptr<Node>,
    HashPtr<Ptr<Node>>,
    equal_to<Ptr<Node>>,
    allocator<Ptr<Node>>,
    Ptr<Node>,
    HashTableNodeNodeAllocator,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNodeNodeAllocator_2 = HashTableEmplaceUniqueClosure<
    Ptr<Node>,
    HashPtr<Ptr<Node>>,
    equal_to<Ptr<Node>>,
    allocator<Ptr<Node>>,
    Ptr<Ptr<Node>>,
    HashTableNodeNodeAllocator,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNativeContextTagInfoHeapObjectRef = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<TaggedHeapObject, NativeContextTagInfo>,
    UnorderedMapHasherHeapObjectTaggedNativeContextTagInfo,
    UnorderedMapEqualHeapObjectTaggedNativeContextTagInfo,
    allocator<pair<TaggedHeapObject, NativeContextTagInfo>>,
    Ptr<TaggedHeapObject>,
    NativeContextTagInfo,
    HashTableNativeContextTagInfo,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNativeContextTagInfoHeapObject = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<TaggedHeapObject, NativeContextTagInfo>,
    UnorderedMapHasherHeapObjectTaggedNativeContextTagInfo,
    UnorderedMapEqualHeapObjectTaggedNativeContextTagInfo,
    allocator<pair<TaggedHeapObject, NativeContextTagInfo>>,
    TaggedHeapObject,
    NativeContextTagInfo,
    HashTableNativeContextTagInfo,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNativeContextTagInfoJSPrototype = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<TaggedHeapObject, NativeContextTagInfo>,
    UnorderedMapHasherHeapObjectTaggedNativeContextTagInfo,
    UnorderedMapEqualHeapObjectTaggedNativeContextTagInfo,
    allocator<pair<TaggedHeapObject, NativeContextTagInfo>>,
    TaggedUnion<JSPrototype>,
    NativeContextTagInfo,
    HashTableNativeContextTagInfo,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosurePageMemoryRegion = HashTableEmplaceUniqueClosure_2<
    HashValueTypePageMemoryRegion,
    UnorderedMapHasherPageMemoryRegion,
    UnorderedMapEqualPageMemoryRegion,
    allocator<PairPageMemoryRegionConst>,
    Ptr<PageMemoryRegion>,
    unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>>,
    __hash_table<
        HashValueTypePageMemoryRegion,
        UnorderedMapHasherPageMemoryRegion,
        UnorderedMapEqualPageMemoryRegion,
        PairPageMemoryRegionConst,
    >,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureBlockHashValueTypeIterationCount = HashTableEmplaceUniqueClosure<
    __hash_value_type<Ptr<Block>, IterationCount>,
    UnorderedMapHasherIterationCount,
    UnorderedMapEqualIterationCount,
    ZoneAllocator<pair<Ptr<Block>, IterationCount>>,
    pair<Ptr<Block>, IterationCount>,
    HashTableIterationCount,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureSimd128ReplaceLaneOp = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Ptr<Simd128ReplaceLaneOp>, OpIndex>,
    UnorderedMapHasherOpIndexSimd128ReplaceLaneOp,
    UnorderedMapEqualOpIndexSimd128ReplaceLaneOp,
    ZoneAllocator<pair<Ptr<Simd128ReplaceLaneOp>, OpIndex>>,
    tuple_1<Ptr<Ptr<Simd128ReplaceLaneOp>>>,
    tuple_0,
    HashTableOpIndexSimd128ReplaceLaneOp,
>;

pub type HashTableEmplaceUniqueClosureU32RefUsize = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<usize, u32>,
    UnorderedMapHasherU32Usize,
    UnorderedMapEqualU32Usize,
    allocator<pair<usize, u32>>,
    usize,
    Ptr<u32>,
    HashTableU32Usize,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32TupleI32UnorderedMap = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeI32UnorderedMap,
    UnorderedMapHasherI32UnorderedMapUniquePtr,
    UnorderedMapEqualI32UnorderedMapUniquePtr,
    allocator<PairI32ConstI32UnorderedMap>,
    tuple_1<Ptr<i32>>,
    tuple_0,
    __hash_table<
        HashValueTypeI32UnorderedMap,
        UnorderedMapHasherI32UnorderedMapUniquePtr,
        UnorderedMapEqualI32UnorderedMapUniquePtr,
        PairI32ConstI32UnorderedMap,
    >,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32HashValueTypeI32UnorderedMap = HashTableEmplaceUniqueClosure<
    HashValueTypeI32UnorderedMap,
    UnorderedMapHasherI32UnorderedMapUniquePtr,
    UnorderedMapEqualI32UnorderedMapUniquePtr,
    allocator<PairI32ConstI32UnorderedMap>,
    PairI32ConstI32UnorderedMap,
    __hash_table<
        HashValueTypeI32UnorderedMap,
        UnorderedMapHasherI32UnorderedMapUniquePtr,
        UnorderedMapEqualI32UnorderedMapUniquePtr,
        PairI32ConstI32UnorderedMap,
    >,
>;

#[cfg(feature = "testing")]
pub type HashTableEmplaceUniqueClosureWasmOpcode = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<WasmOpcode, InstructionStatisticsEntry>,
    UnorderedMapHasherInstructionStatisticsEntry,
    UnorderedMapEqualInstructionStatisticsEntry,
    allocator<pair<WasmOpcode, InstructionStatisticsEntry>>,
    tuple_1<Ptr<u32>>,
    tuple_0,
    HashTableInstructionStatisticsEntry,
>;

pub type HashTableEmplaceUniqueClosureUsizeI32 = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<i32, usize>,
    UnorderedMapHasherUsizeI32,
    UnorderedMapEqualUsizeI32,
    allocator<pair<i32, usize>>,
    Ptr<i32>,
    usize,
    HashTableUsizeI32,
>;

pub type HashTableEmplaceUniqueClosureUsizeHashValueTypeString = HashTableEmplaceUniqueClosure<
    __hash_value_type<usize, string>,
    UnorderedMapHasherStringBasicString,
    UnorderedMapEqualStringBasicString,
    allocator<pair<usize, string>>,
    pair<usize, string>,
    HashTableStringBasicStringUsize,
>;

#[cfg(feature = "redline")]
pub type HashTableEmplaceUniqueClosureIdentifier = HashTableEmplaceUniqueClosure<
    Ptr<ast::Identifier>,
    HashPtr<Ptr<ast::Identifier>>,
    equal_to<Ptr<ast::Identifier>>,
    allocator<Ptr<ast::Identifier>>,
    Ptr<Ptr<ast::Identifier>>,
    HashTableIdentifierIdentifier,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureUsizeRefTuple = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<usize, Global<Context>>,
    UnorderedMapHasherContext,
    UnorderedMapEqualContext,
    allocator<pair<usize, Global<Context>>>,
    tuple_1<Ptr<usize>>,
    tuple_2<Ptr<Ptr<v8_isolate::Isolate>>, Ptr<Local<Context>>>,
    HashTableContext,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureAbstractCode = HashTableEmplaceUniqueClosure_2<
    pair<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>>,
    EnumerateCompiledFunctionsClosure,
    EqualToSharedFunctionInfo,
    AllocatorSharedFunctionInfoTagged,
    Ptr<Tagged<SharedFunctionInfo>>,
    Ptr<Tagged<AbstractCode>>,
    HashTableAbstractCode,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureThreadId = HashTableEmplaceUniqueClosure<
    __hash_value_type<ThreadId, Ptr<PerIsolateThreadData>>,
    UnorderedMapHasherPerIsolateThreadData,
    UnorderedMapEqualPerIsolateThreadData,
    allocator<pair<ThreadId, Ptr<PerIsolateThreadData>>>,
    pair<ThreadId, Ptr<PerIsolateThreadData>>,
    HashTablePerIsolateThreadData,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureIsolateInfo = HashTableEmplaceUniqueClosure_2<
    HashValueTypeIsolateInfo,
    UnorderedMapHasherIsolateInfo,
    UnorderedMapEqualIsolateInfo,
    allocator<PairIsolateConstIsolateInfo>,
    Ptr<Ptr<Isolate>>,
    unique_ptr<IsolateInfo, default_delete<IsolateInfo>>,
    __hash_table<
        HashValueTypeIsolateInfo,
        UnorderedMapHasherIsolateInfo,
        UnorderedMapEqualIsolateInfo,
        PairIsolateConstIsolateInfo,
    >,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureIsolateTupleIsolateInfo = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeIsolateInfo,
    UnorderedMapHasherIsolateInfo,
    UnorderedMapEqualIsolateInfo,
    allocator<PairIsolateConstIsolateInfo>,
    tuple_1<Ptr<Ptr<Isolate>>>,
    tuple_0,
    __hash_table<
        HashValueTypeIsolateInfo,
        UnorderedMapHasherIsolateInfo,
        UnorderedMapEqualIsolateInfo,
        PairIsolateConstIsolateInfo,
    >,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureBasicBlockTupleBlock = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Ptr<BasicBlock>, Ptr<Block>>,
    UnorderedMapHasherBlock,
    UnorderedMapEqualBlock,
    ZoneAllocator<pair<Ptr<BasicBlock>, Ptr<Block>>>,
    tuple_1<Ptr<Ptr<BasicBlock>>>,
    tuple_0,
    HashTableBlockBasicBlock,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureBlockBasicBlock = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<Ptr<BasicBlock>, Ptr<Block>>,
    UnorderedMapHasherBlock,
    UnorderedMapEqualBlock,
    ZoneAllocator<pair<Ptr<BasicBlock>, Ptr<Block>>>,
    Ptr<Ptr<BasicBlock>>,
    Ptr<Block>,
    HashTableBlockBasicBlock,
>;

pub type HashTableEmplaceUniqueClosureIsize = HashTableEmplaceUniqueClosure<
    isize,
    functional::hash<isize>,
    equal_to<isize>,
    allocator<isize>,
    isize,
    HashTableIsizeIsize,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureWeakPtr = HashTableEmplaceUniqueClosure<
    Ptr<WeakPtr>,
    HashPtr<Ptr<WeakPtr>>,
    equal_to<Ptr<WeakPtr>>,
    allocator<Ptr<WeakPtr>>,
    Ptr<WeakPtr>,
    HashTableWeakPtr,
>;

#[cfg(feature = "testing")]
pub type HashTableEmplaceUniqueClosureUsizeMove = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<usize, CallReaction>,
    UnorderedMapHasherCallReaction,
    UnorderedMapEqualCallReaction,
    allocator<pair<usize, CallReaction>>,
    tuple_1<Ptr<usize>>,
    tuple_0,
    HashTableCallReaction,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureHeapObjectRef = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<TaggedHeapObject, TaggedHeapObject>,
    UnorderedMapHasherHeapObjectTaggedHeapObject,
    UnorderedMapEqualHeapObjectTaggedHeapObject,
    allocator<pair<TaggedHeapObject, TaggedHeapObject>>,
    Ptr<TaggedHeapObject>,
    Ptr<TaggedHeapObject>,
    HashTableHeapObjectTagged,
>;

#[cfg(feature = "unittests")]
pub type HashTableEmplaceUniqueClosureMockJobHandle = HashTableEmplaceUniqueClosure<
    Ptr<wasm_metrics_unittest::MockPlatformMockJobHandle>,
    HashPtr<Ptr<wasm_metrics_unittest::MockPlatformMockJobHandle>>,
    equal_to<Ptr<wasm_metrics_unittest::MockPlatformMockJobHandle>>,
    allocator<Ptr<wasm_metrics_unittest::MockPlatformMockJobHandle>>,
    Ptr<wasm_metrics_unittest::MockPlatformMockJobHandle>,
    HashTableMockJobHandle,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureField = HashTableEmplaceUniqueClosure<
    __hash_value_type<Ptr<Field>, usize>,
    UnorderedMapHasherUsizeField,
    UnorderedMapEqualUsizeField,
    allocator<pair<Ptr<Field>, usize>>,
    pair<Ptr<Field>, usize>,
    HashTableUsizeField,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureHeapObjectTuple = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Handle_2<HeapObject>, usize>,
    UnorderedMapHasherHeapObjectHandle,
    UnorderedMapEqualHeapObjectHandle,
    allocator<pair<Handle_2<HeapObject>, usize>>,
    tuple_1<Ptr<Handle_2<HeapObject>>>,
    tuple_0,
    HashTableUsizeHeapObject,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureBasicBlockTupleGeneratorSplitEdge = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeGeneratorSplitEdge,
    UnorderedMapHasherGeneratorSplitEdge,
    UnorderedMapEqualGeneratorSplitEdge,
    allocator<PairBasicBlockConstGeneratorSplitEdge>,
    tuple_1<Ptr<Ptr<BasicBlock>>>,
    tuple_0,
    __hash_table<
        HashValueTypeGeneratorSplitEdge,
        UnorderedMapHasherGeneratorSplitEdge,
        UnorderedMapEqualGeneratorSplitEdge,
        PairBasicBlockConstGeneratorSplitEdge,
    >,
>;

pub type HashTableEmplaceUniqueClosureU32Vector = HashTableEmplaceUniqueClosure_2<
    HashValueTypeU32,
    UnorderedMapHasherU32Vector,
    UnorderedMapEqualU32Vector,
    allocator<PairU32ConstU32>,
    Ptr<i32>,
    vector<u32, allocator<u32>>,
    __hash_table<HashValueTypeU32, UnorderedMapHasherU32Vector, UnorderedMapEqualU32Vector, PairU32ConstU32>,
>;

pub type HashTableEmplaceUniqueClosureU32MoveU32 = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeU32,
    UnorderedMapHasherU32Vector,
    UnorderedMapEqualU32Vector,
    allocator<PairU32ConstU32>,
    tuple_1<Ptr<u32>>,
    tuple_0,
    __hash_table<HashValueTypeU32, UnorderedMapHasherU32Vector, UnorderedMapEqualU32Vector, PairU32ConstU32>,
>;

#[cfg(feature = "unittests")]
pub type HashTableEmplaceUniqueClosureOpIndexAllocator = HashTableEmplaceUniqueClosure<
    OpIndex,
    hash<OpIndex>,
    equal_to<OpIndex>,
    allocator<OpIndex>,
    Ptr<OpIndex>,
    HashTableOpIndexOpIndexAllocator,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureU8 = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<Ptr<WasmCode>, UniqueArray<u8>>,
    UnorderedMapHasherU8,
    UnorderedMapEqualU8,
    allocator<pair<Ptr<WasmCode>, UniqueArray<u8>>>,
    Ptr<Ptr<WasmCode>>,
    UniqueArray<u8>,
    HashTableU8,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNativeModuleMoveWeakScriptHandle = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeWeakScriptHandle,
    UnorderedMapHasherWeakScriptHandle,
    UnorderedMapEqualWeakScriptHandle,
    allocator<PairNativeModuleConstWeakScriptHandle>,
    tuple_1<Ptr<Ptr<NativeModule>>>,
    tuple_0,
    __hash_table<
        HashValueTypeWeakScriptHandle,
        UnorderedMapHasherWeakScriptHandle,
        UnorderedMapEqualWeakScriptHandle,
        PairNativeModuleConstWeakScriptHandle,
    >,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNodeBaseAllocator = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Ptr<NodeBase>, Ptr<BasicBlock>>,
    UnorderedMapHasherBasicBlockNodeBase,
    UnorderedMapEqualBasicBlockNodeBase,
    allocator<pair<Ptr<NodeBase>, Ptr<BasicBlock>>>,
    tuple_1<Ptr<Ptr<NodeBase>>>,
    tuple_0,
    HashTableBasicBlockNodeBase,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureString16TupleScript = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<String16, UniquePtrScript>,
    UnorderedMapHasherScript,
    UnorderedMapEqualScript,
    allocator<pair<String16, UniquePtrScript>>,
    tuple_1<Ptr<String16>>,
    tuple_0,
    HashTableScript,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNativeModuleMoveCodeToLogPerModule = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Ptr<NativeModule>, CodeToLogPerModule>,
    UnorderedMapHasherCodeToLogPerModule,
    UnorderedMapEqualCodeToLogPerModule,
    allocator<pair<Ptr<NativeModule>, CodeToLogPerModule>>,
    tuple_1<Ptr<Ptr<NativeModule>>>,
    tuple_0,
    HashTableCodeToLogPerModule,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureFunctionTypeFeedback = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<u32, FunctionTypeFeedback>,
    UnorderedMapHasherFunctionTypeFeedback,
    UnorderedMapEqualFunctionTypeFeedback,
    allocator<pair<u32, FunctionTypeFeedback>>,
    Ptr<u32>,
    FunctionTypeFeedback,
    HashTableFunctionTypeFeedback,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureU32MoveFunctionTypeFeedback = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<u32, FunctionTypeFeedback>,
    UnorderedMapHasherFunctionTypeFeedback,
    UnorderedMapEqualFunctionTypeFeedback,
    allocator<pair<u32, FunctionTypeFeedback>>,
    tuple_1<Ptr<u32>>,
    tuple_0,
    HashTableFunctionTypeFeedback,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureU32TupleCharacterRange = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<u32, Ptr<ZoneList<CharacterRange>>>,
    UnorderedMapHasherCharacterRange,
    UnorderedMapEqualCharacterRange,
    ZoneAllocator<pair<u32, Ptr<ZoneList<CharacterRange>>>>,
    tuple_1<Ptr<u32>>,
    tuple_0,
    HashTableCharacterRange,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureCanonicalGroup = HashTableEmplaceUniqueClosure<
    CanonicalGroup,
    hash<CanonicalGroup>,
    equal_to<CanonicalGroup>,
    allocator<CanonicalGroup>,
    Ptr<CanonicalGroup>,
    HashTableCanonicalGroup,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureClassTypeTuple = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Ptr<ClassType>, Ptr<InstanceTypeTree>>,
    UnorderedMapHasherInstanceTypeTree,
    UnorderedMapEqualInstanceTypeTree,
    allocator<pair<Ptr<ClassType>, Ptr<InstanceTypeTree>>>,
    tuple_1<Ptr<Ptr<ClassType>>>,
    tuple_0,
    HashTableInstanceTypeTree,
>;

#[cfg(feature = "redline")]
pub type HashTableEmplaceUniqueClosureStatement = HashTableEmplaceUniqueClosure<
    Ptr<Statement>,
    HashPtr<Ptr<Statement>>,
    equal_to<Ptr<Statement>>,
    allocator<Ptr<Statement>>,
    Ptr<Ptr<Statement>>,
    HashTableStatement,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureCallProbability = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<Builtin, CallProbability>,
    UnorderedMapHasherCallProbability,
    UnorderedMapEqualCallProbability,
    allocator<pair<Builtin, CallProbability>>,
    Ptr<Builtin>,
    Ptr<CallProbability>,
    HashTableCallProbability,
>;

#[cfg(feature = "shell")]
pub type HashTableEmplaceUniqueClosureModuleGlobal = HashTableEmplaceUniqueClosure<
    __hash_value_type<Global<v8_script::Module>, string>,
    UnorderedMapHasherModuleGlobal,
    UnorderedMapEqualModuleGlobal,
    allocator<pair<Global<v8_script::Module>, string>>,
    pair<Global<v8_script::Module>, string>,
    HashTableStringBasicStringModule,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureImportWrapperCacheKey = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>,
    UnorderedMapHasherWasmWrapperHandleWeakPtrImportWrapperCacheKey,
    UnorderedMapEqualWasmWrapperHandleWeakPtrImportWrapperCacheKey,
    allocator<pair<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>>,
    tuple_1<Ptr<ImportWrapperCacheKey>>,
    tuple_0,
    HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureEvaluateCallback = HashTableEmplaceUniqueClosure<
    shared_ptr<EvaluateCallback>,
    HashSharedPtr<shared_ptr<EvaluateCallback>>,
    equal_to<shared_ptr<EvaluateCallback>>,
    allocator<shared_ptr<EvaluateCallback>>,
    Ptr<shared_ptr<EvaluateCallback>>,
    HashTableEvaluateCallback,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureBasicBlock = HashTableEmplaceUniqueClosure<
    Ptr<BasicBlock>,
    HashPtr<Ptr<BasicBlock>>,
    equal_to<Ptr<BasicBlock>>,
    allocator<Ptr<BasicBlock>>,
    Ptr<Ptr<BasicBlock>>,
    HashTableBasicBlockBasicBlock,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureBasicBlockTupleBasicBlock = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Ptr<BasicBlock>, Ptr<BasicBlock>>,
    UnorderedMapHasherBasicBlockBasicBlock,
    UnorderedMapEqualBasicBlockBasicBlock,
    allocator<pair<Ptr<BasicBlock>, Ptr<BasicBlock>>>,
    tuple_1<Ptr<Ptr<BasicBlock>>>,
    tuple_0,
    HashTableBasicBlockBasicBlockHashValueType,
>;

#[cfg(feature = "unittests")]
pub type HashTableEmplaceUniqueClosureCanonicalTypeIndex = HashTableEmplaceUniqueClosure<
    CanonicalTypeIndex,
    hash<CanonicalTypeIndex>,
    equal_to<CanonicalTypeIndex>,
    allocator<CanonicalTypeIndex>,
    Ptr<CanonicalTypeIndex>,
    HashTableCanonicalTypeIndex,
>;

#[cfg(feature = "builtins")]
pub type HashTableEmplaceUniqueClosureStringTupleProfileDataFromFileInternal = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<string, ProfileDataFromFileInternal>,
    UnorderedMapHasherI8CharTraitsProfileDataFromFileInternal,
    UnorderedMapEqualI8CharTraitsProfileDataFromFileInternal,
    allocator<pair<string, ProfileDataFromFileInternal>>,
    tuple_1<Ptr<string>>,
    tuple_0,
    HashTableProfileDataFromFileInternal,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32MoveI32 = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, MapV8InspectorSessionImpl>,
    UnorderedMapHasherI32Map,
    UnorderedMapEqualI32Map,
    allocator<pair<i32, MapV8InspectorSessionImpl>>,
    tuple_1<Ptr<i32>>,
    tuple_0,
    HashTableI32Map,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureSampler = HashTableEmplaceUniqueClosure_2<
    HashValueTypeSampler,
    UnorderedMapHasherSampler,
    UnorderedMapEqualSampler,
    allocator<PairI32ConstSampler>,
    Ptr<i32>,
    vector<Ptr<Sampler>, allocator<Ptr<Sampler>>>,
    __hash_table<HashValueTypeSampler, UnorderedMapHasherSampler, UnorderedMapEqualSampler, PairI32ConstSampler>,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureBlockHashValueTypeLoopInfo = HashTableEmplaceUniqueClosure<
    __hash_value_type<Ptr<Block>, LoopFinderLoopInfo>,
    UnorderedMapHasherLoopInfo,
    UnorderedMapEqualLoopInfo,
    ZoneAllocator<pair<Ptr<Block>, LoopFinderLoopInfo>>,
    pair<Ptr<Block>, LoopFinderLoopInfo>,
    HashTableLoopInfo,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureAsyncStackTrace = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<i32, weak_ptr<AsyncStackTrace>>,
    UnorderedMapHasherAsyncStackTraceI32,
    UnorderedMapEqualAsyncStackTraceI32,
    allocator<pair<i32, weak_ptr<AsyncStackTrace>>>,
    Ptr<i32>,
    Ptr<shared_ptr<AsyncStackTrace>>,
    HashTableAsyncStackTraceI32,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureString16 = HashTableEmplaceUniqueClosure<
    String16,
    HashString16,
    equal_to<String16>,
    allocator<String16>,
    Ptr<String16>,
    __hash_table<String16, HashString16, equal_to<String16>>,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureJSDispatchHandleTuple = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<JSDispatchHandle, u32>,
    UnorderedMapHasherU32JSDispatchHandle,
    UnorderedMapEqualU32JSDispatchHandle,
    allocator<pair<JSDispatchHandle, u32>>,
    tuple_1<Ptr<JSDispatchHandle>>,
    tuple_0,
    HashTableU32JSDispatchHandle,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureJSDispatchHandleU32 = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<JSDispatchHandle, u32>,
    UnorderedMapHasherU32JSDispatchHandle,
    UnorderedMapEqualU32JSDispatchHandle,
    allocator<pair<JSDispatchHandle, u32>>,
    tuple_1<Ptr<JSDispatchHandle>>,
    tuple_1<Ptr<u32>>,
    HashTableU32JSDispatchHandle,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32RefBuiltin = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<Builtin, u32>,
    UnorderedMapHasherU32Builtin,
    UnorderedMapEqualU32Builtin,
    allocator<pair<i32, u32>>,
    Ptr<Builtin>,
    Ptr<i32>,
    HashTableU32Builtin,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureBuiltinTupleU32 = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Builtin, u32>,
    UnorderedMapHasherU32Builtin,
    UnorderedMapEqualU32Builtin,
    allocator<pair<i32, u32>>,
    tuple_1<Ptr<i32>>,
    tuple_0,
    HashTableU32Builtin,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureIsolateMove = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Ptr<Isolate>, PerIsolateDebugData>,
    UnorderedMapHasherPerIsolateDebugData,
    UnorderedMapEqualPerIsolateDebugData,
    allocator<pair<Ptr<Isolate>, PerIsolateDebugData>>,
    tuple_1<Ptr<Ptr<Isolate>>>,
    tuple_0,
    HashTablePerIsolateDebugData,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureStringTupleLocalValue = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<string, optional_2<Ptr<Binding<LocalValue>>>>,
    UnorderedMapHasherI8CharTraitsLocalValue,
    UnorderedMapEqualI8CharTraitsLocalValue,
    AllocatorStringPairLocalValue,
    tuple_1<Ptr<string>>,
    tuple_0,
    HashTableLocalValue,
>;

pub type HashTableEmplaceUniqueClosureBranchHint = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<u32, BranchHint>,
    UnorderedMapHasherBranchHint,
    UnorderedMapEqualBranchHint,
    allocator<pair<u32, BranchHint>>,
    Ptr<u32>,
    Ptr<BranchHint>,
    HashTableBranchHint,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32HashValueTypeV8DebuggerId = HashTableEmplaceUniqueClosure<
    __hash_value_type<i32, V8DebuggerId>,
    UnorderedMapHasherV8DebuggerId,
    UnorderedMapEqualV8DebuggerId,
    allocator<pair<i32, V8DebuggerId>>,
    pair<i32, V8DebuggerId>,
    HashTableV8DebuggerId,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureString16TupleV8DebuggerScript = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<String16, shared_ptr<V8DebuggerScript>>,
    UnorderedMapHasherV8DebuggerScript,
    UnorderedMapEqualV8DebuggerScript,
    allocator<pair<String16, shared_ptr<V8DebuggerScript>>>,
    tuple_1<Ptr<String16>>,
    tuple_0,
    HashTableV8DebuggerScript,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureCodeEntryAndPosition = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<CodeEntryAndPosition, Ptr<ProfileNode>>,
    UnorderedMapHasherProfileNode,
    UnorderedMapEqualProfileNode,
    allocator<pair<CodeEntryAndPosition, Ptr<ProfileNode>>>,
    tuple_1<Ptr<CodeEntryAndPosition>>,
    tuple_0,
    HashTableProfileNode,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32MoveScopeInfo = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, Tagged<ScopeInfo>>,
    UnorderedMapHasherScopeInfoTagged,
    UnorderedMapEqualScopeInfoTagged,
    allocator<pair<i32, Tagged<ScopeInfo>>>,
    tuple_1<Ptr<i32>>,
    tuple_0,
    HashTableScopeInfoTagged,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureStrRef = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<TaggedHeapObject, Ptr<i8>>,
    UnorderedMapHasherHeapObjectTaggedStr,
    UnorderedMapEqualHeapObjectTaggedStr,
    allocator<pair<TaggedHeapObject, Ptr<i8>>>,
    TaggedHeapObject,
    Ptr<Ptr<i8>>,
    HashTableStrHeapObject,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureStackFrame = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<CachedStackFrameKey, weak_ptr<StackFrame>>,
    UnorderedMapHasherStackFrame,
    UnorderedMapEqualStackFrame,
    allocator<pair<CachedStackFrameKey, weak_ptr<StackFrame>>>,
    Ptr<CachedStackFrameKey>,
    Ptr<shared_ptr<StackFrame>>,
    HashTableStackFrame,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32MoveScheduleGraphNode = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, Ptr<ScheduleGraphNode>>,
    UnorderedMapHasherScheduleGraphNode,
    UnorderedMapEqualScheduleGraphNode,
    ZoneAllocator<pair<i32, Ptr<ScheduleGraphNode>>>,
    tuple_1<Ptr<i32>>,
    tuple_0,
    HashTableScheduleGraphNode,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureU32HashValueTypeVirtualObject = HashTableEmplaceUniqueClosure<
    __hash_value_type<u32, Ptr<escape_analysis::VirtualObject>>,
    UnorderedMapHasherVirtualObject,
    UnorderedMapEqualVirtualObject,
    ZoneAllocator<pair<u32, Ptr<escape_analysis::VirtualObject>>>,
    pair<u32, Ptr<escape_analysis::VirtualObject>>,
    HashTableVirtualObjectU32,
>;

pub type HashTableEmplaceUniqueClosureInlineCacheState = HashTableEmplaceUniqueClosure<
    InlineCacheState,
    functional::hash<InlineCacheState>,
    equal_to<InlineCacheState>,
    allocator<InlineCacheState>,
    Ptr<InlineCacheState>,
    HashTableInlineCacheState,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureHeapObjectHashValueType = HashTableEmplaceUniqueClosure<
    __hash_value_type<TaggedHeapObject, Tagged<Map>>,
    UnorderedMapHasherHeapObjectTaggedMap,
    UnorderedMapEqualHeapObjectTaggedMap,
    allocator<pair<TaggedHeapObject, Tagged<Map>>>,
    pair<TaggedHeapObject, Tagged<Map>>,
    HashTableMap,
>;

#[cfg(feature = "unittests")]
pub type HashTableEmplaceUniqueClosureHeapEntry = HashTableEmplaceUniqueClosure<
    Ptr<HeapEntry>,
    HashPtr<Ptr<HeapEntry>>,
    equal_to<Ptr<HeapEntry>>,
    allocator<Ptr<HeapEntry>>,
    Ptr<HeapEntry>,
    HashTableHeapEntry,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureVirtualObjectTuple = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Ptr<VirtualObject>, i32>,
    UnorderedMapHasherI32VirtualObject,
    UnorderedMapEqualI32VirtualObject,
    allocator<pair<Ptr<VirtualObject>, i32>>,
    tuple_1<Ptr<Ptr<VirtualObject>>>,
    tuple_0,
    HashTableI32VirtualObject,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureTypeVectorCallable = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<TypeVector, Ptr<Callable>>,
    UnorderedMapHasherTypeCallable,
    UnorderedMapEqualTypeCallable,
    allocator<pair<TypeVector, Ptr<Callable>>>,
    tuple_1<Ptr<TypeVector>>,
    tuple_0,
    HashTableCallable,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureIsizeTuple = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<isize, Ptr<Node>>,
    UnorderedMapHasherNodeIsize,
    UnorderedMapEqualNodeIsize,
    ZoneAllocator<pair<isize, Ptr<Node>>>,
    tuple_1<Ptr<isize>>,
    tuple_0,
    HashTableNodeIsizeZoneAllocator,
>;

pub type HashTableEmplaceUniqueClosureI32PairMove = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<pair<i32, i32>, i32>,
    UnorderedMapHasherI32I32Pair,
    UnorderedMapEqualI32I32Pair,
    AllocatorI32PairI32I32,
    tuple_1<Ptr<pair<i32, i32>>>,
    tuple_0,
    HashTableI32I32Pair,
>;

pub type HashTableEmplaceUniqueClosureVoidTupleVoid = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Ptr<rt::c_void>, Ptr<rt::c_void>>,
    UnorderedMapHasherVoidVoid,
    UnorderedMapEqualVoidVoid,
    allocator<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>,
    tuple_1<Ptr<Ptr<rt::c_void>>>,
    tuple_0,
    HashTableVoidVoidHashValueType,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNodeTupleI32 = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Ptr<Node>, i32>,
    UnorderedMapHasherI32Node,
    UnorderedMapEqualI32Node,
    ZoneAllocator<pair<Ptr<Node>, i32>>,
    tuple_1<Ptr<Ptr<Node>>>,
    tuple_0,
    HashTableI32Node,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureHeapObjectTaggedHeapObject = HashTableEmplaceUniqueClosure<
    TaggedHeapObject,
    ObjectHasher,
    equal_to<TaggedHeapObject>,
    allocator<TaggedHeapObject>,
    Ptr<TaggedHeapObject>,
    __hash_table<TaggedHeapObject, ObjectHasher, equal_to<TaggedHeapObject>>,
>;

pub type HashTableEmplaceUniqueClosureBuiltinSet = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<i32, SetI32AllocatorI32>,
    UnorderedMapHasherBuiltin,
    UnorderedMapEqualBuiltin,
    allocator<pair<i32, SetI32AllocatorI32>>,
    Ptr<i32>,
    SetI32AllocatorI32,
    HashTableBuiltin,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32TupleScopeInfo = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, Handle_2<ScopeInfo>>,
    UnorderedMapHasherScopeInfoHandle,
    UnorderedMapEqualScopeInfoHandle,
    allocator<pair<i32, Handle_2<ScopeInfo>>>,
    tuple_1<Ptr<i32>>,
    tuple_0,
    HashTableScopeInfoHandle,
>;

pub type HashTableEmplaceUniqueClosureI32 =
    HashTableEmplaceUniqueClosure<i32, functional::hash<i32>, equal_to<i32>, allocator<i32>, i32, HashTableI32I32>;

pub type HashTableEmplaceUniqueClosureI32_2 =
    HashTableEmplaceUniqueClosure<i32, functional::hash<i32>, equal_to<i32>, allocator<i32>, Ptr<i32>, HashTableI32I32>;

#[cfg(feature = "unittests")]
pub type HashTableEmplaceUniqueClosureStringTupleCachedKey = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<string, CachedKey>,
    UnorderedMapHasherI8CharTraitsCachedKey,
    UnorderedMapEqualI8CharTraitsCachedKey,
    allocator<pair<string, CachedKey>>,
    tuple_1<Ptr<string>>,
    tuple_0,
    HashTableCachedKey,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureSerializerReference = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<Ptr<rt::c_void>, SerializerReference>,
    UnorderedMapHasherSerializerReference,
    UnorderedMapEqualSerializerReference,
    allocator<pair<Ptr<rt::c_void>, SerializerReference>>,
    Ptr<Ptr<rt::c_void>>,
    Ptr<SerializerReference>,
    HashTableSerializerReference,
>;

pub type HashTableEmplaceUniqueClosureUsizeTupleUsizeVector = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeUsizeUsize,
    UnorderedMapHasherUsizeVectorUsize,
    UnorderedMapEqualUsizeVectorUsize,
    allocator<PairUsizeConstUsize>,
    tuple_1<Ptr<usize>>,
    tuple_0,
    __hash_table<
        HashValueTypeUsizeUsize,
        UnorderedMapHasherUsizeVectorUsize,
        UnorderedMapEqualUsizeVectorUsize,
        PairUsizeConstUsize,
    >,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureValueNode = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<tuple_3<Ptr<ValueNode>>, Ptr<maglev_ir::Node>>,
    UnorderedMapHasherI32ValueNode,
    UnorderedMapEqualI32ValueNode,
    ZoneAllocator<pair<tuple_3<Ptr<ValueNode>>, Ptr<maglev_ir::Node>>>,
    tuple_1<Ptr<tuple_3<Ptr<ValueNode>>>>,
    tuple_0,
    HashTableNodeValueNode,
>;

pub type HashTableEmplaceUniqueClosureUsizePtr = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<u32, Ptr<usize>>,
    UnorderedMapHasherUsizePtr,
    UnorderedMapEqualUsizePtr,
    allocator<pair<u32, Ptr<usize>>>,
    i32,
    Ptr<Ptr<usize>>,
    HashTableUsizePtr,
>;

#[cfg(feature = "unittests")]
pub type HashTableEmplaceUniqueClosureMockJobHandle_2 = HashTableEmplaceUniqueClosure<
    Ptr<MockPlatformMockJobHandle>,
    HashPtr<Ptr<MockPlatformMockJobHandle>>,
    equal_to<Ptr<MockPlatformMockJobHandle>>,
    allocator<Ptr<MockPlatformMockJobHandle>>,
    Ptr<MockPlatformMockJobHandle>,
    HashTableMockJobHandle_2,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureCodeEntry = HashTableEmplaceUniqueClosure<
    Ptr<CodeEntry>,
    CodeEntryHasher,
    CodeEntryEquals,
    allocator<Ptr<CodeEntry>>,
    Ptr<Ptr<CodeEntry>>,
    __hash_table<Ptr<CodeEntry>, CodeEntryHasher, CodeEntryEquals>,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32HashValueTypeOpIndex = HashTableEmplaceUniqueClosure<
    __hash_value_type<i32, DoublyThreadedList<SnapshotTableKeyOpIndex_2, OffsetListTraits>>,
    UnorderedMapHasherOpIndexDoublyThreadedList,
    UnorderedMapEqualOpIndexDoublyThreadedList,
    ZoneAllocatorI32OpIndex_2,
    pair<i32, DoublyThreadedList<SnapshotTableKeyOpIndex_2, OffsetListTraits>>,
    HashTableOpIndexDoublyThreadedList,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureSamplingHeapProfilerSample = HashTableEmplaceUniqueClosure_2<
    HashValueTypeSamplingHeapProfilerSample,
    UnorderedMapHasherSamplingHeapProfilerSample,
    UnorderedMapEqualSamplingHeapProfilerSample,
    allocator<PairSamplingHeapProfilerSampleConst>,
    Ptr<SamplingHeapProfilerSample>,
    unique_ptr<SamplingHeapProfilerSample, default_delete<SamplingHeapProfilerSample>>,
    __hash_table<
        HashValueTypeSamplingHeapProfilerSample,
        UnorderedMapHasherSamplingHeapProfilerSample,
        UnorderedMapEqualSamplingHeapProfilerSample,
        PairSamplingHeapProfilerSampleConst,
    >,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNativeModuleTupleWasmCode = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeWasmCode,
    UnorderedMapHasherWasmCode,
    UnorderedMapEqualWasmCode,
    allocator<PairNativeModuleConstWasmCode>,
    tuple_1<Ptr<Ptr<NativeModule>>>,
    tuple_0,
    __hash_table<
        HashValueTypeWasmCode,
        UnorderedMapHasherWasmCode,
        UnorderedMapEqualWasmCode,
        PairNativeModuleConstWasmCode,
    >,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureCallable = HashTableEmplaceUniqueClosure<
    __hash_value_type<Ptr<Callable>, usize>,
    UnorderedMapHasherUsizeCallable,
    UnorderedMapEqualUsizeCallable,
    allocator<pair<Ptr<Callable>, usize>>,
    pair<Ptr<Callable>, usize>,
    HashTableUsizeCallable,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureUnionType = HashTableEmplaceUniqueClosure<
    UnionType,
    hash<UnionType>,
    equal_to<UnionType>,
    allocator<UnionType>,
    UnionType,
    HashTableUnionType,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureInlinedAllocationHashValueType = HashTableEmplaceUniqueClosure<
    __hash_value_type<Ptr<InlinedAllocation>, Ptr<ZoneUnorderedSetInlinedAllocation>>,
    UnorderedMapHasherInlinedAllocation,
    UnorderedMapEqualInlinedAllocation,
    ZoneAllocator<pair<Ptr<InlinedAllocation>, Ptr<ZoneUnorderedSetInlinedAllocation>>>,
    pair<Ptr<InlinedAllocation>, Ptr<ZoneUnorderedSetInlinedAllocation>>,
    HashTableInlinedAllocationZoneUnorderedSet,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureOpIndexHashValueType = HashTableEmplaceUniqueClosure<
    __hash_value_type<OpIndex, BaseData>,
    UnorderedMapHasherBaseData,
    UnorderedMapEqualBaseData,
    ZoneAllocator<pair<OpIndex, BaseData>>,
    pair<OpIndex, BaseData>,
    HashTableBaseData,
>;

pub type HashTableEmplaceUniqueClosureTraceStateObserver = HashTableEmplaceUniqueClosure<
    Ptr<TraceStateObserver>,
    HashPtr<Ptr<TraceStateObserver>>,
    equal_to<Ptr<TraceStateObserver>>,
    allocator<Ptr<TraceStateObserver>>,
    Ptr<Ptr<TraceStateObserver>>,
    HashTableTraceStateObserver,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureModuleHandle = HashTableEmplaceUniqueClosure<
    __hash_value_type<Handle_2<Module>, Ptr<UnorderedStringSet>>,
    UnorderedMapHasherModuleHandle,
    UnorderedMapEqualModuleHandle,
    ZoneAllocator<pair<Handle_2<Module>, Ptr<UnorderedStringSet>>>,
    pair<Handle_2<Module>, Ptr<UnorderedStringSet>>,
    HashTableUnorderedStringSet,
>;

#[cfg(feature = "shell")]
pub type HashTableEmplaceUniqueClosureWorker = HashTableEmplaceUniqueClosure<
    shared_ptr<Worker>,
    HashSharedPtr<shared_ptr<Worker>>,
    equal_to<shared_ptr<Worker>>,
    allocator<shared_ptr<Worker>>,
    Ptr<shared_ptr<Worker>>,
    HashTableWorker,
>;

pub type HashTableEmplaceUniqueClosureStringHashValueTypeString = HashTableEmplaceUniqueClosure<
    __hash_value_type<string, string>,
    UnorderedMapHasherI8CharTraitsString,
    UnorderedMapEqualI8CharTraitsString,
    allocator<pair<string, string>>,
    Ptr<pair<string, string>>,
    HashTableStringBasicStringString,
>;

pub type HashTableEmplaceUniqueClosureString = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<string, string>,
    UnorderedMapHasherI8CharTraitsString,
    UnorderedMapEqualI8CharTraitsString,
    allocator<pair<string, string>>,
    Ptr<string>,
    Ptr<string>,
    HashTableStringBasicStringString,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureUsizeTupleAsyncStackTrace = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<usize, weak_ptr<AsyncStackTrace>>,
    UnorderedMapHasherAsyncStackTraceUsize,
    UnorderedMapEqualAsyncStackTraceUsize,
    allocator<pair<usize, weak_ptr<AsyncStackTrace>>>,
    tuple_1<Ptr<usize>>,
    tuple_0,
    HashTableAsyncStackTraceUsize,
>;

pub type HashTableEmplaceUniqueClosureStringMoveF64 = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<string, f64>,
    UnorderedMapHasherI8CharTraitsF64,
    UnorderedMapEqualI8CharTraitsF64,
    allocator<pair<string, f64>>,
    tuple_1<Ptr<string>>,
    tuple_0,
    HashTableF64,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureUsizeTupleCancelable = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<usize, Ptr<Cancelable>>,
    UnorderedMapHasherCancelable,
    UnorderedMapEqualCancelable,
    allocator<pair<usize, Ptr<Cancelable>>>,
    tuple_1<Ptr<usize>>,
    tuple_0,
    HashTableCancelable,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNativeModuleHashValueType = HashTableEmplaceUniqueClosure<
    HashValueTypeNativeModuleInfo,
    UnorderedMapHasherNativeModuleInfo,
    UnorderedMapEqualNativeModuleInfo,
    allocator<PairNativeModulePtr>,
    PairNativeModulePtr,
    __hash_table<
        HashValueTypeNativeModuleInfo,
        UnorderedMapHasherNativeModuleInfo,
        UnorderedMapEqualNativeModuleInfo,
        PairNativeModulePtr,
    >,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNativeModuleTupleNativeModuleInfo = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeNativeModuleInfo,
    UnorderedMapHasherNativeModuleInfo,
    UnorderedMapEqualNativeModuleInfo,
    allocator<PairNativeModulePtr>,
    tuple_1<Ptr<Ptr<NativeModule>>>,
    tuple_0,
    __hash_table<
        HashValueTypeNativeModuleInfo,
        UnorderedMapHasherNativeModuleInfo,
        UnorderedMapEqualNativeModuleInfo,
        PairNativeModulePtr,
    >,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureMacro = HashTableEmplaceUniqueClosure<
    Ptr<Macro>,
    HashPtr<Ptr<Macro>>,
    equal_to<Ptr<Macro>>,
    allocator<Ptr<Macro>>,
    Ptr<Ptr<Macro>>,
    HashTableMacro,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureVoidTupleAsyncStackTrace = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Ptr<rt::c_void>, weak_ptr<AsyncStackTrace>>,
    UnorderedMapHasherAsyncStackTraceVoid,
    UnorderedMapEqualAsyncStackTraceVoid,
    allocator<pair<Ptr<rt::c_void>, weak_ptr<AsyncStackTrace>>>,
    tuple_1<Ptr<Ptr<rt::c_void>>>,
    tuple_0,
    HashTableAsyncStackTraceVoid,
>;

#[cfg(feature = "shell")]
pub type HashTableEmplaceUniqueClosureTaskRunner = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Ptr<TaskRunner>, weak_ptr<DelayedTaskRunner>>,
    UnorderedMapHasherDelayedTaskRunner,
    UnorderedMapEqualDelayedTaskRunner,
    allocator<pair<Ptr<TaskRunner>, weak_ptr<DelayedTaskRunner>>>,
    tuple_1<Ptr<Ptr<TaskRunner>>>,
    tuple_0,
    HashTableDelayedTaskRunner,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureInlinedAllocation = HashTableEmplaceUniqueClosure<
    Ptr<InlinedAllocation>,
    hash<Ptr<InlinedAllocation>>,
    equal_to<Ptr<InlinedAllocation>>,
    ZoneAllocator<Ptr<InlinedAllocation>>,
    Ptr<Ptr<InlinedAllocation>>,
    HashTableInlinedAllocation,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureIsolate = HashTableEmplaceUniqueClosure<
    Ptr<Isolate>,
    HashPtr<Ptr<Isolate>>,
    equal_to<Ptr<Isolate>>,
    allocator<Ptr<Isolate>>,
    Ptr<Ptr<Isolate>>,
    HashTableIsolate,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureDebugSideTable = HashTableEmplaceUniqueClosure_2<
    HashValueTypeDebugSideTable,
    UnorderedMapHasherDebugSideTable,
    UnorderedMapEqualDebugSideTable,
    allocator<PairWasmCodeConst>,
    Ptr<Ptr<WasmCode>>,
    unique_ptr<DebugSideTable, default_delete<DebugSideTable>>,
    __hash_table<
        HashValueTypeDebugSideTable,
        UnorderedMapHasherDebugSideTable,
        UnorderedMapEqualDebugSideTable,
        PairWasmCodeConst,
    >,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureWasmCodeTuple = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeDebugSideTable,
    UnorderedMapHasherDebugSideTable,
    UnorderedMapEqualDebugSideTable,
    allocator<PairWasmCodeConst>,
    tuple_1<Ptr<Ptr<WasmCode>>>,
    tuple_0,
    __hash_table<
        HashValueTypeDebugSideTable,
        UnorderedMapHasherDebugSideTable,
        UnorderedMapEqualDebugSideTable,
        PairWasmCodeConst,
    >,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureV8DebuggerAgentImpl = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Ptr<V8DebuggerAgentImpl>, i32>,
    UnorderedMapHasherI32V8DebuggerAgentImpl,
    UnorderedMapEqualI32V8DebuggerAgentImpl,
    allocator<pair<Ptr<V8DebuggerAgentImpl>, i32>>,
    tuple_1<Ptr<Ptr<V8DebuggerAgentImpl>>>,
    tuple_0,
    HashTableI32V8DebuggerAgentImpl,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureMemoryChunkTuple = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Ptr<MemoryChunk>, VectorUsizePairUsize>,
    UnorderedMapHasherUsizePair,
    UnorderedMapEqualUsizePair,
    allocator<pair<Ptr<MemoryChunk>, VectorUsizePairUsize>>,
    tuple_1<Ptr<Ptr<MemoryChunk>>>,
    tuple_0,
    HashTableUsizePair,
>;

#[cfg(feature = "testing")]
pub type HashTableEmplaceUniqueClosureTestSuite = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<string, Ptr<TestSuite>>,
    UnorderedMapHasherI8CharTraitsTestSuite,
    UnorderedMapEqualI8CharTraitsTestSuite,
    allocator<pair<string, Ptr<TestSuite>>>,
    Ptr<string>,
    Ptr<Ptr<TestSuite>>,
    HashTableTestSuite,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32TupleInspectedContext = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, shared_ptr<InspectedContext>>,
    UnorderedMapHasherInspectedContext,
    UnorderedMapEqualInspectedContext,
    allocator<pair<i32, shared_ptr<InspectedContext>>>,
    tuple_1<Ptr<i32>>,
    tuple_0,
    HashTableInspectedContext,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32TupleInjectedScript = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, shared_ptr<InjectedScript>>,
    UnorderedMapHasherInjectedScript,
    UnorderedMapEqualInjectedScript,
    allocator<pair<i32, shared_ptr<InjectedScript>>>,
    tuple_1<Ptr<i32>>,
    tuple_0,
    HashTableInjectedScript,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureBuiltinPointerType = HashTableEmplaceUniqueClosure<
    BuiltinPointerType,
    hash<BuiltinPointerType>,
    equal_to<BuiltinPointerType>,
    allocator<BuiltinPointerType>,
    BuiltinPointerType,
    HashTableBuiltinPointerType,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32MoveIsolate = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, AllocationTrackerScriptData>,
    UnorderedMapHasherScriptData,
    UnorderedMapEqualScriptData,
    allocator<pair<i32, AllocationTrackerScriptData>>,
    tuple_1<Ptr<i32>>,
    TupleScript,
    HashTableScriptData,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureCompilationDependency = HashTableEmplaceUniqueClosure<
    Ptr<CompilationDependency>,
    CompilationDependencyHash,
    CompilationDependencyEqual,
    ZoneAllocator<Ptr<CompilationDependency>>,
    Ptr<Ptr<CompilationDependency>>,
    HashTableZoneAllocator<
        Ptr<CompilationDependency>,
        CompilationDependencyHash,
        CompilationDependencyEqual,
        Ptr<CompilationDependency>,
    >,
>;

pub type HashTableEmplaceUniqueClosureStringTupleBuiltin = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<string, i32>,
    UnorderedMapHasherI8CharTraitsI32,
    UnorderedMapEqualI8CharTraitsI32,
    allocator<pair<string, i32>>,
    tuple_1<Ptr<string>>,
    tuple_0,
    HashTableI32String,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureBuiltinRef = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<string, i32>,
    UnorderedMapHasherI8CharTraitsI32,
    UnorderedMapEqualI8CharTraitsI32,
    allocator<pair<string, i32>>,
    Ptr<string>,
    Ptr<Builtin>,
    HashTableI32String,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32RefScope = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<Ptr<Scope>, i32>,
    UnorderedMapHasherI32Scope,
    UnorderedMapEqualI32Scope,
    allocator<pair<Ptr<Scope>, i32>>,
    Ptr<Ptr<Scope>>,
    Ptr<i32>,
    HashTableI32Scope,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureValue = HashTableEmplaceUniqueClosure<
    __hash_value_type<Ptr<Value>, usize>,
    UnorderedMapHasherUsizeValue,
    UnorderedMapEqualUsizeValue,
    allocator<pair<Ptr<Value>, usize>>,
    pair<Ptr<Value>, usize>,
    HashTableUsizeValue,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureWasmWrapperHandleWasmWrapperHandle = HashTableEmplaceUniqueClosure<
    shared_ptr<WasmWrapperHandle>,
    HashSharedPtr<shared_ptr<WasmWrapperHandle>>,
    equal_to<shared_ptr<WasmWrapperHandle>>,
    allocator<shared_ptr<WasmWrapperHandle>>,
    shared_ptr<WasmWrapperHandle>,
    HashTableWasmWrapperHandleSharedPtrWasmWrapperHandle,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureU32Usize = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<usize, u32>,
    UnorderedMapHasherU32ContextHash,
    UnorderedMapEqualU32ContextHash,
    allocator<pair<usize, u32>>,
    Ptr<usize>,
    u32,
    HashTableU32ContextHash,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNodeBaseZoneAllocator = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Ptr<NodeBase>, OpIndex>,
    UnorderedMapHasherOpIndexNodeBase,
    UnorderedMapEqualOpIndexNodeBase,
    ZoneAllocator<pair<Ptr<NodeBase>, OpIndex>>,
    tuple_1<Ptr<Ptr<NodeBase>>>,
    tuple_0,
    HashTableOpIndexNodeBase,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureAny = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<Ptr<NodeBase>, OpIndex>,
    UnorderedMapHasherOpIndexNodeBase,
    UnorderedMapEqualOpIndexNodeBase,
    ZoneAllocator<pair<Ptr<NodeBase>, OpIndex>>,
    Ptr<Ptr<NodeBase>>,
    Ptr<V<Any>>,
    HashTableOpIndexNodeBase,
>;

pub type HashTableEmplaceUniqueClosureStringHashValueTypeStringConst = HashTableEmplaceUniqueClosure<
    __hash_value_type<string, i32>,
    UnorderedMapHasherI8CharTraitsI32,
    UnorderedMapEqualI8CharTraitsI32,
    allocator<pair<string, i32>>,
    pair<string, i32>,
    HashTableI32String,
>;

pub type HashTableEmplaceUniqueClosureU32TupleUsize = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeUsizeU32,
    UnorderedMapHasherUsizeVectorU32,
    UnorderedMapEqualUsizeVectorU32,
    allocator<PairU32ConstUsize>,
    tuple_1<Ptr<u32>>,
    tuple_0,
    __hash_table<
        HashValueTypeUsizeU32,
        UnorderedMapHasherUsizeVectorU32,
        UnorderedMapEqualUsizeVectorU32,
        PairU32ConstUsize,
    >,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureHeapObjectUniquePtr = HashTableEmplaceUniqueClosure_2<
    HashValueTypeHeapObject,
    UnorderedMapHasherHeapObjectUnorderedSet,
    UnorderedMapEqualHeapObjectUnorderedSet,
    allocator<PairBasePageConst>,
    Ptr<Ptr<BasePage>>,
    unique_ptr<UnorderedSetHeapObject, default_delete<UnorderedSetHeapObject>>,
    __hash_table<
        HashValueTypeHeapObject,
        UnorderedMapHasherHeapObjectUnorderedSet,
        UnorderedMapEqualHeapObjectUnorderedSet,
        PairBasePageConst,
    >,
>;

#[cfg(feature = "shell")]
pub type HashTableEmplaceUniqueClosureStringMoveCounter = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<string, Ptr<Counter>>,
    UnorderedMapHasherI8CharTraitsCounter,
    UnorderedMapEqualI8CharTraitsCounter,
    allocator<pair<string, Ptr<Counter>>>,
    tuple_1<Ptr<string>>,
    tuple_0,
    HashTableCounter,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureWasmWrapperHandleI32 = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<i32, shared_ptr<WasmWrapperHandle>>,
    UnorderedMapHasherWasmWrapperHandleSharedPtr,
    UnorderedMapEqualWasmWrapperHandleSharedPtr,
    allocator<pair<i32, shared_ptr<WasmWrapperHandle>>>,
    Ptr<i32>,
    shared_ptr<WasmWrapperHandle>,
    HashTableWasmWrapperHandleSharedPtrI32,
>;

pub type HashTableEmplaceUniqueClosureI32SmallVector = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<i32, SmallVector<i32, 32>>,
    UnorderedMapHasherI32SmallVector,
    UnorderedMapEqualI32SmallVector,
    AllocatorI32I32SmallVector,
    Ptr<i32>,
    SmallVector<i32, 32>,
    HashTableI32SmallVector,
>;

pub type HashTableEmplaceUniqueClosureI32TupleI32SmallVector = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, SmallVector<i32, 32>>,
    UnorderedMapHasherI32SmallVector,
    UnorderedMapEqualI32SmallVector,
    AllocatorI32I32SmallVector,
    tuple_1<Ptr<i32>>,
    tuple_0,
    HashTableI32SmallVector,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureFixedUInt16Array = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<u32, Handle_2<FixedUInt16Array>>,
    UnorderedMapHasherFixedUInt16Array,
    UnorderedMapEqualFixedUInt16Array,
    ZoneAllocator<pair<u32, Handle_2<FixedUInt16Array>>>,
    Ptr<u32>,
    Ptr<Handle_2<FixedUInt16Array>>,
    HashTableFixedUInt16Array,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosurePackNode = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<OpIndex, ZoneVector<Ptr<PackNode>>>,
    UnorderedMapHasherPackNodeZoneVector,
    UnorderedMapEqualPackNodeZoneVector,
    ZoneAllocator<pair<OpIndex, ZoneVector<Ptr<PackNode>>>>,
    Ptr<OpIndex>,
    ZoneVector<Ptr<PackNode>>,
    HashTablePackNodeZoneVector,
>;

pub trait ConstructNodeHash<T, _Tp, U, _Args0, const N: bool>: Sized {
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: T,
    ) -> unique_ptr_2<__hash_node<_Tp, U>, __hash_node_destructor<allocator<__hash_node<_Tp, U>>>>;
}

#[cfg(feature = "v8")]
pub trait ConstructNodeHashCompilationDependency<T, _Tp, U, _Args0>: Sized {
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<T>,
    ) -> unique_ptr_2<__hash_node<_Tp, U>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, U>>>>;
}

#[cfg(feature = "v8")]
pub trait ConstructNodeHashBlock<T, U, _Args0>: Sized {
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<pair<T, U>>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >;
}

pub trait ConstructNodeHashPiecewiseConstructT<T, _Args2, U, _Args1>: Sized {
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<_Args1>,
        __args_3: Ptr<_Args2>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >;
}

#[cfg(feature = "v8")]
pub trait ConstructNodeHashNode<T, U, V, _Args0, _Args1>: Sized {
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: _Args0,
        __args_2: Ptr<U>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, V>, pair<T, V>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, V>, pair<T, V>>>>,
    >;
}

pub trait ConstructNodeHashWasmCode<T, U, V, _Args0, _Args1>: Sized {
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<T>,
        __args_2: Ptr<U>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, V>, pair<T, V>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, V>, pair<T, V>>>>,
    >;
}

pub trait CallBlock<T>: Sized {
    unsafe fn call(&self, __x: T) -> usize;
}

pub trait Call<_Key>: Sized {
    unsafe fn call(&self, __x: _Key) -> usize;
}

pub trait CallString<_Key>: Sized {
    unsafe fn call(&self, __x: Ptr<_Key>) -> usize;
}

pub trait CallBlockPairBlock<_Key, T>: Sized {
    unsafe fn call(&self, __x: Ptr<pair<_Key, T>>, __y: _Key) -> bool;
}

pub trait CallLoadOpWithLoadOp<_Key, T>: Sized {
    unsafe fn call(&self, __x: pair<_Key, T>, __y: _Key) -> bool;
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> CallWithKey<Ptr<T>>
    for HashTableEmplaceUniqueClosure<
        Ptr<T>,
        HashPtr<Ptr<T>>,
        equal_to<Ptr<T>>,
        allocator<Ptr<T>>,
        Ptr<U>,
        __hash_table<Ptr<T>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>,
    >
where
    unique_ptr_2<__hash_node<Ptr<T>, Ptr<T>>, __hash_node_destructor<allocator<__hash_node<Ptr<T>, Ptr<T>>>>>:
        rt::Destroy,
    Ptr<Ptr<T>>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<U>, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __key: Ptr<Ptr<T>>,
        __args2: Ptr<Ptr<T>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<Ptr<T>, Ptr<T>>>>, bool> {
        HashTableEmplaceUniqueClosure::<
            Ptr<T>,
            HashPtr<Ptr<T>>,
            equal_to<Ptr<T>>,
            allocator<Ptr<T>>,
            Ptr<U>,
            __hash_table<Ptr<T>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>,
        >::call(self, __key, __args2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureMemoryChunk as CallWithKey<Ptr<MemoryChunk>>: call(&self, __key: Ptr<Ptr<MemoryChunk>>, __args2: Ptr<Ptr<MemoryChunk>>) -> PairMemoryChunkHashIterator = Self::call);
#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureCompilationDependency as CallWithKey<Ptr<CompilationDependency>>: call(&self, __key: Ptr<Ptr<CompilationDependency>>, __args2: Ptr<Ptr<CompilationDependency>>) -> PairCompilationDependencyHashIterator = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> CallWithKey<Ptr<T>>
    for HashTableEmplaceUniqueClosure<
        Ptr<T>,
        hash<Ptr<T>>,
        equal_to<Ptr<T>>,
        ZoneAllocator<Ptr<T>>,
        Ptr<U>,
        HashTableZoneAllocator<Ptr<T>, hash<Ptr<T>>, equal_to<Ptr<T>>, Ptr<T>>,
    >
where
    unique_ptr_2<__hash_node<Ptr<T>, Ptr<T>>, __hash_node_destructor<ZoneAllocator<__hash_node<Ptr<T>, Ptr<T>>>>>:
        rt::Destroy,
    Ptr<T>: HashValue<T>,
    Ptr<Ptr<T>>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<U>, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __key: Ptr<Ptr<T>>,
        __args2: Ptr<Ptr<T>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<Ptr<T>, Ptr<T>>>>, bool> {
        HashTableEmplaceUniqueClosure::<
            Ptr<T>,
            hash<Ptr<T>>,
            equal_to<Ptr<T>>,
            ZoneAllocator<Ptr<T>>,
            Ptr<U>,
            HashTableZoneAllocator<Ptr<T>, hash<Ptr<T>>, equal_to<Ptr<T>>, Ptr<T>>,
        >::call(self, __key, __args2)
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy, U: Copy> CallWithKeyClassType<Ptr<T>>
    for HashTableEmplaceUniqueClosure<
        Ptr<T>,
        HashPtr<Ptr<T>>,
        equal_to<Ptr<T>>,
        allocator<Ptr<T>>,
        Ptr<U>,
        __hash_table<Ptr<T>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>,
    >
where
    unique_ptr_2<__hash_node<Ptr<T>, Ptr<T>>, __hash_node_destructor<allocator<__hash_node<Ptr<T>, Ptr<T>>>>>:
        rt::Destroy,
    Ptr<Ptr<T>>: ConstructAtJsonObject<Ptr<T>, Ptr<U>>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __key: Ptr<Ptr<T>>,
        __args2: Ptr<Ptr<T>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<Ptr<T>, Ptr<T>>>>, bool> {
        HashTableEmplaceUniqueClosure::<
            Ptr<T>,
            HashPtr<Ptr<T>>,
            equal_to<Ptr<T>>,
            allocator<Ptr<T>>,
            Ptr<U>,
            __hash_table<Ptr<T>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>,
        >::call_ptr(self, __key, __args2)
    }
}

impl<_Tp: Copy, _Args0: Copy> CallWithKey<_Tp>
    for HashTableEmplaceUniqueClosure<
        _Tp,
        functional::hash<_Tp>,
        equal_to<_Tp>,
        allocator<_Tp>,
        _Args0,
        __hash_table<_Tp, functional::hash<_Tp>, equal_to<_Tp>>,
    >
where
    unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
    __hash_impl<_Tp>: functional::Call<_Tp>,
    equal_to<_Tp>: operator::Call<_Tp>,
    Ptr<_Tp>: ConstructAtChunkSourceChunk<_Tp, _Args0, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __key: Ptr<_Tp>,
        __args2: Ptr<_Tp>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<_Tp, _Tp>>>, bool> {
        HashTableEmplaceUniqueClosure::<
            _Tp,
            functional::hash<_Tp>,
            equal_to<_Tp>,
            allocator<_Tp>,
            _Args0,
            __hash_table<_Tp, functional::hash<_Tp>, equal_to<_Tp>>,
        >::call(self, __key, __args2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> CallWithKeyBlock<T, U>
    for HashTableEmplaceUniqueClosure<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
        ZoneAllocator<pair<T, U>>,
        pair<T, U>,
        HashTableZoneAllocator<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            pair<T, U>,
        >,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: CallBlock<T>,
    equal_to<T>: operator::Call<T>,
    HashTableZoneAllocator<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
        pair<T, U>,
    >: ConstructNodeHashBlock<T, U, pair<T, U>>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<pair<T, U>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool> {
        HashTableEmplaceUniqueClosure::<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            ZoneAllocator<pair<T, U>>,
            pair<T, U>,
            HashTableZoneAllocator<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                pair<T, U>,
            >,
        >::call(self, __key, __args2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> CallWithKeyBasicBlock<T, tuple_0, U>
    for HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
        ZoneAllocator<pair<T, U>>,
        tuple_1<Ptr<T>>,
        tuple_0,
        HashTableZoneAllocator<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
            pair<T, U>,
        >,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>: CallBlock<T>,
    equal_to<T>: operator::Call<T>,
    pair<T, U>: New<T, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<piecewise_construct_t>,
        __args2_2: Ptr<tuple_1<Ptr<T>>>,
        __args2_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool> {
        HashTableEmplaceUniqueClosureTuple::<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
            ZoneAllocator<pair<T, U>>,
            tuple_1<Ptr<T>>,
            tuple_0,
            HashTableZoneAllocator<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
                pair<T, U>,
            >,
        >::call(self, __key, __args2, __args2_2, __args2_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, _Args2: Copy, U: Copy, V: Copy> CallWithKeyBasicBlock<T, _Args2, U>
    for HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
        allocator<pair<T, U>>,
        tuple_1<Ptr<T>>,
        _Args2,
        __hash_table<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            pair<T, U>,
        >,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: Call<T>,
    equal_to<T>: operator::Call<T>,
    __hash_table<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
        pair<T, U>,
    >: ConstructNodeHashPiecewiseConstructT<T, _Args2, U, tuple_1<Ptr<T>>>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<piecewise_construct_t>,
        __args2_2: Ptr<tuple_1<Ptr<T>>>,
        __args2_3: Ptr<_Args2>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool> {
        HashTableEmplaceUniqueClosureTuple::<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            allocator<pair<T, U>>,
            tuple_1<Ptr<T>>,
            _Args2,
            __hash_table<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                pair<T, U>,
            >,
        >::call_tuple_move(self, __key, __args2, __args2_2, __args2_3)
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy, U: Copy> CallWithKeyString<Ptr<T>, Ptr<U>>
    for HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<Ptr<T>, Ptr<U>>,
        __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, Ptr<U>>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>,
        __unordered_map_equal<Ptr<T>, pair<Ptr<T>, Ptr<U>>, equal_to<Ptr<T>>, HashPtr<Ptr<T>>>,
        allocator<pair<Ptr<T>, Ptr<U>>>,
        tuple_1<Ptr<Ptr<T>>>,
        tuple_0,
        __hash_table<
            __hash_value_type<Ptr<T>, Ptr<U>>,
            __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, Ptr<U>>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>,
            __unordered_map_equal<Ptr<T>, pair<Ptr<T>, Ptr<U>>, equal_to<Ptr<T>>, HashPtr<Ptr<T>>>,
            pair<Ptr<T>, Ptr<U>>,
        >,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<Ptr<T>, Ptr<U>>, pair<Ptr<T>, Ptr<U>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<Ptr<T>, Ptr<U>>, pair<Ptr<T>, Ptr<U>>>>>,
    >: rt::Destroy,
    pair<Ptr<T>, Ptr<U>>: New<Ptr<T>, Ptr<Ptr<T>>>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __key: Ptr<Ptr<T>>,
        __args2: Ptr<piecewise_construct_t>,
        __args2_2: Ptr<tuple_1<Ptr<Ptr<T>>>>,
        __args2_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<Ptr<T>, Ptr<U>>, pair<Ptr<T>, Ptr<U>>>>>, bool> {
        HashTableEmplaceUniqueClosureTuple::<
            __hash_value_type<Ptr<T>, Ptr<U>>,
            __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, Ptr<U>>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>,
            __unordered_map_equal<Ptr<T>, pair<Ptr<T>, Ptr<U>>, equal_to<Ptr<T>>, HashPtr<Ptr<T>>>,
            allocator<pair<Ptr<T>, Ptr<U>>>,
            tuple_1<Ptr<Ptr<T>>>,
            tuple_0,
            __hash_table<
                __hash_value_type<Ptr<T>, Ptr<U>>,
                __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, Ptr<U>>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>,
                __unordered_map_equal<Ptr<T>, pair<Ptr<T>, Ptr<U>>, equal_to<Ptr<T>>, HashPtr<Ptr<T>>>,
                pair<Ptr<T>, Ptr<U>>,
            >,
        >::call_tuple_ptr(self, __key, __args2, __args2_2, __args2_3)
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy, U: Copy> CallWithKeyDeclarable<T, usize>
    for HashTableEmplaceUniqueClosure<
        __hash_value_type<T, usize>,
        __unordered_map_hasher<T, pair<T, usize>, U, equal_to<T>>,
        __unordered_map_equal<T, pair<T, usize>, equal_to<T>, U>,
        allocator<pair<T, usize>>,
        pair<T, usize>,
        __hash_table<
            __hash_value_type<T, usize>,
            __unordered_map_hasher<T, pair<T, usize>, U, equal_to<T>>,
            __unordered_map_equal<T, pair<T, usize>, equal_to<T>, U>,
            pair<T, usize>,
        >,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, usize>, pair<T, usize>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, usize>, pair<T, usize>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<T, pair<T, usize>, U, equal_to<T>>: Call<T>,
    equal_to<T>: operator::Call<T>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<pair<T, usize>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, usize>, pair<T, usize>>>>, bool> {
        HashTableEmplaceUniqueClosure::<
            __hash_value_type<T, usize>,
            __unordered_map_hasher<T, pair<T, usize>, U, equal_to<T>>,
            __unordered_map_equal<T, pair<T, usize>, equal_to<T>, U>,
            allocator<pair<T, usize>>,
            pair<T, usize>,
            __hash_table<
                __hash_value_type<T, usize>,
                __unordered_map_hasher<T, pair<T, usize>, U, equal_to<T>>,
                __unordered_map_equal<T, pair<T, usize>, equal_to<T>, U>,
                pair<T, usize>,
            >,
        >::call_pair(self, __key, __args2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, X: Copy, U: Copy, V: Copy, W: Copy, _Args0: Copy, _Args1: Copy> CallWithKeyVoid<T, X, U>
    for HashTableEmplaceUniqueClosure_2<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, W>,
        __unordered_map_equal<T, pair<T, U>, W, V>,
        allocator<pair<T, U>>,
        _Args0,
        _Args1,
        __hash_table<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, W>,
            __unordered_map_equal<T, pair<T, U>, W, V>,
            pair<T, U>,
        >,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<T, pair<T, U>, V, W>: Call<T>,
    __unordered_map_equal<T, pair<T, U>, W, V>: CallLoadOpWithLoadOp<T, U>,
    Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>: ConstructAtBasicBlock<
            usize,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            T,
            X,
            Ptr<usize>,
            Ptr<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
            _Args0,
            _Args1,
        >,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<T>,
        __args2_2: Ptr<X>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool> {
        HashTableEmplaceUniqueClosure_2::<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, W>,
            __unordered_map_equal<T, pair<T, U>, W, V>,
            allocator<pair<T, U>>,
            _Args0,
            _Args1,
            __hash_table<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, W>,
                __unordered_map_equal<T, pair<T, U>, W, V>,
                pair<T, U>,
            >,
        >::call::<X>(self, __key, __args2, __args2_2)
    }
}

impl<T: Copy, U: Copy, V: Copy, _Args0: Copy> CallWithKeyBlock<T, U>
    for HashTableEmplaceUniqueClosure<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
        allocator<pair<T, U>>,
        _Args0,
        __hash_table<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            pair<T, U>,
        >,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: Call<T>,
    equal_to<T>: operator::Call<T>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<pair<T, U>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool> {
        HashTableEmplaceUniqueClosure::<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            allocator<pair<T, U>>,
            _Args0,
            __hash_table<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                pair<T, U>,
            >,
        >::call(self, __key, __args2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, _Args1: Copy> CallWithKeyVoid<T, U, U>
    for HashTableEmplaceUniqueClosure_2<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
        ZoneAllocator<pair<T, U>>,
        Ptr<T>,
        _Args1,
        HashTableZoneAllocator<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
            pair<T, U>,
        >,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >: rt::Destroy,
    __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>: CallBlock<T>,
    equal_to<T>: operator::Call<T>,
    HashTableZoneAllocator<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
        pair<T, U>,
    >: ConstructNodeHashNode<T, U, U, Ptr<T>, _Args1>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __key: Ptr<T>,
        __args2: Ptr<T>,
        __args2_2: Ptr<U>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>, bool> {
        HashTableEmplaceUniqueClosure_2::<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
            ZoneAllocator<pair<T, U>>,
            Ptr<T>,
            _Args1,
            HashTableZoneAllocator<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
                pair<T, U>,
            >,
        >::call(self, __key, __args2, __args2_2)
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy> CallWithKeyString<string, T>
    for HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<string, T>,
        __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
        __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
        allocator<pair<string, T>>,
        tuple_1<Ptr<string>>,
        tuple_0,
        __hash_table<
            __hash_value_type<string, T>,
            __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
            __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
            pair<string, T>,
        >,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<string, T>, pair<string, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<string, T>, pair<string, T>>>>,
    >: rt::Destroy,
    Ptr<__hash_node<__hash_value_type<string, T>, pair<string, T>>>: ConstructAtInstantiationInfo<
            usize,
            allocator<__hash_node<__hash_value_type<string, T>, pair<string, T>>>,
            piecewise_construct_t,
            tuple_1<Ptr<string>>,
            tuple_0,
            Ptr<usize>,
            Ptr<allocator<__hash_node<__hash_value_type<string, T>, pair<string, T>>>>,
            Ptr<piecewise_construct_t>,
        >,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __key: Ptr<string>,
        __args2: Ptr<piecewise_construct_t>,
        __args2_2: Ptr<tuple_1<Ptr<string>>>,
        __args2_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<string, T>, pair<string, T>>>>, bool> {
        HashTableEmplaceUniqueClosureTuple::<
            __hash_value_type<string, T>,
            __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
            __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
            allocator<pair<string, T>>,
            tuple_1<Ptr<string>>,
            tuple_0,
            __hash_table<
                __hash_value_type<string, T>,
                __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
                __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
                pair<string, T>,
            >,
        >::call(self, __key, __args2, __args2_2, __args2_3)
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy> CallWithKeyString<TypeVector, Ptr<T>>
    for HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<TypeVector, Ptr<T>>,
        __unordered_map_hasher<TypeVector, pair<TypeVector, Ptr<T>>, hash<TypeVector>, equal_to<TypeVector>>,
        __unordered_map_equal<TypeVector, pair<TypeVector, Ptr<T>>, equal_to<TypeVector>, hash<TypeVector>>,
        allocator<pair<TypeVector, Ptr<T>>>,
        tuple_1<Ptr<TypeVector>>,
        tuple_0,
        __hash_table<
            __hash_value_type<TypeVector, Ptr<T>>,
            __unordered_map_hasher<TypeVector, pair<TypeVector, Ptr<T>>, hash<TypeVector>, equal_to<TypeVector>>,
            __unordered_map_equal<TypeVector, pair<TypeVector, Ptr<T>>, equal_to<TypeVector>, hash<TypeVector>>,
            pair<TypeVector, Ptr<T>>,
        >,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<TypeVector, Ptr<T>>, pair<TypeVector, Ptr<T>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<TypeVector, Ptr<T>>, pair<TypeVector, Ptr<T>>>>>,
    >: rt::Destroy,
    pair<TypeVector, Ptr<T>>: New<TypeVector, Ptr<TypeVector>>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __key: Ptr<TypeVector>,
        __args2: Ptr<piecewise_construct_t>,
        __args2_2: Ptr<tuple_1<Ptr<TypeVector>>>,
        __args2_3: Ptr<tuple_0>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<__hash_value_type<TypeVector, Ptr<T>>, pair<TypeVector, Ptr<T>>>>>, bool>
    {
        HashTableEmplaceUniqueClosureTuple::<
            __hash_value_type<TypeVector, Ptr<T>>,
            __unordered_map_hasher<TypeVector, pair<TypeVector, Ptr<T>>, hash<TypeVector>, equal_to<TypeVector>>,
            __unordered_map_equal<TypeVector, pair<TypeVector, Ptr<T>>, equal_to<TypeVector>, hash<TypeVector>>,
            allocator<pair<TypeVector, Ptr<T>>>,
            tuple_1<Ptr<TypeVector>>,
            tuple_0,
            __hash_table<
                __hash_value_type<TypeVector, Ptr<T>>,
                __unordered_map_hasher<TypeVector, pair<TypeVector, Ptr<T>>, hash<TypeVector>, equal_to<TypeVector>>,
                __unordered_map_equal<TypeVector, pair<TypeVector, Ptr<T>>, equal_to<TypeVector>, hash<TypeVector>>,
                pair<TypeVector, Ptr<T>>,
            >,
        >::call(self, __key, __args2, __args2_2, __args2_3)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(HashTableEmplaceUniqueClosureStringHashValueTypeString as CallWithKeyDeclarable<string, string>: call(&self, __key: Ptr<string>, __args2: Ptr<pair<string, string>>) -> pair<__hash_iterator<Ptr<HashNodeStringBasicStringString>>, bool> = Self::call_string_hash_value_type);
#[cfg(feature = "shell")]
rt::forward!(HashTableEmplaceUniqueClosureModuleGlobal as CallWithKeyBlock<Global<v8_script::Module>, string>: call(&self, __key: Ptr<Global<v8_script::Module>>, __args2: Ptr<pair<Global<v8_script::Module>, string>>) -> pair<__hash_iterator<Ptr<HashNodeStringBasicStringModule>>, bool> = Self::call);
#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureCodeEntryAndPosition as CallWithKeyBasicBlock<CodeEntryAndPosition, tuple_0, Ptr<ProfileNode>>: call(&self, __key: Ptr<CodeEntryAndPosition>, __args2: Ptr<piecewise_construct_t>, __args2_2: Ptr<tuple_1<Ptr<CodeEntryAndPosition>>>, __args2_3: Ptr<tuple_0>) -> pair<__hash_iterator<Ptr<HashNodeProfileNode>>, bool> = Self::call);
#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosurePropertyAccessTarget as CallWithKeyBlock<PropertyAccessTarget, PropertyAccessInfo>: call(&self, __key: Ptr<PropertyAccessTarget>, __args2: Ptr<pair<PropertyAccessTarget, PropertyAccessInfo>>) -> pair<__hash_iterator<Ptr<HashNodePropertyAccessInfo>>, bool> = Self::call);

#[cfg(feature = "v8")]
impl<T: Copy, _Args0: Copy> CallWithKey<shared_ptr<T>>
    for HashTableEmplaceUniqueClosure<
        shared_ptr<T>,
        HashSharedPtr<shared_ptr<T>>,
        equal_to<shared_ptr<T>>,
        allocator<shared_ptr<T>>,
        _Args0,
        __hash_table<shared_ptr<T>, HashSharedPtr<shared_ptr<T>>, equal_to<shared_ptr<T>>>,
    >
where
    unique_ptr_2<
        __hash_node<shared_ptr<T>, shared_ptr<T>>,
        __hash_node_destructor<allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>>,
    >: rt::Destroy,
    __hash_table<shared_ptr<T>, HashSharedPtr<shared_ptr<T>>, equal_to<shared_ptr<T>>>:
        ConstructNodeHash<Ptr<shared_ptr<T>>, shared_ptr<T>, shared_ptr<T>, _Args0, false>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __key: Ptr<shared_ptr<T>>,
        __args2: Ptr<shared_ptr<T>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<shared_ptr<T>, shared_ptr<T>>>>, bool> {
        HashTableEmplaceUniqueClosure::<
            shared_ptr<T>,
            HashSharedPtr<shared_ptr<T>>,
            equal_to<shared_ptr<T>>,
            allocator<shared_ptr<T>>,
            _Args0,
            __hash_table<shared_ptr<T>, HashSharedPtr<shared_ptr<T>>, equal_to<shared_ptr<T>>>,
        >::call(self, __key, __args2)
    }
}

impl<_Args0: Copy> CallWithKey<string>
    for HashTableEmplaceUniqueClosure<
        string,
        HashBasicString,
        equal_to<string>,
        allocator<string>,
        _Args0,
        __hash_table<string, HashBasicString, equal_to<string>>,
    >
where
    Ptr<string>: ConstructAtChunkSourceChunk<Ptr<string>, _Args0, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn call(&self, __key: Ptr<string>, __args2: Ptr<string>) -> PairStringHashNodeHashIterator {
        HashTableEmplaceUniqueClosure::<
            string,
            HashBasicString,
            equal_to<string>,
            allocator<string>,
            _Args0,
            __hash_table<string, HashBasicString, equal_to<string>>,
        >::call(self, __key, __args2)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(HashTableEmplaceUniqueClosureStringBasicString as CallWithKeyClassType<string>: call(&self, __key: Ptr<string>, __args2: Ptr<string>) -> PairStringHashNodeHashIterator = Self::call_string_basic_string);
#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureCodeEntry as CallWithKey<Ptr<CodeEntry>>: call(&self, __key: Ptr<Ptr<CodeEntry>>, __args2: Ptr<Ptr<CodeEntry>>) -> PairCodeEntryHashIterator = Self::call);
#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureHeapObjectHandle as CallWithKey<Handle_2<HeapObject>>: call(&self, __key: Ptr<Handle_2<HeapObject>>, __args2: Ptr<Handle_2<HeapObject>>) -> pair<HashIteratorHeapObject, bool> = Self::call);

#[cfg(feature = "v8")]
impl<_Args0: Copy> CallWithKey<Handle_2<Module>>
    for HashTableEmplaceUniqueClosure<
        Handle_2<Module>,
        ModuleHandleHash,
        ModuleHandleEqual,
        ZoneAllocator<Handle_2<Module>>,
        _Args0,
        HashTableModule,
    >
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __key: Ptr<Handle_2<Module>>,
        __args2: Ptr<Handle_2<Module>>,
    ) -> pair<HashIteratorModule, bool> {
        HashTableEmplaceUniqueClosure::<
            Handle_2<Module>,
            ModuleHandleHash,
            ModuleHandleEqual,
            ZoneAllocator<Handle_2<Module>>,
            _Args0,
            HashTableModule,
        >::call(self, __key, __args2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureStringHandleHash as CallWithKey<Handle_2<String>>: call(&self, __key: Ptr<Handle_2<String>>, __args2: Ptr<Handle_2<String>>) -> pair<HashIteratorString, bool> = Self::call);
#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureStringStringHandleHash as CallWithKey<Handle_2<String>>: call(&self, __key: Ptr<Handle_2<String>>, __args2: Ptr<Handle_2<String>>) -> pair<HashIteratorString, bool> = Self::call);
#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureHeapObjectTaggedHeapObject as CallWithKey<TaggedHeapObject>: call(&self, __key: Ptr<TaggedHeapObject>, __args2: Ptr<TaggedHeapObject>) -> PairHeapObjectHashIterator = Self::call);

#[cfg(feature = "v8")]
impl CallWithKey<TaggedHeapObject> for HashTableEmplaceUniqueClosureHeapObjectTaggedKeyEqualSafe {
    #[inline(always)]
    unsafe fn call(&self, __key: Ptr<TaggedHeapObject>, __args2: Ptr<TaggedHeapObject>) -> PairHeapObjectHashIterator {
        HashTableEmplaceUniqueClosureHeapObjectTaggedKeyEqualSafe::call(self, __key, __args2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureObject as CallWithKey<TaggedObject>: call(&self, __key: Ptr<TaggedObject>, __args2: Ptr<TaggedObject>) -> PairObjectHashIterator = Self::call);
#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureSourceTextModule as CallWithKey<Tagged<SourceTextModule>>: call(&self, __key: Ptr<Tagged<SourceTextModule>>, __args2: Ptr<Tagged<SourceTextModule>>) -> pair<HashIteratorSourceTextModule, bool> = Self::call);
#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureNodeNodeHashCode as CallWithKey<Ptr<Node>>: call(&self, __key: Ptr<Ptr<Node>>, __args2: Ptr<Ptr<Node>>) -> PairNodeHashNodeHashIterator = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(HashTableEmplaceUniqueClosureOpIndexAllocator as CallWithKey<OpIndex>: call(&self, __key: Ptr<OpIndex>, __args2: Ptr<OpIndex>) -> PairOpIndexHashNodeHashIterator = Self::call_op_index);
#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureOpIndexZoneAllocator as CallWithKey<OpIndex>: call(&self, __key: Ptr<OpIndex>, __args2: Ptr<OpIndex>) -> PairOpIndexHashNodeHashIterator = Self::call);

#[cfg(feature = "torque_base")]
impl<_Tp: Copy> CallWithKeyClassType<_Tp>
    for HashTableEmplaceUniqueClosure<
        _Tp,
        hash<_Tp>,
        equal_to<_Tp>,
        allocator<_Tp>,
        _Tp,
        __hash_table<_Tp, hash<_Tp>, equal_to<_Tp>>,
    >
where
    unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
    Ptr<_Tp>: HashValueWithValue + ConstructAtJsonObject<Ptr<_Tp>, _Tp>,
    equal_to<_Tp>: CallBuiltinPointerType<_Tp>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        __key: Ptr<_Tp>,
        __args2: Ptr<_Tp>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<_Tp, _Tp>>>, bool> {
        HashTableEmplaceUniqueClosure::<
            _Tp,
            hash<_Tp>,
            equal_to<_Tp>,
            allocator<_Tp>,
            _Tp,
            __hash_table<_Tp, hash<_Tp>, equal_to<_Tp>>,
        >::call(self, __key, __args2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(HashTableEmplaceUniqueClosureCanonicalTypeIndex as CallWithKey<CanonicalTypeIndex>: call(&self, __key: Ptr<CanonicalTypeIndex>, __args2: Ptr<CanonicalTypeIndex>) -> PairCanonicalTypeIndexHashIterator = Self::call_canonical_type_index);
#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureString16 as CallWithKey<String16>: call(&self, __key: Ptr<String16>, __args2: Ptr<String16>) -> PairString16HashNodeHashIterator = Self::call);

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureBlockBlock_2 = HashTableEmplaceUniqueClosureAllocator<
    Ptr<cfg::Block>,
    HashPtr<Ptr<cfg::Block>>,
    equal_to<Ptr<cfg::Block>>,
    Ptr<Ptr<cfg::Block>>,
>;

pub type HashTableEmplaceUniqueClosureStringBasicString_2 =
    HashTableEmplaceUniqueClosureAllocator<string, HashBasicString, equal_to<string>, Ptr<string>>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureStringTupleLocalLabel_2 = HashTableEmplaceUniqueClosureTupleTuple<
    UnorderedMapHasherI8CharTraitsLocalLabel,
    UnorderedMapEqualI8CharTraitsLocalLabel,
    string,
    optional_2<Ptr<Binding<LocalLabel>>>,
>;

pub type HashTableEmplaceUniqueClosureUsizeHashValueTypeUsize_2 = HashTableEmplaceUniqueClosureAllocator<
    __hash_value_type<usize, usize>,
    UnorderedMapHasherUsizeUsize,
    UnorderedMapEqualUsizeUsize,
    pair<usize, usize>,
    pair<usize, usize>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureDeclarable_2 = HashTableEmplaceUniqueClosureAllocator<
    __hash_value_type<Ptr<Declarable>, usize>,
    UnorderedMapHasherUsizeDeclarable,
    UnorderedMapEqualUsizeDeclarable,
    pair<Ptr<Declarable>, usize>,
    pair<Ptr<Declarable>, usize>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureStringTupleDeclarable_2 = HashTableEmplaceUniqueClosureTupleTuple<
    UnorderedMapHasherI8CharTraitsDeclarable,
    UnorderedMapEqualI8CharTraitsDeclarable,
    string,
    vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureClassType_2 = HashTableEmplaceUniqueClosureAllocator<
    Ptr<ClassType>,
    HashPtr<Ptr<ClassType>>,
    equal_to<Ptr<ClassType>>,
    Ptr<ClassType>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureField_2 = HashTableEmplaceUniqueClosureAllocator<
    __hash_value_type<Ptr<Field>, usize>,
    UnorderedMapHasherUsizeField,
    UnorderedMapEqualUsizeField,
    pair<Ptr<Field>, usize>,
    pair<Ptr<Field>, usize>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureStringTupleLocalValue_2 = HashTableEmplaceUniqueClosureTupleTuple<
    UnorderedMapHasherI8CharTraitsLocalValue,
    UnorderedMapEqualI8CharTraitsLocalValue,
    string,
    optional_2<Ptr<Binding<LocalValue>>>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureCallable_2 = HashTableEmplaceUniqueClosureAllocator<
    __hash_value_type<Ptr<Callable>, usize>,
    UnorderedMapHasherUsizeCallable,
    UnorderedMapEqualUsizeCallable,
    pair<Ptr<Callable>, usize>,
    pair<Ptr<Callable>, usize>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureUnionType_2 =
    HashTableEmplaceUniqueClosureAllocator<UnionType, hash<UnionType>, equal_to<UnionType>, UnionType>;

pub type HashTableEmplaceUniqueClosureStringHashValueTypeString_2 = HashTableEmplaceUniqueClosureAllocator<
    __hash_value_type<string, string>,
    UnorderedMapHasherI8CharTraitsString,
    UnorderedMapEqualI8CharTraitsString,
    Ptr<pair<string, string>>,
    pair<string, string>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureMacro_2 =
    HashTableEmplaceUniqueClosureAllocator<Ptr<Macro>, HashPtr<Ptr<Macro>>, equal_to<Ptr<Macro>>, Ptr<Ptr<Macro>>>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureBuiltinPointerType_2 = HashTableEmplaceUniqueClosureAllocator<
    BuiltinPointerType,
    hash<BuiltinPointerType>,
    equal_to<BuiltinPointerType>,
    BuiltinPointerType,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureValue_2 = HashTableEmplaceUniqueClosureAllocator<
    __hash_value_type<Ptr<Value>, usize>,
    UnorderedMapHasherUsizeValue,
    UnorderedMapEqualUsizeValue,
    pair<Ptr<Value>, usize>,
    pair<Ptr<Value>, usize>,
>;

pub trait AssignMove: Sized {
    unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self>;
}

impl<T: Copy, U: Copy, V: Copy> MoveAssign
    for __hash_table<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
        pair<T, U>,
    >
where
    pair<T, U>: Destroy,
    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: AssignMove,
{
    #[inline(always)]
    unsafe fn __move_assign(
        &self,
        __u: Ptr<
            __hash_table<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                pair<T, U>,
            >,
        >,
        p2: false_type,
    ) {
        __hash_table::<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            pair<T, U>,
        >::__move_assign(self, __u, p2)
    }
}

#[cfg(feature = "testing")]
rt::forward!(__hash_table<string, HashBasicString, equal_to<string>> as MoveAssign: __move_assign(&self, __u: Ptr<__hash_table<string, HashBasicString, equal_to<string>>>, p2: false_type) = Self::__move_assign);
#[cfg(feature = "v8")]
rt::forward!(__hash_table<Builtin, HashBuiltin, equal_to<i32>> as MoveAssign: __move_assign(&self, __u: Ptr<__hash_table<Builtin, HashBuiltin, equal_to<i32>>>, p2: false_type) = Self::__move_assign);
#[cfg(feature = "v8")]
rt::forward!(__hash_table<Ptr<CodeEntry>, CodeEntryHasher, CodeEntryEquals> as MoveAssign: __move_assign(&self, __u: Ptr<__hash_table<Ptr<CodeEntry>, CodeEntryHasher, CodeEntryEquals>>, p2: false_type) = Self::__move_assign);

pub trait MoveAssign: Sized {
    unsafe fn __move_assign(&self, __u: Ptr<Self>, p2: false_type);
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Hash: Copy> HashTableZoneAllocator<_Tp, _Hash, equal_to<_Tp>, _Tp> {
    pub unsafe fn __node_insert_unique_prepare(
        &self,
        __hash: usize,
        __value: Ptr<_Tp>,
    ) -> Ptr<__hash_node_base<Ptr<__hash_node<_Tp, _Tp>>>>
    where
        equal_to<_Tp>: operator::Call<_Tp>,
    {
        let bc = self.bucket_count();
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *self.__bucket_list.index(chash);
            if !ndptr.is_null() {
                ndptr = ndptr.__next;
                while !ndptr.is_null() && (ndptr.__hash() == __hash || __constrain_hash_2(ndptr.__hash(), bc) == chash)
                {
                    if ndptr.__hash() == __hash
                        && <equal_to<_Tp> as operator::Call<_Tp>>::call(
                            &self.key_eq_mut(),
                            *ndptr.__upcast().__get_value(),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = ndptr.__next;
                }
            }
        }
        if (*self.size_mut()).wrapping_add(1) as f32 > bc as f32 * *self.max_load_factor_mut() || bc == 0 {
            self.__rehash_unique(2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(
                rt::f32_to_usize(ceil_2((*self.size_mut()).wrapping_add(1) as f32 / *self.max_load_factor_mut())),
            ));
        }
        Ptr::null()
    }
}

pub trait CallBlockPair<_Key, T>: Sized {
    unsafe fn call(&self, __x: Ptr<pair<_Key, T>>, __y: Ptr<pair<_Key, T>>) -> bool;
}

pub trait CallLoadOpWithLoadOpPair<_Key, T>: Sized {
    unsafe fn call(&self, __x: pair<_Key, T>, __y: pair<_Key, T>) -> bool;
}

impl<_Tp: Copy, _Hash: Copy> NodeInsertUniquePrepare<_Tp> for __hash_table<_Tp, _Hash, equal_to<_Tp>>
where
    equal_to<_Tp>: operator::Call<_Tp>,
{
    #[inline(always)]
    unsafe fn __node_insert_unique_prepare(
        &self,
        __hash: usize,
        __value: Ptr<_Tp>,
    ) -> Ptr<__hash_node_base<Ptr<__hash_node<_Tp, _Tp>>>> {
        <__hash_table<_Tp, _Hash, equal_to<_Tp>>>::__node_insert_unique_prepare(self, __hash, __value)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe> as NodeInsertUniquePrepare<TaggedHeapObject>: __node_insert_unique_prepare(&self, __hash: usize, __value: Ptr<TaggedHeapObject>) -> Ptr<__hash_node_base<Ptr<__hash_node<TaggedHeapObject, TaggedHeapObject>>>> = Self::__node_insert_unique_prepare);

pub trait NodeInsertUniquePrepare<_Tp>: Sized {
    unsafe fn __node_insert_unique_prepare(
        &self,
        __hash: usize,
        __value: Ptr<_Tp>,
    ) -> Ptr<__hash_node_base<Ptr<__hash_node<_Tp, _Tp>>>>;
}

impl<T: Copy> __hash_table<Ptr<T>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>> {
    pub unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<Ptr<T>, Ptr<T>>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<Ptr<T>, Ptr<T>>>>, bool> {
        __nd.m().__hash = self.hash_function_mut().call(*__nd.__get_value());
        let mut existing_node = self.__node_insert_unique_prepare(__nd.__hash(), __nd.__get_value());
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut_ptr(&self, __k: Ptr<Ptr<T>>) -> __hash_iterator<Ptr<__hash_node<Ptr<T>, Ptr<T>>>> {
        let bc = self.bucket_count();
        if bc != 0 && *self.size_mut() != 0 {
            let hash = self.hash_function_mut().call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq_mut().call_2(*nd.__upcast().__get_value(), *__k) {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end_mut()
    }

    pub unsafe fn find_mut(&self, __k: Ptr<Ptr<T>>) -> __hash_iterator<Ptr<__hash_node<Ptr<T>, Ptr<T>>>> {
        let bc: usize = self.bucket_count();
        if bc != 0 && *self.size_mut() != 0 {
            let hash: usize = self.hash_function_mut().call(*__k);
            let chash: usize = __constrain_hash(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq_mut().call_2(*nd.__upcast().__get_value(), *__k) {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end_mut()
    }

    pub unsafe fn find_2(&self, __k: Ptr<Ptr<T>>) -> __hash_const_iterator<Ptr<__hash_node<Ptr<T>, Ptr<T>>>> {
        let bc = self.bucket_count();
        if bc != 0 && self.size() != 0 {
            let hash = self.hash_function().call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (hash == nd.__hash() || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq().call_2(*nd.__upcast().__get_value(), *__k) {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end()
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node<U: Copy>(
        &self,
        __args: Ptr<T>,
    ) -> unique_ptr_2<__hash_node<Ptr<T>, Ptr<T>>, __hash_node_destructor<allocator<__hash_node<Ptr<T>, Ptr<T>>>>>
    where
        unique_ptr_2<__hash_node<Ptr<T>, Ptr<T>>, __hash_node_destructor<allocator<__hash_node<Ptr<T>, Ptr<T>>>>>:
            rt::Destroy,
        Ptr<Ptr<T>>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<U>, 0, 0, false>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<Ptr<T>, Ptr<T>>,
            __hash_node_destructor<allocator<__hash_node<Ptr<T>, Ptr<T>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__hash_node<Ptr<T>, Ptr<T>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node_2::<Ptr<U>, _, _, _, _, allocator<__hash_node<Ptr<T>, Ptr<T>>>, false>(
            h.deref(),
            /* hash = */ 0,
            *na,
            __args,
        );
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = self.hash_function_mut().call(*h.arrow().__get_value());
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn erase_ptr___hash_node_ptr___hash_const_iterator(
        &self,
        __p: __hash_const_iterator<Ptr<__hash_node<Ptr<T>, Ptr<T>>>>,
    ) -> __hash_iterator<Ptr<__hash_node<Ptr<T>, Ptr<T>>>>
    where
        unique_ptr_2<__hash_node<Ptr<T>, Ptr<T>>, __hash_node_destructor<allocator<__hash_node<Ptr<T>, Ptr<T>>>>>:
            rt::Destroy,
    {
        let np = __p.__node;
        rt::check!(ne_hash_const_iterator(__p, __hash_const_iterator::<Ptr<__hash_node<Ptr<T>, Ptr<T>>>>::from___hash_node(self.end_mut())), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:1869: libc++ Hardening assertion __p != end() failed: unordered container::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr() as *mut i8));
        let r: __hash_iterator<Ptr<__hash_node<Ptr<T>, Ptr<T>>>> = __hash_iterator::with_node(np);
        r.inc();
        Ptr::to(&mut rt::scoped(self.remove_ptr___hash_node_ptr___hash_const_iterator(__p)).0);
        r
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn __erase_unique_ptr(&self, __k: Ptr<Ptr<T>>) -> usize
    where
        unique_ptr_2<__hash_node<Ptr<T>, Ptr<T>>, __hash_node_destructor<allocator<__hash_node<Ptr<T>, Ptr<T>>>>>:
            rt::Destroy,
    {
        let i: __hash_iterator<Ptr<__hash_node<Ptr<T>, Ptr<T>>>> = self.find_mut(__k);
        if eq(i, self.end_mut()) {
            return 0;
        }
        self.erase_ptr___hash_node_ptr___hash_const_iterator(__hash_const_iterator::from___hash_node(i));
        1
    }

    pub unsafe fn remove_ptr___hash_node_ptr___hash_const_iterator(
        &self,
        __p: __hash_const_iterator<Ptr<__hash_node<Ptr<T>, Ptr<T>>>>,
    ) -> unique_ptr_2<__hash_node<Ptr<T>, Ptr<T>>, __hash_node_destructor<allocator<__hash_node<Ptr<T>, Ptr<T>>>>> {
        // current node
        let cn = __p.__node;
        let bc: usize = self.bucket_count();
        let chash: usize = __constrain_hash(cn.__hash(), bc);
        // find previous node
        let mut pn = *self.__bucket_list.index(chash);
        while pn.__next != cn {
            pn = pn.__next;
        }
        // Fix up __bucket_list_
        // if __pn is not in same bucket (before begin is not in same bucket) &&
        //    if __cn->__next_ is not in same bucket (nullptr is not in same bucket)
        if pn == self.__first_node.__ptr() || __constrain_hash(pn.__hash(), bc) != chash {
            if cn.__next.is_null() || __constrain_hash(cn.__next.__hash(), bc) != chash {
                *self.__bucket_list.index(chash).m() = Ptr::null();
            }
        }
        // if __cn->__next_ is not in same bucket (nullptr is in same bucket)
        if !cn.__next.is_null() {
            let nhash: usize = __constrain_hash(cn.__next.__hash(), bc);
            if nhash != chash {
                *self.__bucket_list.index(nhash).m() = pn;
            }
        }
        // remove __cn
        pn.m().__next = cn.__next;
        cn.m().__next = Ptr::null();
        let p = self.size_mut();
        *p.m() = (*p).wrapping_sub(1);
        <unique_ptr_2<__hash_node<Ptr<T>, Ptr<T>>, __hash_node_destructor<allocator<__hash_node<Ptr<T>, Ptr<T>>>>>>::with_ptr_move(cn.__upcast(), __hash_node_destructor::<allocator<__hash_node<Ptr<T>, Ptr<T>>>>::new(self.__node_alloc_mut(), true))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> HashTableZoneAllocator<Ptr<T>, hash<Ptr<T>>, equal_to<Ptr<T>>, Ptr<T>> {
    pub unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<Ptr<T>, Ptr<T>>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<Ptr<T>, Ptr<T>>>>, bool>
    where
        Ptr<T>: HashValue<T>,
    {
        __nd.m().__hash = self.hash_function_mut().call_2::<_, T>(*__nd.__get_value());
        let mut existing_node = self.__node_insert_unique_prepare(__nd.__hash(), __nd.__get_value());
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn find(&self, __k: Ptr<Ptr<T>>) -> __hash_const_iterator<Ptr<__hash_node<Ptr<T>, Ptr<T>>>>
    where
        Ptr<T>: HashValue<T>,
    {
        let bc = self.bucket_count();
        if bc != 0 && self.size() != 0 {
            let hash = self.hash_function().call_2::<_, T>(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (hash == nd.__hash() || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq().call_2(*nd.__upcast().__get_value(), *__k) {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end()
    }

    pub unsafe fn __construct_node<U: Copy>(
        &self,
        __args: Ptr<Ptr<T>>,
    ) -> unique_ptr_2<__hash_node<Ptr<T>, Ptr<T>>, __hash_node_destructor<ZoneAllocator<__hash_node<Ptr<T>, Ptr<T>>>>>
    where
        unique_ptr_2<__hash_node<Ptr<T>, Ptr<T>>, __hash_node_destructor<ZoneAllocator<__hash_node<Ptr<T>, Ptr<T>>>>>:
            rt::Destroy,
        Ptr<Ptr<T>>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<U>, 0, 0, false>,
        Ptr<T>: HashValue<T>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<Ptr<T>, Ptr<T>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<Ptr<T>, Ptr<T>>>>,
        >>::with_ptr_move(
            allocator_traits::<ZoneAllocator<__hash_node<Ptr<T>, Ptr<T>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node_2::<Ptr<U>, _, _, _, _, ZoneAllocator<__hash_node<Ptr<T>, Ptr<T>>>, false>(
            h.deref(),
            /* hash = */ 0,
            na,
            *__args,
        );
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = self.hash_function_mut().call_2::<_, T>(*h.arrow().__get_value());
        core::mem::forget(_h);
        h
    }
}

impl<_Tp: Copy> __hash_table<_Tp, functional::hash<_Tp>, equal_to<_Tp>> {
    pub unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<_Tp, _Tp>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<_Tp, _Tp>>>, bool>
    where
        __hash_impl<_Tp>: functional::Call<_Tp>,
        equal_to<_Tp>: operator::Call<_Tp>,
    {
        __nd.m().__hash = <__hash_impl<_Tp> as functional::Call<_Tp>>::call(
            &self.hash_function_mut().cast::<__hash_impl<_Tp>>(),
            *__nd.__get_value(),
        );
        let mut existing_node = self.__node_insert_unique_prepare(__nd.__hash(), __nd.__get_value());
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    #[cfg(feature = "v8")]
    pub unsafe fn find_mut(&self, __k: Ptr<_Tp>) -> __hash_iterator<Ptr<__hash_node<_Tp, _Tp>>>
    where
        __hash_impl<_Tp>: functional::Call<_Tp>,
        equal_to<_Tp>: operator::Call<_Tp>,
    {
        let bc = self.bucket_count();
        if bc != 0 && *self.size_mut() != 0 {
            let hash = <__hash_impl<_Tp> as functional::Call<_Tp>>::call(
                &self.hash_function_mut().cast::<__hash_impl<_Tp>>(),
                *__k,
            );
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash
                        && <equal_to<_Tp> as operator::Call<_Tp>>::call(
                            &self.key_eq_mut(),
                            *nd.__upcast().__get_value(),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end_mut()
    }

    pub unsafe fn find_2(&self, __k: Ptr<_Tp>) -> __hash_const_iterator<Ptr<__hash_node<_Tp, _Tp>>>
    where
        __hash_impl<_Tp>: functional::Call<_Tp>,
        equal_to<_Tp>: operator::Call<_Tp>,
    {
        let bc = self.bucket_count();
        if bc != 0 && self.size() != 0 {
            let hash = <__hash_impl<_Tp> as functional::Call<_Tp>>::call(
                &self.hash_function().cast::<__hash_impl<_Tp>>(),
                *__k,
            );
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (hash == nd.__hash() || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash
                        && <equal_to<_Tp> as operator::Call<_Tp>>::call(
                            &self.key_eq(),
                            *nd.__upcast().__get_value(),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end()
    }

    pub unsafe fn __construct_node<_Args0: Copy, T: Copy>(
        &self,
        __args: T,
    ) -> unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        Ptr<_Tp>: ConstructAtChunkSourceChunk<T, _Args0, 0, 0, false>,
        __hash_impl<_Tp>: functional::Call<_Tp>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>>::with_ptr_move(allocator_traits::<allocator<__hash_node<_Tp, _Tp>>>::allocate(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node_2::<_Args0, _, _, _, _, allocator<__hash_node<_Tp, _Tp>>, false>(
            h.deref(),
            /* hash = */ 0,
            *na,
            __args,
        );
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = <__hash_impl<_Tp> as functional::Call<_Tp>>::call(
            &self.hash_function_mut().cast::<__hash_impl<_Tp>>(),
            *h.arrow().__get_value(),
        );
        core::mem::forget(_h);
        h
    }
}

impl<T: Copy> __hash_table<shared_ptr<T>, HashSharedPtr<shared_ptr<T>>, equal_to<shared_ptr<T>>> {
    pub unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<shared_ptr<T>, shared_ptr<T>>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<shared_ptr<T>, shared_ptr<T>>>>, bool> {
        __nd.m().__hash = self.hash_function_mut().call(*__nd.__get_value());
        let mut existing_node = self.__node_insert_unique_prepare(__nd.__hash(), __nd.__get_value());
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut(
        &self,
        __k: Ptr<shared_ptr<T>>,
    ) -> __hash_iterator<Ptr<__hash_node<shared_ptr<T>, shared_ptr<T>>>> {
        let bc = self.bucket_count();
        if bc != 0 && *self.size_mut() != 0 {
            let hash = self.hash_function_mut().call(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq_mut().call_3::<T, T>(*nd.__upcast().__get_value(), *__k) {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end_mut()
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node(
        &self,
        __args: Ptr<shared_ptr<T>>,
    ) -> unique_ptr_2<
        __hash_node<shared_ptr<T>, shared_ptr<T>>,
        __hash_node_destructor<allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<shared_ptr<T>, shared_ptr<T>>,
            __hash_node_destructor<allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>>,
        >: rt::Destroy,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<shared_ptr<T>, shared_ptr<T>>,
            __hash_node_destructor<allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node_2::<
            Ptr<shared_ptr<T>>,
            _,
            _,
            _,
            _,
            allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>,
            false,
        >(h.deref(), /* hash = */ 0, *na, *__args);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash = self.hash_function_mut().call(*h.arrow().__get_value());
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_hash_shared_ptr(
        &self,
        __hash: usize,
        __args: Ptr<shared_ptr<T>>,
    ) -> unique_ptr_2<
        __hash_node<shared_ptr<T>, shared_ptr<T>>,
        __hash_node_destructor<allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<shared_ptr<T>, shared_ptr<T>>,
            __hash_node_destructor<allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>>,
        >: rt::Destroy,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<shared_ptr<T>, shared_ptr<T>>,
            __hash_node_destructor<allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>>,
        >>::with_ptr_move(
            allocator_traits::<allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_with_3_args::<
            _,
            _,
            _,
            _,
            allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>,
            Ptr<shared_ptr<T>>,
            _,
            false,
        >(h.deref(), /* hash = */ __hash, *na, *__args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "v8")]
impl<_Equal: Copy> __hash_table<TaggedHeapObject, ObjectHasher, _Equal> {
    pub unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<TaggedHeapObject, TaggedHeapObject>>,
    ) -> PairHeapObjectHashIterator
    where
        Self: NodeInsertUniquePrepare<TaggedHeapObject>,
    {
        __nd.m().__hash = self.hash_function_mut().call(TaggedObject::from_tagged_impl(__nd.__get_value().base));
        let mut existing_node = <Self as NodeInsertUniquePrepare<TaggedHeapObject>>::__node_insert_unique_prepare(
            self,
            __nd.__hash(),
            __nd.__get_value(),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            self.__node_insert_unique_perform(__nd);
            existing_node = __nd.__ptr();
            inserted = true;
        }
        PairHeapObjectHashIterator::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn __construct_node(&self, __args: TaggedHeapObject) -> UniquePtrHeapObjectTagged {
        let na = self.__node_alloc_mut();
        let mut h = UniquePtrHeapObjectTagged::with_ptr_move(
            allocator_traits::<allocator<__hash_node<TaggedHeapObject, TaggedHeapObject>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node_2::<
            Ptr<TaggedHeapObject>,
            _,
            _,
            _,
            _,
            allocator<__hash_node<TaggedHeapObject, TaggedHeapObject>>,
            false,
        >(h.deref(), /* hash = */ 0, *na, __args);
        h.get_deleter().m().__value_constructed = true;
        h.m().__hash = self.hash_function_mut().call(TaggedObject::from_tagged_impl(h.__get_value().base));
        core::mem::forget(_h);
        h
    }
}

pub trait CallPair<_Key, T>: Sized {
    unsafe fn call(&self, __x: Ptr<pair<_Key, T>>) -> usize;
}

pub trait CallLoadOp<_Key, T>: Sized {
    unsafe fn call(&self, __x: pair<_Key, T>) -> usize;
}

pub trait CallBasicBlock<_Key, T>: Sized {
    unsafe fn call(&self, __x: pair<_Key, T>) -> usize;
}

impl<T: Copy> NodeInsertUnique<Ptr<T>> for __hash_table<Ptr<T>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>> {
    #[inline(always)]
    unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<Ptr<T>, Ptr<T>>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<Ptr<T>, Ptr<T>>>>, bool> {
        <__hash_table<Ptr<T>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>>::__node_insert_unique(self, __nd)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__hash_table<Ptr<MemoryChunk>, HashMemoryChunk, equal_to<Ptr<MemoryChunk>>> as NodeInsertUnique<Ptr<MemoryChunk>>: __node_insert_unique(&self, __nd: Ptr<__hash_node<Ptr<MemoryChunk>, Ptr<MemoryChunk>>>) -> PairMemoryChunkHashIterator = Self::__node_insert_unique);
#[cfg(feature = "v8")]
rt::forward!(HashTableZoneAllocator<Ptr<CompilationDependency>, CompilationDependencyHash, CompilationDependencyEqual, Ptr<CompilationDependency>> as NodeInsertUniqueOperation<Ptr<CompilationDependency>>: __node_insert_unique(&self, __nd: Ptr<__hash_node<Ptr<CompilationDependency>, Ptr<CompilationDependency>>>) -> PairCompilationDependencyHashIterator = Self::__node_insert_unique);

#[cfg(feature = "v8")]
impl<T: Copy> NodeInsertUniqueOperation<Ptr<T>>
    for HashTableZoneAllocator<Ptr<T>, hash<Ptr<T>>, equal_to<Ptr<T>>, Ptr<T>>
where
    Ptr<T>: HashValue<T>,
{
    #[inline(always)]
    unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<Ptr<T>, Ptr<T>>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<Ptr<T>, Ptr<T>>>>, bool> {
        HashTableZoneAllocator::<Ptr<T>, hash<Ptr<T>>, equal_to<Ptr<T>>, Ptr<T>>::__node_insert_unique(self, __nd)
    }
}

impl<_Tp: Copy> NodeInsertUnique<_Tp> for __hash_table<_Tp, functional::hash<_Tp>, equal_to<_Tp>>
where
    __hash_impl<_Tp>: functional::Call<_Tp>,
    equal_to<_Tp>: operator::Call<_Tp>,
{
    #[inline(always)]
    unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<_Tp, _Tp>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<_Tp, _Tp>>>, bool> {
        <__hash_table<_Tp, functional::hash<_Tp>, equal_to<_Tp>>>::__node_insert_unique(self, __nd)
    }
}

impl<T: Copy> NodeInsertUnique<shared_ptr<T>>
    for __hash_table<shared_ptr<T>, HashSharedPtr<shared_ptr<T>>, equal_to<shared_ptr<T>>>
{
    #[inline(always)]
    unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<shared_ptr<T>, shared_ptr<T>>>,
    ) -> pair<__hash_iterator<Ptr<__hash_node<shared_ptr<T>, shared_ptr<T>>>>, bool> {
        <__hash_table<shared_ptr<T>, HashSharedPtr<shared_ptr<T>>, equal_to<shared_ptr<T>>>>::__node_insert_unique(
            self, __nd,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(__hash_table<string, HashBasicString, equal_to<string>> as NodeInsertUnique<string>: __node_insert_unique(&self, __nd: Ptr<__hash_node<string, string>>) -> PairStringHashNodeHashIterator = Self::__node_insert_unique);
#[cfg(feature = "v8")]
rt::forward!(__hash_table<Ptr<CodeEntry>, CodeEntryHasher, CodeEntryEquals> as NodeInsertUnique<Ptr<CodeEntry>>: __node_insert_unique(&self, __nd: Ptr<__hash_node<Ptr<CodeEntry>, Ptr<CodeEntry>>>) -> PairCodeEntryHashIterator = Self::__node_insert_unique);
#[cfg(feature = "v8")]
rt::forward!(HashTableHeapObjectHandle as NodeInsertUnique<Handle_2<HeapObject>>: __node_insert_unique(&self, __nd: Ptr<__hash_node<Handle_2<HeapObject>, Handle_2<HeapObject>>>) -> pair<HashIteratorHeapObject, bool> = Self::__node_insert_unique);
#[cfg(feature = "v8")]
rt::forward!(HashTableModule as NodeInsertUniqueOperation<Handle_2<Module>>: __node_insert_unique(&self, __nd: Ptr<__hash_node<Handle_2<Module>, Handle_2<Module>>>) -> pair<HashIteratorModule, bool> = Self::__node_insert_unique);
#[cfg(feature = "v8")]
rt::forward!(HashTableStringHandleHash as NodeInsertUniqueOperation<Handle_2<String>>: __node_insert_unique(&self, __nd: Ptr<__hash_node<Handle_2<String>, Handle_2<String>>>) -> pair<HashIteratorString, bool> = Self::__node_insert_unique);
#[cfg(feature = "v8")]
rt::forward!(HashTableStringStringHandleHash as NodeInsertUniqueOperation<Handle_2<String>>: __node_insert_unique(&self, __nd: Ptr<__hash_node<Handle_2<String>, Handle_2<String>>>) -> pair<HashIteratorString, bool> = Self::__node_insert_unique);

#[cfg(feature = "v8")]
impl<_Equal: Copy> NodeInsertUnique<TaggedHeapObject> for __hash_table<TaggedHeapObject, ObjectHasher, _Equal>
where
    Self: NodeInsertUniquePrepare<TaggedHeapObject>,
{
    #[inline(always)]
    unsafe fn __node_insert_unique(
        &self,
        __nd: Ptr<__hash_node<TaggedHeapObject, TaggedHeapObject>>,
    ) -> PairHeapObjectHashIterator {
        <__hash_table<TaggedHeapObject, ObjectHasher, _Equal>>::__node_insert_unique(self, __nd)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__hash_table<TaggedObject, ObjectHasher, equal_to<TaggedObject>> as NodeInsertUnique<TaggedObject>: __node_insert_unique(&self, __nd: Ptr<__hash_node<TaggedObject, TaggedObject>>) -> PairObjectHashIterator = Self::__node_insert_unique);
#[cfg(feature = "v8")]
rt::forward!(HashTableSourceTextModule as NodeInsertUniqueOperation<Tagged<SourceTextModule>>: __node_insert_unique(&self, __nd: Ptr<__hash_node<Tagged<SourceTextModule>, Tagged<SourceTextModule>>>) -> pair<HashIteratorSourceTextModule, bool> = Self::__node_insert_unique);
#[cfg(feature = "v8")]
rt::forward!(HashTableZoneAllocator<Ptr<Node>, NodeHashCode, NodeEquals, Ptr<Node>> as NodeInsertUniqueOperation<Ptr<Node>>: __node_insert_unique(&self, __nd: Ptr<__hash_node<Ptr<Node>, Ptr<Node>>>) -> PairNodeHashNodeHashIterator = Self::__node_insert_unique);
#[cfg(feature = "unittests")]
rt::forward!(HashTableOpIndexOpIndexAllocator as NodeInsertUnique<OpIndex>: __node_insert_unique(&self, __nd: Ptr<__hash_node<OpIndex, OpIndex>>) -> PairOpIndexHashNodeHashIterator = Self::__node_insert_unique_op_index);
#[cfg(feature = "v8")]
rt::forward!(HashTableOpIndexOpIndexZoneAllocator as NodeInsertUniqueOperation<OpIndex>: __node_insert_unique(&self, __nd: Ptr<__hash_node<OpIndex, OpIndex>>) -> PairOpIndexHashNodeHashIterator = Self::__node_insert_unique);
#[cfg(feature = "unittests")]
rt::forward!(HashTableCanonicalTypeIndex as NodeInsertUnique<CanonicalTypeIndex>: __node_insert_unique(&self, __nd: Ptr<__hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>) -> PairCanonicalTypeIndexHashIterator = Self::__node_insert_unique_canonical_type_index);
#[cfg(feature = "v8")]
rt::forward!(__hash_table<String16, HashString16, equal_to<String16>> as NodeInsertUnique<String16>: __node_insert_unique(&self, __nd: Ptr<__hash_node<String16, String16>>) -> PairString16HashNodeHashIterator = Self::__node_insert_unique);

pub trait DoRehash<const UNIQUE_KEYS: bool>: Sized {
    unsafe fn __do_rehash(&self, __bucket_count: usize);
}

impl<_Tp: Copy, _Hash: Copy, _Equal: Copy, T: Copy> DoRehash<true> for __hash_table<_Tp, _Hash, _Equal, T> {
    #[inline(always)]
    unsafe fn __do_rehash(&self, __bucket_count: usize) {
        __hash_table::<_Tp, _Hash, _Equal, T>::__do_rehash_unique_keys(self, __bucket_count)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableCpuProfiler as DoRehash<false>: __do_rehash(&self, __bucket_count: usize) = Self::__do_rehash_no_unique_keys);

#[cfg(feature = "v8")]
impl<_Key: Copy, T: Copy>
    HashTableZoneAllocator<
        __hash_value_type<_Key, T>,
        __unordered_map_hasher<_Key, pair<_Key, T>, hash<_Key>, equal_to<_Key>>,
        __unordered_map_equal<_Key, pair<_Key, T>, equal_to<_Key>, hash<_Key>>,
        pair<_Key, T>,
    >
{
    pub unsafe fn find_mut(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, T>, hash<_Key>, equal_to<_Key>>: CallBlock<_Key>,
        equal_to<_Key>: operator::Call<_Key>,
    {
        let bc = self.bucket_count();
        if bc != 0 && *self.size_mut() != 0 {
            let hash =
                <__unordered_map_hasher<_Key, pair<_Key, T>, hash<_Key>, equal_to<_Key>> as CallBlock<_Key>>::call(
                    &self.hash_function_mut(),
                    *__k,
                );
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq_mut().call_value(*nd.__upcast().__get_value(), *__k) {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end_mut()
    }

    pub unsafe fn find_2(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_const_iterator<Ptr<__hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, T>, hash<_Key>, equal_to<_Key>>: CallBlock<_Key>,
        equal_to<_Key>: operator::Call<_Key>,
    {
        let bc = self.bucket_count();
        if bc != 0 && self.size() != 0 {
            let hash =
                <__unordered_map_hasher<_Key, pair<_Key, T>, hash<_Key>, equal_to<_Key>> as CallBlock<_Key>>::call(
                    &self.hash_function(),
                    *__k,
                );
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (hash == nd.__hash() || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq().call_value_3(nd.__upcast().__get_value(), *__k) {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end()
    }

    pub unsafe fn find(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_const_iterator<Ptr<__hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, T>, hash<_Key>, equal_to<_Key>>: CallBlock<_Key>,
        equal_to<_Key>: operator::Call<_Key>,
    {
        let bc = self.bucket_count();
        if bc != 0 && self.size() != 0 {
            let hash =
                <__unordered_map_hasher<_Key, pair<_Key, T>, hash<_Key>, equal_to<_Key>> as CallBlock<_Key>>::call(
                    &self.hash_function(),
                    *__k,
                );
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (hash == nd.__hash() || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq().call_value(*nd.__upcast().__get_value(), *__k) {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end()
    }
}

impl<_Key: Copy, T: Copy, U: Copy, V: Copy>
    __hash_table<
        __hash_value_type<_Key, T>,
        __unordered_map_hasher<_Key, pair<_Key, T>, U, V>,
        __unordered_map_equal<_Key, pair<_Key, T>, V, U>,
        pair<_Key, T>,
    >
{
    pub unsafe fn find_mut_2(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, T>, U, V>: Call<_Key>,
        __unordered_map_equal<_Key, pair<_Key, T>, V, U>: CallBlockPairBlock<_Key, T>,
    {
        let bc = self.bucket_count();
        if bc != 0 && *self.size_mut() != 0 {
            let hash = <__unordered_map_hasher<_Key, pair<_Key, T>, U, V> as Call<_Key>>::call(
                &self.hash_function_mut(),
                *__k,
            );
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash
                        && <__unordered_map_equal<_Key, pair<_Key, T>, V, U> as CallBlockPairBlock<_Key, T>>::call(
                            &self.key_eq_mut(),
                            nd.__upcast().__get_value(),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end_mut()
    }

    pub unsafe fn find_mut(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, T>, U, V>: Call<_Key>,
        __unordered_map_equal<_Key, pair<_Key, T>, V, U>: CallLoadOpWithLoadOp<_Key, T>,
    {
        let bc = self.bucket_count();
        if bc != 0 && *self.size_mut() != 0 {
            let hash = <__unordered_map_hasher<_Key, pair<_Key, T>, U, V> as Call<_Key>>::call(
                &self.hash_function_mut(),
                *__k,
            );
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash
                        && <__unordered_map_equal<_Key, pair<_Key, T>, V, U> as CallLoadOpWithLoadOp<_Key, T>>::call(
                            &self.key_eq_mut(),
                            *nd.__upcast().__get_value(),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end_mut()
    }

    pub unsafe fn find(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_const_iterator<Ptr<__hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, T>, U, V>: Call<_Key>,
        __unordered_map_equal<_Key, pair<_Key, T>, V, U>: CallLoadOpWithLoadOp<_Key, T>,
    {
        let bc = self.bucket_count();
        if bc != 0 && self.size() != 0 {
            let hash =
                <__unordered_map_hasher<_Key, pair<_Key, T>, U, V> as Call<_Key>>::call(&self.hash_function(), *__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (hash == nd.__hash() || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash
                        && <__unordered_map_equal<_Key, pair<_Key, T>, V, U> as CallLoadOpWithLoadOp<_Key, T>>::call(
                            &self.key_eq(),
                            *nd.__upcast().__get_value(),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end()
    }
}

impl<_Key: Copy, T: Copy>
    __hash_table<
        __hash_value_type<_Key, usize>,
        __unordered_map_hasher<_Key, pair<_Key, usize>, T, equal_to<_Key>>,
        __unordered_map_equal<_Key, pair<_Key, usize>, equal_to<_Key>, T>,
        pair<_Key, usize>,
    >
{
    pub unsafe fn find_mut_4(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, usize>, pair<_Key, usize>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, usize>, T, equal_to<_Key>>: Call<_Key>,
        equal_to<_Key>: operator::Call<_Key>,
    {
        let bc: usize = self.bucket_count();
        if bc != 0 && *self.size_mut() != 0 {
            let hash: usize = <__unordered_map_hasher<_Key, pair<_Key, usize>, T, equal_to<_Key>> as Call<_Key>>::call(
                &self.hash_function_mut(),
                *__k,
            );
            let chash: usize = __constrain_hash(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq_mut().call_value(*nd.__upcast().__get_value(), *__k) {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end_mut()
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, T: Copy, U: Copy>
    HashTableZoneAllocator<
        __hash_value_type<_Key, T>,
        __unordered_map_hasher<_Key, pair<_Key, T>, U, equal_to<_Key>>,
        __unordered_map_equal<_Key, pair<_Key, T>, equal_to<_Key>, U>,
        pair<_Key, T>,
    >
{
    pub unsafe fn find_mut_2(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, T>, U, equal_to<_Key>>: CallBlock<_Key>,
        equal_to<_Key>: operator::Call<_Key>,
    {
        let bc = self.bucket_count();
        if bc != 0 && *self.size_mut() != 0 {
            let hash = <__unordered_map_hasher<_Key, pair<_Key, T>, U, equal_to<_Key>> as CallBlock<_Key>>::call(
                &self.hash_function_mut(),
                *__k,
            );
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq_mut().call_value_3(nd.__upcast().__get_value(), *__k) {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end_mut()
    }
}

impl<T: Copy>
    __hash_table<
        __hash_value_type<string, T>,
        __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
        __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
        pair<string, T>,
    >
{
    pub unsafe fn find_mut_string(
        &self,
        __k: Ptr<string>,
    ) -> __hash_iterator<Ptr<__hash_node<__hash_value_type<string, T>, pair<string, T>>>> {
        let bc: usize = self.bucket_count();
        if bc != 0 && *self.size_mut() != 0 {
            let hash: usize = self.hash_function_mut().call_value(__k);
            let chash: usize = __constrain_hash(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq_mut().call_value_2(nd.__upcast().__get_value(), __k) {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end_mut()
    }
}

impl<_Key: Copy, T: Copy, U: Copy>
    __hash_table<
        __hash_value_type<_Key, T>,
        __unordered_map_hasher<_Key, pair<_Key, T>, U, equal_to<_Key>>,
        __unordered_map_equal<_Key, pair<_Key, T>, equal_to<_Key>, U>,
        pair<_Key, T>,
    >
{
    pub unsafe fn find_mut_3(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, T>, U, equal_to<_Key>>: CallString<_Key>,
        equal_to<_Key>: operator::Call<Ptr<_Key>>,
    {
        let bc = self.bucket_count();
        if bc != 0 && *self.size_mut() != 0 {
            let hash = <__unordered_map_hasher<_Key, pair<_Key, T>, U, equal_to<_Key>> as CallString<_Key>>::call(
                &self.hash_function_mut(),
                __k,
            );
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq_mut().call_value_2(nd.__upcast().__get_value(), __k) {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end_mut()
    }

    pub unsafe fn find_2(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_const_iterator<Ptr<__hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, T>, U, equal_to<_Key>>: Call<_Key>,
        equal_to<_Key>: operator::Call<_Key>,
    {
        let bc = self.bucket_count();
        if bc != 0 && self.size() != 0 {
            let hash = <__unordered_map_hasher<_Key, pair<_Key, T>, U, equal_to<_Key>> as Call<_Key>>::call(
                &self.hash_function(),
                *__k,
            );
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (hash == nd.__hash() || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq().call_value_3(nd.__upcast().__get_value(), *__k) {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end()
    }

    pub unsafe fn find_3(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_const_iterator<Ptr<__hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, T>, U, equal_to<_Key>>: CallString<_Key>,
        equal_to<_Key>: operator::Call<Ptr<_Key>>,
    {
        let bc = self.bucket_count();
        if bc != 0 && self.size() != 0 {
            let hash = <__unordered_map_hasher<_Key, pair<_Key, T>, U, equal_to<_Key>> as CallString<_Key>>::call(
                &self.hash_function(),
                __k,
            );
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (hash == nd.__hash() || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq().call_value_2(nd.__upcast().__get_value(), __k) {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end()
    }

    pub unsafe fn find_4(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_const_iterator<Ptr<__hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, T>, U, equal_to<_Key>>: CallString<_Key>,
        equal_to<_Key>: operator::Call<Ptr<_Key>>,
    {
        let bc: usize = self.bucket_count();
        if bc != 0 && self.size() != 0 {
            let hash: usize =
                <__unordered_map_hasher<_Key, pair<_Key, T>, U, equal_to<_Key>> as CallString<_Key>>::call(
                    &self.hash_function(),
                    __k,
                );
            let chash: usize = __constrain_hash(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (hash == nd.__hash() || __constrain_hash(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash && self.key_eq().call_value_2(nd.__upcast().__get_value(), __k) {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end()
    }

    pub unsafe fn __erase_unique_2(&self, __k: Ptr<_Key>) -> usize
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, T>, U, equal_to<_Key>>: Call<_Key>,
        equal_to<_Key>: operator::Call<_Key>,
    {
        let i = self.find_mut_2(__k);
        if eq(i, self.end_mut()) {
            return 0;
        }
        self.erase(__hash_const_iterator::from___hash_node(i));
        1
    }

    pub unsafe fn __erase_unique_3(&self, __k: Ptr<_Key>) -> usize
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, T>, U, equal_to<_Key>>: CallString<_Key>,
        equal_to<_Key>: operator::Call<Ptr<_Key>>,
    {
        let i = self.find_mut_3(__k);
        if eq(i, self.end_mut()) {
            return 0;
        }
        self.erase(__hash_const_iterator::from___hash_node(i));
        1
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, T: Copy, U: Copy, V: Copy>
    HashTableZoneAllocator<
        __hash_value_type<_Key, T>,
        __unordered_map_hasher<_Key, pair<_Key, T>, U, V>,
        __unordered_map_equal<_Key, pair<_Key, T>, V, U>,
        pair<_Key, T>,
    >
{
    pub unsafe fn find_mut_3(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, T>, U, V>: CallBlock<Ptr<_Key>>,
        __unordered_map_equal<_Key, pair<_Key, T>, V, U>: CallStringPair<_Key, T>,
    {
        let bc = self.bucket_count();
        if bc != 0 && *self.size_mut() != 0 {
            let hash = <__unordered_map_hasher<_Key, pair<_Key, T>, U, V> as CallBlock<Ptr<_Key>>>::call(
                &self.hash_function_mut(),
                __k,
            );
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *self.__bucket_list.index(chash);
            if !nd.is_null() {
                nd = nd.__next;
                while !nd.is_null() && (nd.__hash() == hash || __constrain_hash_2(nd.__hash(), bc) == chash) {
                    if nd.__hash() == hash
                        && <__unordered_map_equal<_Key, pair<_Key, T>, V, U> as CallStringPair<_Key, T>>::call(
                            &self.key_eq_mut(),
                            nd.__upcast().__get_value(),
                            __k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = nd.__next;
                }
            }
        }
        self.end_mut()
    }
}

pub trait CallStringPair<_Key, T>: Sized {
    unsafe fn call(&self, __x: Ptr<pair<_Key, T>>, __y: Ptr<_Key>) -> bool;
}

impl<T: Copy> Find<Ptr<T>, Ptr<T>, Ptr<T>> for __hash_table<Ptr<T>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>> {
    #[inline(always)]
    unsafe fn find(&self, __k: Ptr<Ptr<T>>) -> __hash_iterator<Ptr<__hash_node<Ptr<T>, Ptr<T>>>> {
        <__hash_table<Ptr<T>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>>::find_mut_ptr(self, __k)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__hash_table<Ptr<MemoryChunk>, HashMemoryChunk, equal_to<Ptr<MemoryChunk>>> as Find<Ptr<MemoryChunk>, Ptr<MemoryChunk>, Ptr<MemoryChunk>>: find(&self, __k: Ptr<Ptr<MemoryChunk>>) -> __hash_iterator<Ptr<__hash_node<Ptr<MemoryChunk>, Ptr<MemoryChunk>>>> = Self::find_mut);

#[cfg(feature = "v8")]
impl<_Tp: Copy> Find<_Tp, _Tp, _Tp> for __hash_table<_Tp, functional::hash<_Tp>, equal_to<_Tp>>
where
    __hash_impl<_Tp>: functional::Call<_Tp>,
    equal_to<_Tp>: operator::Call<_Tp>,
{
    #[inline(always)]
    unsafe fn find(&self, __k: Ptr<_Tp>) -> __hash_iterator<Ptr<__hash_node<_Tp, _Tp>>> {
        <__hash_table<_Tp, functional::hash<_Tp>, equal_to<_Tp>>>::find_mut(self, __k)
    }
}

impl<_Key: Copy, T: Copy, U: Copy, V: Copy> Find<_Key, __hash_value_type<_Key, T>, pair<_Key, T>>
    for __hash_table<
        __hash_value_type<_Key, T>,
        __unordered_map_hasher<_Key, pair<_Key, T>, U, V>,
        __unordered_map_equal<_Key, pair<_Key, T>, V, U>,
        pair<_Key, T>,
    >
where
    __unordered_map_hasher<_Key, pair<_Key, T>, U, V>: Call<_Key>,
    __unordered_map_equal<_Key, pair<_Key, T>, V, U>: CallLoadOpWithLoadOp<_Key, T>,
{
    #[inline(always)]
    unsafe fn find(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_iterator<Ptr<__hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>> {
        __hash_table::<
            __hash_value_type<_Key, T>,
            __unordered_map_hasher<_Key, pair<_Key, T>, U, V>,
            __unordered_map_equal<_Key, pair<_Key, T>, V, U>,
            pair<_Key, T>,
        >::find_mut(self, __k)
    }
}

impl<T: Copy> Find<shared_ptr<T>, shared_ptr<T>, shared_ptr<T>>
    for __hash_table<shared_ptr<T>, HashSharedPtr<shared_ptr<T>>, equal_to<shared_ptr<T>>>
{
    #[inline(always)]
    unsafe fn find(&self, __k: Ptr<shared_ptr<T>>) -> __hash_iterator<Ptr<__hash_node<shared_ptr<T>, shared_ptr<T>>>> {
        <__hash_table<shared_ptr<T>, HashSharedPtr<shared_ptr<T>>, equal_to<shared_ptr<T>>>>::find_mut(self, __k)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__hash_table<string, HashBasicString, equal_to<string>> as Find<string, string, string>: find(&self, __k: Ptr<string>) -> __hash_iterator<Ptr<__hash_node<string, string>>> = Self::find_mut);
#[cfg(feature = "v8")]
rt::forward!(__hash_table<Ptr<CodeEntry>, CodeEntryHasher, CodeEntryEquals> as Find<Ptr<CodeEntry>, Ptr<CodeEntry>, Ptr<CodeEntry>>: find(&self, __k: Ptr<Ptr<CodeEntry>>) -> __hash_iterator<Ptr<__hash_node<Ptr<CodeEntry>, Ptr<CodeEntry>>>> = Self::find_mut);
#[cfg(feature = "v8")]
rt::forward!(HashTableStringHandleHash as unordered_set::Find<Handle_2<String>>: find(&self, __k: Ptr<Handle_2<String>>) -> HashIteratorString = Self::find_mut);
#[cfg(feature = "v8")]
rt::forward!(__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe> as Find<TaggedHeapObject, TaggedHeapObject, TaggedHeapObject>: find(&self, __k: Ptr<TaggedHeapObject>) -> __hash_iterator<Ptr<__hash_node<TaggedHeapObject, TaggedHeapObject>>> = Self::find_mut);
#[cfg(feature = "v8")]
rt::forward!(__hash_table<TaggedObject, ObjectHasher, equal_to<TaggedObject>> as Find<TaggedObject, TaggedObject, TaggedObject>: find(&self, __k: Ptr<TaggedObject>) -> __hash_iterator<Ptr<__hash_node<TaggedObject, TaggedObject>>> = Self::find_mut);
#[cfg(feature = "v8")]
rt::forward!(HashTableNodeNodeZoneAllocator as unordered_set::Find<Ptr<Node>>: find(&self, __k: Ptr<Ptr<Node>>) -> __hash_iterator<Ptr<__hash_node<Ptr<Node>, Ptr<Node>>>> = Self::find_mut);
#[cfg(feature = "v8")]
rt::forward!(HashTableZoneAllocator<Ptr<Node>, NodeHashCode, NodeEquals, Ptr<Node>> as unordered_set::Find<Ptr<Node>>: find(&self, __k: Ptr<Ptr<Node>>) -> __hash_iterator<Ptr<__hash_node<Ptr<Node>, Ptr<Node>>>> = Self::find_mut);
#[cfg(feature = "v8")]
rt::forward!(__hash_table<String16, HashString16, equal_to<String16>> as Find<String16, String16, String16>: find(&self, __k: Ptr<String16>) -> __hash_iterator<Ptr<__hash_node<String16, String16>>> = Self::find_mut);

impl<T: Copy> FindBasicBlock<Ptr<T>, Ptr<T>, Ptr<T>> for __hash_table<Ptr<T>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>> {
    #[inline(always)]
    unsafe fn find(&self, __k: Ptr<Ptr<T>>) -> __hash_const_iterator<Ptr<__hash_node<Ptr<T>, Ptr<T>>>> {
        <__hash_table<Ptr<T>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>>::find_2(self, __k)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__hash_table<Ptr<MemoryChunk>, HashMemoryChunk, equal_to<Ptr<MemoryChunk>>> as FindBasicBlock<Ptr<MemoryChunk>, Ptr<MemoryChunk>, Ptr<MemoryChunk>>: find(&self, __k: Ptr<Ptr<MemoryChunk>>) -> __hash_const_iterator<Ptr<__hash_node<Ptr<MemoryChunk>, Ptr<MemoryChunk>>>> = Self::find_memory_chunk);

#[cfg(feature = "v8")]
impl<T: Copy> FindOperation<Ptr<T>> for HashTableZoneAllocator<Ptr<T>, hash<Ptr<T>>, equal_to<Ptr<T>>, Ptr<T>>
where
    Ptr<T>: HashValue<T>,
{
    #[inline(always)]
    unsafe fn find(&self, __k: Ptr<Ptr<T>>) -> __hash_const_iterator<Ptr<__hash_node<Ptr<T>, Ptr<T>>>> {
        HashTableZoneAllocator::<Ptr<T>, hash<Ptr<T>>, equal_to<Ptr<T>>, Ptr<T>>::find(self, __k)
    }
}

impl<_Tp: Copy> FindBasicBlock<_Tp, _Tp, _Tp> for __hash_table<_Tp, functional::hash<_Tp>, equal_to<_Tp>>
where
    __hash_impl<_Tp>: functional::Call<_Tp>,
    equal_to<_Tp>: operator::Call<_Tp>,
{
    #[inline(always)]
    unsafe fn find(&self, __k: Ptr<_Tp>) -> __hash_const_iterator<Ptr<__hash_node<_Tp, _Tp>>> {
        <__hash_table<_Tp, functional::hash<_Tp>, equal_to<_Tp>>>::find_2(self, __k)
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, T: Copy> unordered_map::Find<_Key, T>
    for HashTableZoneAllocator<
        __hash_value_type<_Key, T>,
        __unordered_map_hasher<_Key, pair<_Key, T>, hash<_Key>, equal_to<_Key>>,
        __unordered_map_equal<_Key, pair<_Key, T>, equal_to<_Key>, hash<_Key>>,
        pair<_Key, T>,
    >
where
    __unordered_map_hasher<_Key, pair<_Key, T>, hash<_Key>, equal_to<_Key>>: CallBlock<_Key>,
    equal_to<_Key>: operator::Call<_Key>,
{
    #[inline(always)]
    unsafe fn find(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_const_iterator<Ptr<__hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>> {
        HashTableZoneAllocator::<
            __hash_value_type<_Key, T>,
            __unordered_map_hasher<_Key, pair<_Key, T>, hash<_Key>, equal_to<_Key>>,
            __unordered_map_equal<_Key, pair<_Key, T>, equal_to<_Key>, hash<_Key>>,
            pair<_Key, T>,
        >::find_2(self, __k)
    }
}

impl<_Key: Copy, T: Copy, U: Copy, V: Copy> FindBasicBlock<_Key, __hash_value_type<_Key, T>, pair<_Key, T>>
    for __hash_table<
        __hash_value_type<_Key, T>,
        __unordered_map_hasher<_Key, pair<_Key, T>, U, V>,
        __unordered_map_equal<_Key, pair<_Key, T>, V, U>,
        pair<_Key, T>,
    >
where
    __unordered_map_hasher<_Key, pair<_Key, T>, U, V>: Call<_Key>,
    __unordered_map_equal<_Key, pair<_Key, T>, V, U>: CallLoadOpWithLoadOp<_Key, T>,
{
    #[inline(always)]
    unsafe fn find(
        &self,
        __k: Ptr<_Key>,
    ) -> __hash_const_iterator<Ptr<__hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>> {
        __hash_table::<
            __hash_value_type<_Key, T>,
            __unordered_map_hasher<_Key, pair<_Key, T>, U, V>,
            __unordered_map_equal<_Key, pair<_Key, T>, V, U>,
            pair<_Key, T>,
        >::find(self, __k)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableProcessedFeedback as unordered_map::Find<FeedbackSource, Ptr<ProcessedFeedback>>: find(&self, __k: Ptr<FeedbackSource>) -> __hash_const_iterator<Ptr<HashNodeProcessedFeedback>> = Self::find);
#[cfg(feature = "testing")]
rt::forward!(__hash_table<string, HashBasicString, equal_to<string>> as FindBasicBlock<string, string, string>: find(&self, __k: Ptr<string>) -> __hash_const_iterator<Ptr<__hash_node<string, string>>> = Self::find_string_2);
#[cfg(feature = "v8")]
rt::forward!(HashTableStringStringHandleHash as FindOperation<Handle_2<String>>: find(&self, __k: Ptr<Handle_2<String>>) -> HashConstIteratorString = Self::find);
#[cfg(feature = "v8")]
rt::forward!(__hash_table<TaggedHeapObject, ObjectHasher, equal_to<TaggedHeapObject>> as FindBasicBlock<TaggedHeapObject, TaggedHeapObject, TaggedHeapObject>: find(&self, __k: Ptr<TaggedHeapObject>) -> __hash_const_iterator<Ptr<__hash_node<TaggedHeapObject, TaggedHeapObject>>> = Self::find_heap_object);
#[cfg(feature = "v8")]
rt::forward!(__hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe> as FindBasicBlock<TaggedHeapObject, TaggedHeapObject, TaggedHeapObject>: find(&self, __k: Ptr<TaggedHeapObject>) -> __hash_const_iterator<Ptr<__hash_node<TaggedHeapObject, TaggedHeapObject>>> = Self::find);

impl<_Tp: Copy> FindBasicBlock<_Tp, _Tp, _Tp> for __hash_table<_Tp, hash<_Tp>, equal_to<_Tp>>
where
    Ptr<_Tp>: HashValue<_Tp>,
    equal_to<_Tp>: operator::Call<Ptr<_Tp>>,
{
    #[inline(always)]
    unsafe fn find(&self, __k: Ptr<_Tp>) -> __hash_const_iterator<Ptr<__hash_node<_Tp, _Tp>>> {
        <__hash_table<_Tp, hash<_Tp>, equal_to<_Tp>>>::find_2(self, __k)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__hash_table<String16, HashString16, equal_to<String16>> as FindBasicBlock<String16, String16, String16>: find(&self, __k: Ptr<String16>) -> __hash_const_iterator<Ptr<__hash_node<String16, String16>>> = Self::find_string16);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    HashTableZoneAllocator<
        __hash_value_type<T, ZoneVector<Ptr<U>>>,
        __unordered_map_hasher<T, pair<T, ZoneVector<Ptr<U>>>, hash<T>, equal_to<T>>,
        __unordered_map_equal<T, pair<T, ZoneVector<Ptr<U>>>, equal_to<T>, hash<T>>,
        pair<T, ZoneVector<Ptr<U>>>,
    >
{
    pub unsafe fn __construct_node_zone_vector(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<ZoneVector<Ptr<U>>>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, ZoneVector<Ptr<U>>>, pair<T, ZoneVector<Ptr<U>>>>,
        __hash_node_destructor<
            ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<Ptr<U>>>, pair<T, ZoneVector<Ptr<U>>>>>,
        >,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, ZoneVector<Ptr<U>>>, pair<T, ZoneVector<Ptr<U>>>>,
            __hash_node_destructor<
                ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<Ptr<U>>>, pair<T, ZoneVector<Ptr<U>>>>>,
            >,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, ZoneVector<Ptr<U>>>, hash<T>, equal_to<T>>: CallPair<T, ZoneVector<Ptr<U>>>,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, ZoneVector<Ptr<U>>>, pair<T, ZoneVector<Ptr<U>>>>,
            __hash_node_destructor<
                ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<Ptr<U>>>, pair<T, ZoneVector<Ptr<U>>>>>,
            >,
        >>::with_ptr_move(
            allocator_traits::<
                ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<Ptr<U>>>, pair<T, ZoneVector<Ptr<U>>>>>,
            >::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_value_type_i32::<
            _,
            _,
            _,
            ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<Ptr<U>>>, pair<T, ZoneVector<Ptr<U>>>>>,
        >(h.deref(), /* hash = */ 0, na, *__args, __args_2);
        h.get_deleter().m().__value_constructed = true;
        h.arrow().m().__hash =
            <__unordered_map_hasher<T, pair<T, ZoneVector<Ptr<U>>>, hash<T>, equal_to<T>> as CallPair<
                T,
                ZoneVector<Ptr<U>>,
            >>::call(&self.hash_function_mut(), h.arrow().__get_value());
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_zone_vector(
        &self,
        __hash: usize,
        __args: Ptr<T>,
        __args_2: Ptr<ZoneVector<Ptr<U>>>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, ZoneVector<Ptr<U>>>, pair<T, ZoneVector<Ptr<U>>>>,
        __hash_node_destructor<
            ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<Ptr<U>>>, pair<T, ZoneVector<Ptr<U>>>>>,
        >,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, ZoneVector<Ptr<U>>>, pair<T, ZoneVector<Ptr<U>>>>,
            __hash_node_destructor<
                ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<Ptr<U>>>, pair<T, ZoneVector<Ptr<U>>>>>,
            >,
        >: rt::Destroy,
    {
        let na = self.__node_alloc_mut();
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, ZoneVector<Ptr<U>>>, pair<T, ZoneVector<Ptr<U>>>>,
            __hash_node_destructor<
                ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<Ptr<U>>>, pair<T, ZoneVector<Ptr<U>>>>>,
            >,
        >>::with_ptr_move(
            allocator_traits::<
                ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<Ptr<U>>>, pair<T, ZoneVector<Ptr<U>>>>>,
            >::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_hash_value_type_usize::<
            _,
            _,
            _,
            ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<Ptr<U>>>, pair<T, ZoneVector<Ptr<U>>>>>,
        >(h.deref(), /* hash = */ __hash, na, *__args, __args_2);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table<string, HashBasicString, equal_to<string>> {
    pub unsafe fn __construct_node<_Args0: Copy>(&self, __args: Ptr<string>) -> UniquePtrStringHashNode
    where
        Ptr<string>: ConstructAtChunkSourceChunk<Ptr<string>, _Args0, 0, 0, false>,
    {
        let na = self.__node_alloc_mut();
        let mut h = UniquePtrStringHashNode::with_ptr_move(
            allocator_traits::<allocator<__hash_node<string, string>>>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node_2::<
            _Args0,
            string,
            string,
            allocator<__hash_node<string, string>>,
            Ptr<string>,
            allocator<__hash_node<string, string>>,
            false,
        >(h.deref(), /* hash = */ 0, *na, __args);
        h.get_deleter().m().__value_constructed = true;
        h.m().__hash = self.hash_function_mut().call(h.__get_value());
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "v8")]
impl HashTableModule {
    pub unsafe fn __construct_node<_Args0: Copy>(&self, __args: Ptr<Handle_2<Module>>) -> UniquePtrModuleZoneAllocator {
        let na = self.__node_alloc_mut();
        let mut h = UniquePtrModuleZoneAllocator::with_ptr_move(
            allocator_traits::<ZoneAllocatorModule>::allocate(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_hash_node_2::<_Args0, _, _, _, _, ZoneAllocatorModule, false>(
            h.deref(),
            /* hash = */ 0,
            na,
            *__args,
        );
        h.get_deleter().m().__value_constructed = true;
        h.m().__hash = self.hash_function_mut().call(DirectHandle::from_handle(*h.__get_value()));
        core::mem::forget(_h);
        h
    }
}

pub trait ConstructAt<T, U, _Args1, _Args2>: Sized {
    unsafe fn __construct_at(__location: Self, __args: i32, __args_2: T, __args_3: U) -> Self;
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> ConstructNode<Ptr<T>, Ptr<T>, Ptr<U>> for __hash_table<Ptr<T>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>
where
    unique_ptr_2<__hash_node<Ptr<T>, Ptr<T>>, __hash_node_destructor<allocator<__hash_node<Ptr<T>, Ptr<T>>>>>:
        rt::Destroy,
    Ptr<Ptr<T>>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<U>, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: Ptr<T>,
    ) -> unique_ptr_2<__hash_node<Ptr<T>, Ptr<T>>, __hash_node_destructor<allocator<__hash_node<Ptr<T>, Ptr<T>>>>> {
        <__hash_table<Ptr<T>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>>::__construct_node::<U>(self, __args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__hash_table<Ptr<MemoryChunk>, HashMemoryChunk, equal_to<Ptr<MemoryChunk>>> as ConstructNode<Ptr<MemoryChunk>, Ptr<MemoryChunk>, Ptr<MemoryChunk>>: __construct_node(&self, __args: Ptr<MemoryChunk>) -> UniquePtrMemoryChunkHashNode = Self::__construct_node);
#[cfg(feature = "v8")]
rt::forward!(HashTableZoneAllocator<Ptr<CompilationDependency>, CompilationDependencyHash, CompilationDependencyEqual, Ptr<CompilationDependency>> as ConstructNodeOperation<Ptr<CompilationDependency>, Ptr<Ptr<CompilationDependency>>>: __construct_node(&self, __args: Ptr<Ptr<CompilationDependency>>) -> UniquePtrCompilationDependency = Self::__construct_node);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> ConstructNodeOperation<Ptr<T>, Ptr<U>>
    for HashTableZoneAllocator<Ptr<T>, hash<Ptr<T>>, equal_to<Ptr<T>>, Ptr<T>>
where
    unique_ptr_2<__hash_node<Ptr<T>, Ptr<T>>, __hash_node_destructor<ZoneAllocator<__hash_node<Ptr<T>, Ptr<T>>>>>:
        rt::Destroy,
    Ptr<Ptr<T>>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<U>, 0, 0, false>,
    Ptr<T>: HashValue<T>,
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: Ptr<Ptr<T>>,
    ) -> unique_ptr_2<__hash_node<Ptr<T>, Ptr<T>>, __hash_node_destructor<ZoneAllocator<__hash_node<Ptr<T>, Ptr<T>>>>>
    {
        HashTableZoneAllocator::<Ptr<T>, hash<Ptr<T>>, equal_to<Ptr<T>>, Ptr<T>>::__construct_node::<U>(self, __args)
    }
}

impl<T: Copy, _Tp: Copy, _Args0: Copy> ConstructNode<T, _Tp, _Args0>
    for __hash_table<_Tp, functional::hash<_Tp>, equal_to<_Tp>>
where
    unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
    Ptr<_Tp>: ConstructAtChunkSourceChunk<T, _Args0, 0, 0, false>,
    __hash_impl<_Tp>: functional::Call<_Tp>,
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: T,
    ) -> unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>> {
        <__hash_table<_Tp, functional::hash<_Tp>, equal_to<_Tp>>>::__construct_node::<_Args0, T>(self, __args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableConstant as ConstructNodeNode<i32, Constant, Ptr<i32>, Ptr<Constant>>: __construct_node(&self, __args: Ptr<i32>, __args_2: Ptr<Constant>) -> unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>> = Self::__construct_node_constant);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> ConstructNodeNode<T, ZoneVector<Ptr<U>>, Ptr<T>, ZoneVector<Ptr<U>>>
    for HashTableZoneAllocator<
        __hash_value_type<T, ZoneVector<Ptr<U>>>,
        __unordered_map_hasher<T, pair<T, ZoneVector<Ptr<U>>>, hash<T>, equal_to<T>>,
        __unordered_map_equal<T, pair<T, ZoneVector<Ptr<U>>>, equal_to<T>, hash<T>>,
        pair<T, ZoneVector<Ptr<U>>>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, ZoneVector<Ptr<U>>>, pair<T, ZoneVector<Ptr<U>>>>,
        __hash_node_destructor<
            ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<Ptr<U>>>, pair<T, ZoneVector<Ptr<U>>>>>,
        >,
    >: rt::Destroy,
    __unordered_map_hasher<T, pair<T, ZoneVector<Ptr<U>>>, hash<T>, equal_to<T>>: CallPair<T, ZoneVector<Ptr<U>>>,
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: Ptr<T>,
        __args_2: Ptr<ZoneVector<Ptr<U>>>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, ZoneVector<Ptr<U>>>, pair<T, ZoneVector<Ptr<U>>>>,
        __hash_node_destructor<
            ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<Ptr<U>>>, pair<T, ZoneVector<Ptr<U>>>>>,
        >,
    > {
        HashTableZoneAllocator::<
            __hash_value_type<T, ZoneVector<Ptr<U>>>,
            __unordered_map_hasher<T, pair<T, ZoneVector<Ptr<U>>>, hash<T>, equal_to<T>>,
            __unordered_map_equal<T, pair<T, ZoneVector<Ptr<U>>>, equal_to<T>, hash<T>>,
            pair<T, ZoneVector<Ptr<U>>>,
        >::__construct_node_zone_vector(self, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> ConstructNode<Ptr<shared_ptr<T>>, shared_ptr<T>, Ptr<shared_ptr<T>>>
    for __hash_table<shared_ptr<T>, HashSharedPtr<shared_ptr<T>>, equal_to<shared_ptr<T>>>
where
    unique_ptr_2<
        __hash_node<shared_ptr<T>, shared_ptr<T>>,
        __hash_node_destructor<allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>>,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node(
        &self,
        __args: Ptr<shared_ptr<T>>,
    ) -> unique_ptr_2<
        __hash_node<shared_ptr<T>, shared_ptr<T>>,
        __hash_node_destructor<allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>>,
    > {
        <__hash_table<shared_ptr<T>, HashSharedPtr<shared_ptr<T>>, equal_to<shared_ptr<T>>>>::__construct_node(
            self, __args,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableWasmWrapperHandleSharedPtrWasmWrapperHandle as ConstructNode<Ptr<shared_ptr<WasmWrapperHandle>>, shared_ptr<WasmWrapperHandle>, shared_ptr<WasmWrapperHandle>>: __construct_node(&self, __args: Ptr<shared_ptr<WasmWrapperHandle>>) -> UniquePtrWasmWrapperHandle = Self::__construct_node_wasm_wrapper_handle);

impl<_Args0: Copy> ConstructNode<Ptr<string>, string, _Args0>
    for __hash_table<string, HashBasicString, equal_to<string>>
where
    Ptr<string>: ConstructAtChunkSourceChunk<Ptr<string>, _Args0, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn __construct_node(&self, __args: Ptr<string>) -> UniquePtrStringHashNode {
        <__hash_table<string, HashBasicString, equal_to<string>>>::__construct_node::<_Args0>(self, __args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__hash_table<Ptr<CodeEntry>, CodeEntryHasher, CodeEntryEquals> as ConstructNode<Ptr<CodeEntry>, Ptr<CodeEntry>, Ptr<Ptr<CodeEntry>>>: __construct_node(&self, __args: Ptr<CodeEntry>) -> UniquePtrCodeEntry = Self::__construct_node);
#[cfg(feature = "v8")]
rt::forward!(HashTableHeapObjectHandle as ConstructNode<Handle_2<HeapObject>, Handle_2<HeapObject>, Ptr<Handle_2<HeapObject>>>: __construct_node(&self, __args: Handle_2<HeapObject>) -> UniquePtrHeapObjectHandle = Self::__construct_node);

#[cfg(feature = "v8")]
impl<_Args0: Copy> ConstructNodeOperation<Handle_2<Module>, _Args0> for HashTableModule {
    #[inline(always)]
    unsafe fn __construct_node(&self, __args: Ptr<Handle_2<Module>>) -> UniquePtrModuleZoneAllocator {
        HashTableModule::__construct_node::<_Args0>(self, __args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableStringHandleHash as ConstructNodeOperation<Handle_2<String>, Ptr<Handle_2<String>>>: __construct_node(&self, __args: Ptr<Handle_2<String>>) -> UniquePtrStringHandle = Self::__construct_node);
#[cfg(feature = "v8")]
rt::forward!(HashTableStringStringHandleHash as ConstructNodeOperation<Handle_2<String>, Ptr<Handle_2<String>>>: __construct_node(&self, __args: Ptr<Handle_2<String>>) -> UniquePtrStringHandle = Self::__construct_node);

#[cfg(feature = "v8")]
impl<_Equal: Copy> ConstructNode<TaggedHeapObject, TaggedHeapObject, Ptr<TaggedHeapObject>>
    for __hash_table<TaggedHeapObject, ObjectHasher, _Equal>
{
    #[inline(always)]
    unsafe fn __construct_node(&self, __args: TaggedHeapObject) -> UniquePtrHeapObjectTagged {
        <__hash_table<TaggedHeapObject, ObjectHasher, _Equal>>::__construct_node(self, __args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__hash_table<TaggedObject, ObjectHasher, equal_to<TaggedObject>> as ConstructNode<TaggedObject, TaggedObject, TaggedObject>: __construct_node(&self, __args: TaggedObject) -> UniquePtrObjectTagged = Self::__construct_node);
#[cfg(feature = "v8")]
rt::forward!(HashTableSourceTextModule as ConstructNodeOperation<Tagged<SourceTextModule>, Ptr<Tagged<SourceTextModule>>>: __construct_node(&self, __args: Ptr<Tagged<SourceTextModule>>) -> UniquePtrSourceTextModuleTagged = Self::__construct_node);
#[cfg(feature = "v8")]
rt::forward!(HashTableZoneAllocator<Ptr<Node>, NodeHashCode, NodeEquals, Ptr<Node>> as ConstructNodeOperation<Ptr<Node>, Ptr<Ptr<Node>>>: __construct_node(&self, __args: Ptr<Ptr<Node>>) -> UniquePtrNodeHashNodeZoneAllocator = Self::__construct_node);
#[cfg(feature = "unittests")]
rt::forward!(HashTableOpIndexOpIndexAllocator as ConstructNode<OpIndex, OpIndex, Ptr<OpIndex>>: __construct_node(&self, __args: OpIndex) -> UniquePtrOpIndexHashNodeAllocator = Self::__construct_node_op_index);
#[cfg(feature = "v8")]
rt::forward!(HashTableOpIndexOpIndexZoneAllocator as ConstructNodeOperation<OpIndex, Ptr<OpIndex>>: __construct_node(&self, __args: Ptr<OpIndex>) -> UniquePtrOpIndexHashNodeZoneAllocator = Self::__construct_node);
#[cfg(feature = "unittests")]
rt::forward!(HashTableCanonicalTypeIndex as ConstructNode<CanonicalTypeIndex, CanonicalTypeIndex, Ptr<CanonicalTypeIndex>>: __construct_node(&self, __args: CanonicalTypeIndex) -> UniquePtrCanonicalTypeIndex = Self::__construct_node_canonical_type_index);
#[cfg(feature = "v8")]
rt::forward!(__hash_table<String16, HashString16, equal_to<String16>> as ConstructNode<Ptr<String16>, String16, Ptr<String16>>: __construct_node(&self, __args: Ptr<String16>) -> UniquePtrString16HashNode = Self::__construct_node);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy>
    __hash_table<
        __hash_value_type<Ptr<T>, Ptr<U>>,
        __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, Ptr<U>>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>,
        __unordered_map_equal<Ptr<T>, pair<Ptr<T>, Ptr<U>>, equal_to<Ptr<T>>, HashPtr<Ptr<T>>>,
        pair<Ptr<T>, Ptr<U>>,
    >
{
    #[cfg(feature = "torque_base")]
    pub unsafe fn __construct_node_hash_piecewise_construct_t_tuple_tuple_2(
        &self,
        __hash: usize,
        __args: piecewise_construct_t,
        __args_2: tuple_1<Ptr<Ptr<T>>>,
        __args_3: tuple_0,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<Ptr<T>, Ptr<U>>, pair<Ptr<T>, Ptr<U>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<Ptr<T>, Ptr<U>>, pair<Ptr<T>, Ptr<U>>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<Ptr<T>, Ptr<U>>, pair<Ptr<T>, Ptr<U>>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<Ptr<T>, Ptr<U>>, pair<Ptr<T>, Ptr<U>>>>>,
        >: rt::Destroy,
        pair<Ptr<T>, Ptr<U>>: New<Ptr<T>, Ptr<Ptr<T>>>,
    {
        let na: Ptr<allocator<__hash_node<__hash_value_type<Ptr<T>, Ptr<U>>, pair<Ptr<T>, Ptr<U>>>>> =
            self.__node_alloc_mut();
        let mut h: unique_ptr_2<
            __hash_node<__hash_value_type<Ptr<T>, Ptr<U>>, pair<Ptr<T>, Ptr<U>>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<Ptr<T>, Ptr<U>>, pair<Ptr<T>, Ptr<U>>>>>,
        > = <unique_ptr_2<
            __hash_node<__hash_value_type<Ptr<T>, Ptr<U>>, pair<Ptr<T>, Ptr<U>>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<Ptr<T>, Ptr<U>>, pair<Ptr<T>, Ptr<U>>>>>,
        >>::with_ptr_move(allocator_traits::allocate_2(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(h.p());
        __construct_at_ref::<
            __hash_node<__hash_value_type<Ptr<T>, Ptr<U>>, pair<Ptr<T>, Ptr<U>>>,
            Ptr<usize>,
            Ptr<piecewise_construct_t>,
            tuple_1<Ptr<Ptr<T>>>,
            tuple_0,
            usize,
            allocator<__hash_node<__hash_value_type<Ptr<T>, Ptr<U>>, pair<Ptr<T>, Ptr<U>>>>,
            piecewise_construct_t,
            allocator<__hash_node<__hash_value_type<Ptr<T>, Ptr<U>>, pair<Ptr<T>, Ptr<U>>>>,
        >(h.deref(), /* hash = */ __hash, *na, __args, __args_2, __args_3);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

pub trait ConstructAtLoadOp<T, U, V, W, X, _Args0, _Args1, _Args2, _Args3, _Args4, Y, Z>: Sized {
    unsafe fn __construct_at(__location: Self, __args: T, __args_2: U, __args_3: V, __args_4: W, __args_5: X) -> Self;
}

pub trait ConstructAtBasicBlock<T, U, V, W, _Args0, _Args1, _Args2, _Args3>: Sized {
    unsafe fn __construct_at(__location: Self, __args: T, __args_2: U, __args_3: V, __args_4: W) -> Self;
}

impl<T: Copy, U: Copy> ConstructNodeHash<Ptr<T>, Ptr<T>, Ptr<T>, Ptr<U>, false>
    for __hash_table<Ptr<T>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>
where
    unique_ptr_2<__hash_node<Ptr<T>, Ptr<T>>, __hash_node_destructor<allocator<__hash_node<Ptr<T>, Ptr<T>>>>>:
        rt::Destroy,
    Ptr<Ptr<T>>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<U>, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<T>,
    ) -> unique_ptr_2<__hash_node<Ptr<T>, Ptr<T>>, __hash_node_destructor<allocator<__hash_node<Ptr<T>, Ptr<T>>>>> {
        <__hash_table<Ptr<T>, HashPtr<Ptr<T>>, equal_to<Ptr<T>>>>::__construct_node_hash::<Ptr<U>, Ptr<T>, false>(
            self, __hash, __args,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(__hash_table<Ptr<MemoryChunk>, HashMemoryChunk, equal_to<Ptr<MemoryChunk>>> as ConstructNodeHash<Ptr<MemoryChunk>, Ptr<MemoryChunk>, Ptr<MemoryChunk>, Ptr<MemoryChunk>, false>: __construct_node_hash(&self, __hash: usize, __args: Ptr<MemoryChunk>) -> UniquePtrMemoryChunkHashNode = <__hash_table<Ptr<MemoryChunk>, HashMemoryChunk, equal_to<Ptr<MemoryChunk>>>>::__construct_node_hash::<Ptr<MemoryChunk>, Ptr<MemoryChunk>, false>);

impl<T: Copy, U: Copy> ConstructNodeHash<T, T, T, U, false> for __hash_table<T, functional::hash<T>, equal_to<T>>
where
    unique_ptr_2<__hash_node<T, T>, __hash_node_destructor<allocator<__hash_node<T, T>>>>: rt::Destroy,
    Ptr<T>: ConstructAtChunkSourceChunk<T, U, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: T,
    ) -> unique_ptr_2<__hash_node<T, T>, __hash_node_destructor<allocator<__hash_node<T, T>>>> {
        <__hash_table<T, functional::hash<T>, equal_to<T>>>::__construct_node_hash::<U, T, false>(self, __hash, __args)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const N: bool>
    ConstructNodeHash<T, __hash_value_type<U, V>, pair<U, V>, W, N>
    for __hash_table<
        __hash_value_type<U, V>,
        __unordered_map_hasher<U, pair<U, V>, X, equal_to<U>>,
        __unordered_map_equal<U, pair<U, V>, equal_to<U>, X>,
        pair<U, V>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<U, V>, pair<U, V>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<U, V>, pair<U, V>>>>,
    >: rt::Destroy,
    Ptr<pair<U, V>>: ConstructAtChunkSourceChunk<T, W, 0, 0, N>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: T,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<U, V>, pair<U, V>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<U, V>, pair<U, V>>>>,
    > {
        __hash_table::<
            __hash_value_type<U, V>,
            __unordered_map_hasher<U, pair<U, V>, X, equal_to<U>>,
            __unordered_map_equal<U, pair<U, V>, equal_to<U>, X>,
            pair<U, V>,
        >::__construct_node_hash::<W, T, N>(self, __hash, __args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableWasmWrapperHandleSharedPtrWasmWrapperHandle as ConstructNodeHash<Ptr<shared_ptr<WasmWrapperHandle>>, shared_ptr<WasmWrapperHandle>, shared_ptr<WasmWrapperHandle>, shared_ptr<WasmWrapperHandle>, false>: __construct_node_hash(&self, __hash: usize, __args: Ptr<shared_ptr<WasmWrapperHandle>>) -> UniquePtrWasmWrapperHandle = Self::__construct_node_hash::<shared_ptr<WasmWrapperHandle>, Ptr<shared_ptr<WasmWrapperHandle>>, false>);

impl<T: Copy> ConstructNodeHash<Ptr<string>, string, string, T, false>
    for __hash_table<string, HashBasicString, equal_to<string>>
where
    Ptr<string>: ConstructAtChunkSourceChunk<Ptr<string>, T, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(&self, __hash: usize, __args: Ptr<string>) -> UniquePtrStringHashNode {
        <__hash_table<string, HashBasicString, equal_to<string>>>::__construct_node_hash::<T, Ptr<string>, false>(
            self, __hash, __args,
        )
    }
}

#[cfg(feature = "v8")]
impl ConstructNodeHash<Builtin, Builtin, Builtin, Ptr<Builtin>, false>
    for __hash_table<Builtin, HashBuiltin, equal_to<i32>>
{
    #[inline(always)]
    unsafe fn __construct_node_hash(&self, __hash: usize, __args: Builtin) -> UniquePtrI32HashNode {
        <__hash_table<Builtin, HashBuiltin, equal_to<i32>>>::__construct_node_hash::<Ptr<Builtin>, Builtin, false>(
            self, __hash, __args,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(__hash_table<Ptr<CodeEntry>, CodeEntryHasher, CodeEntryEquals> as ConstructNodeHash<Ptr<CodeEntry>, Ptr<CodeEntry>, Ptr<CodeEntry>, Ptr<Ptr<CodeEntry>>, false>: __construct_node_hash(&self, __hash: usize, __args: Ptr<CodeEntry>) -> UniquePtrCodeEntry = <__hash_table<Ptr<CodeEntry>, CodeEntryHasher, CodeEntryEquals>>::__construct_node_hash::<Ptr<Ptr<CodeEntry>>, Ptr<CodeEntry>, false>);
#[cfg(feature = "v8")]
rt::forward!(HashTableHeapObjectHandle as ConstructNodeHash<Handle_2<HeapObject>, Handle_2<HeapObject>, Handle_2<HeapObject>, Ptr<Handle_2<HeapObject>>, false>: __construct_node_hash(&self, __hash: usize, __args: Handle_2<HeapObject>) -> UniquePtrHeapObjectHandle = Self::__construct_node_hash::<Ptr<Handle_2<HeapObject>>, Handle_2<HeapObject>, false>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> ConstructNodeHash<T, T, T, U, false> for __hash_table<T, ObjectHasher, V>
where
    unique_ptr_2<__hash_node<T, T>, __hash_node_destructor<allocator<__hash_node<T, T>>>>: rt::Destroy,
    Ptr<T>: ConstructAtChunkSourceChunk<T, U, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: T,
    ) -> unique_ptr_2<__hash_node<T, T>, __hash_node_destructor<allocator<__hash_node<T, T>>>> {
        <__hash_table<T, ObjectHasher, V>>::__construct_node_hash::<U, T, false>(self, __hash, __args)
    }
}

impl<T: Copy, U: Copy> ConstructNodeHash<T, U, U, Ptr<U>, false> for __hash_table<U, hash<U>, equal_to<U>>
where
    unique_ptr_2<__hash_node<U, U>, __hash_node_destructor<allocator<__hash_node<U, U>>>>: rt::Destroy,
    Ptr<U>: ConstructAtChunkSourceChunk<T, Ptr<U>, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: T,
    ) -> unique_ptr_2<__hash_node<U, U>, __hash_node_destructor<allocator<__hash_node<U, U>>>> {
        <__hash_table<U, hash<U>, equal_to<U>>>::__construct_node_hash::<Ptr<U>, T, false>(self, __hash, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__hash_table<NodeType, crate::test_::unittests::copies::lib::functional::HashNodeType, equal_to<u32>> as ConstructNodeHash<NodeType, NodeType, NodeType, Ptr<NodeType>, false>: __construct_node_hash(&self, __hash: usize, __args: NodeType) -> UniquePtrU32HashNode = <__hash_table<NodeType, crate::test_::unittests::copies::lib::functional::HashNodeType, equal_to<u32>>>::__construct_node_hash::<Ptr<NodeType>, NodeType, false>);
#[cfg(feature = "v8")]
rt::forward!(__hash_table<String16, HashString16, equal_to<String16>> as ConstructNodeHash<Ptr<String16>, String16, String16, Ptr<String16>, false>: __construct_node_hash(&self, __hash: usize, __args: Ptr<String16>) -> UniquePtrString16HashNode = <__hash_table<String16, HashString16, equal_to<String16>>>::__construct_node_hash::<Ptr<String16>, Ptr<String16>, false>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy> ConstructNodeHashCompilationDependency<T, T, T, Ptr<U>>
    for HashTableZoneAllocator<T, V, W, T>
where
    unique_ptr_2<__hash_node<T, T>, __hash_node_destructor<ZoneAllocator<__hash_node<T, T>>>>: rt::Destroy,
    Ptr<T>: ConstructAtChunkSourceChunk<T, Ptr<U>, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<T>,
    ) -> unique_ptr_2<__hash_node<T, T>, __hash_node_destructor<ZoneAllocator<__hash_node<T, T>>>> {
        HashTableZoneAllocator::<T, V, W, T>::__construct_node_hash::<Ptr<U>>(self, __hash, __args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    ConstructNodeHashCompilationDependency<
        pair<i32, SnapshotTableKey<T, U, V>>,
        __hash_value_type<i32, SnapshotTableKey<T, U, V>>,
        pair<i32, SnapshotTableKey<T, U, V>>,
        pair<i32, SnapshotTableKey<T, U, V>>,
    >
    for HashTableZoneAllocator<
        __hash_value_type<i32, SnapshotTableKey<T, U, V>>,
        __unordered_map_hasher<i32, pair<i32, SnapshotTableKey<T, U, V>>, hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, SnapshotTableKey<T, U, V>>, equal_to<i32>, hash<i32>>,
        pair<i32, SnapshotTableKey<T, U, V>>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<i32, SnapshotTableKey<T, U, V>>, pair<i32, SnapshotTableKey<T, U, V>>>,
        __hash_node_destructor<
            ZoneAllocator<
                __hash_node<__hash_value_type<i32, SnapshotTableKey<T, U, V>>, pair<i32, SnapshotTableKey<T, U, V>>>,
            >,
        >,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<pair<i32, SnapshotTableKey<T, U, V>>>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<i32, SnapshotTableKey<T, U, V>>, pair<i32, SnapshotTableKey<T, U, V>>>,
        __hash_node_destructor<
            ZoneAllocator<
                __hash_node<__hash_value_type<i32, SnapshotTableKey<T, U, V>>, pair<i32, SnapshotTableKey<T, U, V>>>,
            >,
        >,
    > {
        HashTableZoneAllocator::<
            __hash_value_type<i32, SnapshotTableKey<T, U, V>>,
            __unordered_map_hasher<i32, pair<i32, SnapshotTableKey<T, U, V>>, hash<i32>, equal_to<i32>>,
            __unordered_map_equal<i32, pair<i32, SnapshotTableKey<T, U, V>>, equal_to<i32>, hash<i32>>,
            pair<i32, SnapshotTableKey<T, U, V>>,
        >::__construct_node_hash::<pair<i32, SnapshotTableKey<T, U, V>>>(self, __hash, __args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableUnorderedStringSet as ConstructNodeHashCompilationDependency<pair<Handle_2<Module>, Ptr<UnorderedStringSet>>, __hash_value_type<Handle_2<Module>, Ptr<UnorderedStringSet>>, pair<Handle_2<Module>, Ptr<UnorderedStringSet>>, pair<Handle_2<Module>, Ptr<UnorderedStringSet>>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<pair<Handle_2<Module>, Ptr<UnorderedStringSet>>>) -> unique_ptr_2<HashNodeUnorderedStringSet, __hash_node_destructor<ZoneAllocator<HashNodeUnorderedStringSet>>> = Self::__construct_node_hash::<pair<Handle_2<Module>, Ptr<UnorderedStringSet>>>);
#[cfg(feature = "v8")]
rt::forward!(HashTableInlinedAllocationZoneUnorderedSet as ConstructNodeHashCompilationDependency<pair<Ptr<InlinedAllocation>, Ptr<ZoneUnorderedSetInlinedAllocation>>, __hash_value_type<Ptr<InlinedAllocation>, Ptr<ZoneUnorderedSetInlinedAllocation>>, pair<Ptr<InlinedAllocation>, Ptr<ZoneUnorderedSetInlinedAllocation>>, pair<Ptr<InlinedAllocation>, Ptr<ZoneUnorderedSetInlinedAllocation>>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<pair<Ptr<InlinedAllocation>, Ptr<ZoneUnorderedSetInlinedAllocation>>>) -> unique_ptr_2<HashNodeInlinedAllocation, __hash_node_destructor<ZoneAllocator<HashNodeInlinedAllocation>>> = Self::__construct_node_hash::<pair<Ptr<InlinedAllocation>, Ptr<ZoneUnorderedSetInlinedAllocation>>>);
#[cfg(feature = "v8")]
rt::forward!(HashTableModule as ConstructNodeHashCompilationDependency<Handle_2<Module>, Handle_2<Module>, Handle_2<Module>, Handle_2<Module>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<Handle_2<Module>>) -> UniquePtrModuleZoneAllocator = Self::__construct_node_hash::<Handle_2<Module>>);

#[cfg(feature = "v8")]
impl<T: Copy> ConstructNodeHashBlock<Ptr<Block>, T, pair<Ptr<Block>, T>>
    for HashTableZoneAllocator<
        __hash_value_type<Ptr<Block>, T>,
        __unordered_map_hasher<Ptr<Block>, pair<Ptr<Block>, T>, hash<Ptr<Block>>, equal_to<Ptr<Block>>>,
        __unordered_map_equal<Ptr<Block>, pair<Ptr<Block>, T>, equal_to<Ptr<Block>>, hash<Ptr<Block>>>,
        pair<Ptr<Block>, T>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<Ptr<Block>, T>, pair<Ptr<Block>, T>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<Ptr<Block>, T>, pair<Ptr<Block>, T>>>>,
    >: rt::Destroy,
    Ptr<pair<Ptr<Block>, T>>: ConstructAtChunkSourceChunk<Ptr<pair<Ptr<Block>, T>>, pair<Ptr<Block>, T>, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<pair<Ptr<Block>, T>>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<Ptr<Block>, T>, pair<Ptr<Block>, T>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<Ptr<Block>, T>, pair<Ptr<Block>, T>>>>,
    > {
        HashTableZoneAllocator::<
            __hash_value_type<Ptr<Block>, T>,
            __unordered_map_hasher<Ptr<Block>, pair<Ptr<Block>, T>, hash<Ptr<Block>>, equal_to<Ptr<Block>>>,
            __unordered_map_equal<Ptr<Block>, pair<Ptr<Block>, T>, equal_to<Ptr<Block>>, hash<Ptr<Block>>>,
            pair<Ptr<Block>, T>,
        >::__construct_node_hash_usize::<pair<Ptr<Block>, T>>(self, __hash, __args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableOpIndexDoublyThreadedList as ConstructNodeHashBlock<i32, DoublyThreadedList<SnapshotTableKeyOpIndex_2, OffsetListTraits>, pair<i32, DoublyThreadedList<SnapshotTableKeyOpIndex_2, OffsetListTraits>>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<pair<i32, DoublyThreadedList<SnapshotTableKeyOpIndex_2, OffsetListTraits>>>) -> unique_ptr_2<HashNodeOpIndexDoublyThreadedList, __hash_node_destructor<ZoneAllocator<HashNodeOpIndexDoublyThreadedList>>> = Self::__construct_node_hash_usize::<pair<i32, DoublyThreadedList<SnapshotTableKeyOpIndex_2, OffsetListTraits>>>);
#[cfg(feature = "v8")]
rt::forward!(HashTableNodeValueNode as ConstructNodeHashBlock<tuple_3<Ptr<ValueNode>>, Ptr<maglev_ir::Node>, Ptr<pair<tuple_3<Ptr<ValueNode>>, Ptr<maglev_ir::Node>>>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<pair<tuple_3<Ptr<ValueNode>>, Ptr<maglev_ir::Node>>>) -> unique_ptr_2<HashNodeNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>> = Self::__construct_node_hash_usize::<Ptr<pair<tuple_3<Ptr<ValueNode>>, Ptr<maglev_ir::Node>>>>);
#[cfg(feature = "v8")]
rt::forward!(HashTableProcessedFeedback as ConstructNodeHashBlock<FeedbackSource, Ptr<ProcessedFeedback>, pair<FeedbackSource, Ptr<ProcessedFeedback>>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<pair<FeedbackSource, Ptr<ProcessedFeedback>>>) -> unique_ptr_2<HashNodeProcessedFeedback, __hash_node_destructor<ZoneAllocator<HashNodeProcessedFeedback>>> = Self::__construct_node_hash_usize::<pair<FeedbackSource, Ptr<ProcessedFeedback>>>);
#[cfg(feature = "v8")]
rt::forward!(HashTablePropertyAccessInfo as ConstructNodeHashBlock<PropertyAccessTarget, PropertyAccessInfo, pair<PropertyAccessTarget, PropertyAccessInfo>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<pair<PropertyAccessTarget, PropertyAccessInfo>>) -> unique_ptr_2<HashNodePropertyAccessInfo, __hash_node_destructor<ZoneAllocator<HashNodePropertyAccessInfo>>> = Self::__construct_node_hash_usize::<pair<PropertyAccessTarget, PropertyAccessInfo>>);
#[cfg(feature = "v8")]
rt::forward!(HashTableGapJumpRecordRecord as ConstructNodeHashBlock<RpoNumber, ZoneVector<GapJumpRecordRecord>, pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>>) -> unique_ptr_2<HashNodeGapJumpRecordRecord, __hash_node_destructor<ZoneAllocator<HashNodeGapJumpRecordRecord>>> = Self::__construct_node_hash_usize::<pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>>);
#[cfg(feature = "v8")]
rt::forward!(HashTableBaseData as ConstructNodeHashBlock<OpIndex, BaseData, pair<OpIndex, BaseData>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<pair<OpIndex, BaseData>>) -> unique_ptr_2<HashNodeBaseData, __hash_node_destructor<ZoneAllocator<HashNodeBaseData>>> = Self::__construct_node_hash_usize::<pair<OpIndex, BaseData>>);
#[cfg(feature = "v8")]
rt::forward!(HashTableOpIndexSnapshotTableKey as ConstructNodeHashBlock<WasmMemoryAddress, SnapshotTableKeyOpIndex_2, pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>>) -> unique_ptr_2<HashNodeOpIndexSnapshotTableKey, __hash_node_destructor<ZoneAllocator<HashNodeOpIndexSnapshotTableKey>>> = Self::__construct_node_hash_usize::<pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    ConstructNodeHashPiecewiseConstructT<T, tuple_0, vector<U, allocator<U>>, tuple_1<Ptr<T>>>
    for __hash_table<
        __hash_value_type<T, vector<U, allocator<U>>>,
        __unordered_map_hasher<T, pair<T, vector<U, allocator<U>>>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, vector<U, allocator<U>>>, equal_to<T>, V>,
        pair<T, vector<U, allocator<U>>>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>,
        __hash_node_destructor<
            allocator<__hash_node<__hash_value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>>,
        >,
    >: rt::Destroy,
    pair<T, vector<U, allocator<U>>>: New<T, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>,
        __hash_node_destructor<
            allocator<__hash_node<__hash_value_type<T, vector<U, allocator<U>>>, pair<T, vector<U, allocator<U>>>>>,
        >,
    > {
        __hash_table::<
            __hash_value_type<T, vector<U, allocator<U>>>,
            __unordered_map_hasher<T, pair<T, vector<U, allocator<U>>>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, vector<U, allocator<U>>>, equal_to<T>, V>,
            pair<T, vector<U, allocator<U>>>,
        >::__construct_node_hash_piecewise_construct_t_tuple::<tuple_0>(self, __hash, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    ConstructNodeHashPiecewiseConstructT<T, tuple_0, unique_ptr<U, default_delete<U>>, tuple_1<Ptr<T>>>
    for __hash_table<
        __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
        __unordered_map_hasher<T, pair<T, unique_ptr<U, default_delete<U>>>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, unique_ptr<U, default_delete<U>>>, equal_to<T>, V>,
        pair<T, unique_ptr<U, default_delete<U>>>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, unique_ptr<U, default_delete<U>>>, pair<T, unique_ptr<U, default_delete<U>>>>,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >,
    >: rt::Destroy,
    pair<T, unique_ptr<U, default_delete<U>>>: New<T, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, unique_ptr<U, default_delete<U>>>, pair<T, unique_ptr<U, default_delete<U>>>>,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >,
    > {
        __hash_table::<
            __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
            __unordered_map_hasher<T, pair<T, unique_ptr<U, default_delete<U>>>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, unique_ptr<U, default_delete<U>>>, equal_to<T>, V>,
            pair<T, unique_ptr<U, default_delete<U>>>,
        >::__construct_node_hash_piecewise_construct_t_tuple::<tuple_0>(self, __hash, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl ConstructNodeHashPiecewiseConstructT<i32, tuple_0, MapV8InspectorSessionImpl, tuple_1<Ptr<i32>>>
    for HashTableI32Map
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<i32>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<HashNodeI32Map, __hash_node_destructor<allocator<HashNodeI32Map>>> {
        HashTableI32Map::__construct_node_hash_piecewise_construct_t_tuple::<tuple_0>(
            self, __hash, __args, __args_2, __args_3,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> ConstructNodeHashPiecewiseConstructT<T, tuple_0, shared_ptr<U>, tuple_1<Ptr<T>>>
    for __hash_table<
        __hash_value_type<T, shared_ptr<U>>,
        __unordered_map_hasher<T, pair<T, shared_ptr<U>>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, shared_ptr<U>>, equal_to<T>, V>,
        pair<T, shared_ptr<U>>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, shared_ptr<U>>, pair<T, shared_ptr<U>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, shared_ptr<U>>, pair<T, shared_ptr<U>>>>>,
    >: rt::Destroy,
    pair<T, shared_ptr<U>>: New<T, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, shared_ptr<U>>, pair<T, shared_ptr<U>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, shared_ptr<U>>, pair<T, shared_ptr<U>>>>>,
    > {
        __hash_table::<
            __hash_value_type<T, shared_ptr<U>>,
            __unordered_map_hasher<T, pair<T, shared_ptr<U>>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, shared_ptr<U>>, equal_to<T>, V>,
            pair<T, shared_ptr<U>>,
        >::__construct_node_hash_piecewise_construct_t_tuple::<tuple_0>(self, __hash, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> ConstructNodeHashPiecewiseConstructT<T, U, Global<V>, tuple_1<Ptr<T>>>
    for __hash_table<
        __hash_value_type<T, Global<V>>,
        __unordered_map_hasher<T, pair<T, Global<V>>, functional::hash<T>, equal_to<T>>,
        __unordered_map_equal<T, pair<T, Global<V>>, equal_to<T>, functional::hash<T>>,
        pair<T, Global<V>>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, Global<V>>, pair<T, Global<V>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, Global<V>>, pair<T, Global<V>>>>>,
    >: rt::Destroy,
    Ptr<__hash_node<__hash_value_type<T, Global<V>>, pair<T, Global<V>>>>: ConstructAtLoadOp<
            usize,
            allocator<__hash_node<__hash_value_type<T, Global<V>>, pair<T, Global<V>>>>,
            piecewise_construct_t,
            tuple_1<Ptr<T>>,
            U,
            Ptr<usize>,
            Ptr<allocator<__hash_node<__hash_value_type<T, Global<V>>, pair<T, Global<V>>>>>,
            Ptr<piecewise_construct_t>,
            tuple_1<Ptr<T>>,
            U,
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<U>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, Global<V>>, pair<T, Global<V>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, Global<V>>, pair<T, Global<V>>>>>,
    > {
        __hash_table::<
            __hash_value_type<T, Global<V>>,
            __unordered_map_hasher<T, pair<T, Global<V>>, functional::hash<T>, equal_to<T>>,
            __unordered_map_equal<T, pair<T, Global<V>>, equal_to<T>, functional::hash<T>>,
            pair<T, Global<V>>,
        >::__construct_node_hash_piecewise_construct_t_tuple::<U>(self, __hash, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableI32SmallVector as ConstructNodeHashPiecewiseConstructT<i32, tuple_0, SmallVector<i32, 32>, tuple_1<Ptr<i32>>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<piecewise_construct_t>, __args_2: Ptr<tuple_1<Ptr<i32>>>, __args_3: Ptr<tuple_0>) -> unique_ptr_2<HashNodeI32SmallVector, __hash_node_destructor<allocator<HashNodeI32SmallVector>>> = Self::__construct_node_hash_piecewise_construct_t_tuple::<tuple_0>);

#[cfg(feature = "v8")]
impl ConstructNodeHashPiecewiseConstructT<i32, tuple_0, String16, tuple_1<Ptr<i32>>> for HashTableString16 {
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<i32>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<HashNodeString16, __hash_node_destructor<allocator<HashNodeString16>>> {
        HashTableString16::__construct_node_hash_piecewise_construct_t_tuple::<tuple_0>(
            self, __hash, __args, __args_2, __args_3,
        )
    }
}

#[cfg(feature = "shell")]
rt::forward!(HashTableF64 as ConstructNodeHashPiecewiseConstructT<string, tuple_0, f64, tuple_1<Ptr<string>>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<piecewise_construct_t>, __args_2: Ptr<tuple_1<Ptr<string>>>, __args_3: Ptr<tuple_0>) -> unique_ptr_2<HashNodeF64, __hash_node_destructor<allocator<HashNodeF64>>> = Self::__construct_node_hash_piecewise_construct_t_tuple::<tuple_0>);
#[cfg(feature = "v8")]
rt::forward!(HashTableI32String as ConstructNodeHashPiecewiseConstructT<string, tuple_0, i32, tuple_1<Ptr<string>>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<piecewise_construct_t>, __args_2: Ptr<tuple_1<Ptr<string>>>, __args_3: Ptr<tuple_0>) -> unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>> = Self::__construct_node_hash_piecewise_construct_t_tuple::<tuple_0>);
#[cfg(feature = "redline")]
rt::forward!(HashTableAction as ConstructNodeHashPiecewiseConstructT<string, tuple_0, Action, tuple_1<Ptr<string>>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<piecewise_construct_t>, __args_2: Ptr<tuple_1<Ptr<string>>>, __args_3: Ptr<tuple_0>) -> unique_ptr_2<HashNodeAction, __hash_node_destructor<allocator<HashNodeAction>>> = Self::__construct_node_hash_piecewise_construct_t_tuple::<tuple_0>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> ConstructNodeHashPiecewiseConstructT<T, tuple_0, Ptr<U>, tuple_1<Ptr<T>>>
    for __hash_table<
        __hash_value_type<T, Ptr<U>>,
        __unordered_map_hasher<T, pair<T, Ptr<U>>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, Ptr<U>>, equal_to<T>, V>,
        pair<T, Ptr<U>>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, Ptr<U>>, pair<T, Ptr<U>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, Ptr<U>>, pair<T, Ptr<U>>>>>,
    >: rt::Destroy,
    pair<T, Ptr<U>>: New<T, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, Ptr<U>>, pair<T, Ptr<U>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, Ptr<U>>, pair<T, Ptr<U>>>>>,
    > {
        __hash_table::<
            __hash_value_type<T, Ptr<U>>,
            __unordered_map_hasher<T, pair<T, Ptr<U>>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, Ptr<U>>, equal_to<T>, V>,
            pair<T, Ptr<U>>,
        >::__construct_node_hash_piecewise_construct_t_tuple::<tuple_0>(self, __hash, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "builtins")]
rt::forward!(HashTableProfileDataFromFileInternal as ConstructNodeHashPiecewiseConstructT<string, tuple_0, ProfileDataFromFileInternal, tuple_1<Ptr<string>>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<piecewise_construct_t>, __args_2: Ptr<tuple_1<Ptr<string>>>, __args_3: Ptr<tuple_0>) -> unique_ptr_2<HashNodeProfileDataFromFileInternal, __hash_node_destructor<allocator<HashNodeProfileDataFromFileInternal>>> = Self::__construct_node_hash_piecewise_construct_t_tuple::<tuple_0>);
#[cfg(feature = "v8")]
rt::forward!(HashTableInstanceType as ConstructNodeHashPiecewiseConstructT<string, tuple_0, InstanceType, tuple_1<Ptr<string>>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<piecewise_construct_t>, __args_2: Ptr<tuple_1<Ptr<string>>>, __args_3: Ptr<tuple_0>) -> unique_ptr_2<HashNodeInstanceType, __hash_node_destructor<allocator<HashNodeInstanceType>>> = Self::__construct_node_hash_piecewise_construct_t_tuple::<tuple_0>);
#[cfg(feature = "redline")]
rt::forward!(HashTableBindingInfo as ConstructNodeHashPiecewiseConstructT<string_view, tuple_1<Ptr<BindingInfo>>, BindingInfo, tuple_1<Ptr<string_view>>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<piecewise_construct_t>, __args_2: Ptr<tuple_1<Ptr<string_view>>>, __args_3: Ptr<tuple_1<Ptr<BindingInfo>>>) -> unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>> = Self::__construct_node_hash_piecewise_construct_t_tuple::<tuple_1<Ptr<BindingInfo>>>);
#[cfg(feature = "unittests")]
rt::forward!(HashTableBranchHintMap as ConstructNodeHashPiecewiseConstructT<u32, tuple_0, BranchHintMap, tuple_1<Ptr<u32>>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<piecewise_construct_t>, __args_2: Ptr<tuple_1<Ptr<u32>>>, __args_3: Ptr<tuple_0>) -> unique_ptr_2<HashNodeBranchHintMap, __hash_node_destructor<allocator<HashNodeBranchHintMap>>> = Self::__construct_node_hash_piecewise_construct_t_tuple::<tuple_0>);

#[cfg(feature = "v8")]
impl ConstructNodeHashPiecewiseConstructT<u32, tuple_0, FunctionTypeFeedback, tuple_1<Ptr<u32>>>
    for HashTableFunctionTypeFeedback
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<u32>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<HashNodeFunctionTypeFeedback, __hash_node_destructor<allocator<HashNodeFunctionTypeFeedback>>>
    {
        HashTableFunctionTypeFeedback::__construct_node_hash_piecewise_construct_t_tuple::<tuple_0>(
            self, __hash, __args, __args_2, __args_3,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(__hash_table<HashValueTypeI8, UnorderedMapHasherI8Array, UnorderedMapEqualI8Array, PairUsizeConstI8> as ConstructNodeHashPiecewiseConstructT<usize, tuple_0, UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, tuple_1<Ptr<usize>>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<piecewise_construct_t>, __args_2: Ptr<tuple_1<Ptr<usize>>>, __args_3: Ptr<tuple_0>) -> UniquePtrUsizeHashValueTypeI8 = Self::__construct_node_hash_piecewise_construct_t_tuple::<tuple_0>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> ConstructNodeHashPiecewiseConstructT<T, tuple_0, weak_ptr<U>, tuple_1<Ptr<T>>>
    for __hash_table<
        __hash_value_type<T, weak_ptr<U>>,
        __unordered_map_hasher<T, pair<T, weak_ptr<U>>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, weak_ptr<U>>, equal_to<T>, V>,
        pair<T, weak_ptr<U>>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<T>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>,
    > {
        __hash_table::<
            __hash_value_type<T, weak_ptr<U>>,
            __unordered_map_hasher<T, pair<T, weak_ptr<U>>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, weak_ptr<U>>, equal_to<T>, V>,
            pair<T, weak_ptr<U>>,
        >::__construct_node_hash_piecewise_construct_t_tuple::<tuple_0>(self, __hash, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl ConstructNodeHashPiecewiseConstructT<InstanceType, tuple_0, UnorderedMapI32String, tuple_1<Ptr<u16>>>
    for HashTableStringUnorderedMap
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<u16>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<HashNodeStringUnorderedMap, __hash_node_destructor<allocator<HashNodeStringUnorderedMap>>> {
        HashTableStringUnorderedMap::__construct_node_hash_piecewise_construct_t_tuple::<tuple_0>(
            self, __hash, __args, __args_2, __args_3,
        )
    }
}

#[cfg(feature = "v8")]
impl ConstructNodeHashPiecewiseConstructT<Ptr<Isolate>, tuple_0, PerIsolateDebugData, tuple_1<Ptr<Ptr<Isolate>>>>
    for HashTablePerIsolateDebugData
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<Ptr<Isolate>>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<HashNodePerIsolateDebugData, __hash_node_destructor<allocator<HashNodePerIsolateDebugData>>> {
        HashTablePerIsolateDebugData::__construct_node_hash_piecewise_construct_t_tuple::<tuple_0>(
            self, __hash, __args, __args_2, __args_3,
        )
    }
}

#[cfg(feature = "v8")]
impl
    ConstructNodeHashPiecewiseConstructT<
        Ptr<NativeModule>,
        tuple_0,
        CodeToLogPerModule,
        tuple_1<Ptr<Ptr<NativeModule>>>,
    > for HashTableCodeToLogPerModule
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<Ptr<NativeModule>>>>,
        __args_3: Ptr<tuple_0>,
    ) -> unique_ptr_2<HashNodeCodeToLogPerModule, __hash_node_destructor<allocator<HashNodeCodeToLogPerModule>>> {
        HashTableCodeToLogPerModule::__construct_node_hash_piecewise_construct_t_tuple::<tuple_0>(
            self, __hash, __args, __args_2, __args_3,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableI32UnorderedSet as ConstructNodeHashPiecewiseConstructT<String16, tuple_0, UnorderedSetI32EqualTo, tuple_1<Ptr<String16>>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<piecewise_construct_t>, __args_2: Ptr<tuple_1<Ptr<String16>>>, __args_3: Ptr<tuple_0>) -> unique_ptr_2<HashNodeI32UnorderedSet, __hash_node_destructor<allocator<HashNodeI32UnorderedSet>>> = Self::__construct_node_hash_piecewise_construct_t_tuple::<tuple_0>);

#[cfg(feature = "v8")]
impl<T: Copy, V: Copy, U: Copy, W: Copy> ConstructNodeHashNode<T, V, U, Ptr<T>, Ptr<W>>
    for HashTableZoneAllocator<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
        pair<T, U>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >: rt::Destroy,
    pair<T, U>: iterator::New<T, V, Ptr<T>, Ptr<W>>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<T>,
        __args_2: Ptr<V>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    > {
        HashTableZoneAllocator::<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
            pair<T, U>,
        >::__construct_node_hash_2::<V, W>(self, __hash, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableU8 as ConstructNodeHashWasmCode<Ptr<WasmCode>, UniqueArray<u8>, UniqueArray<u8>, Ptr<Ptr<WasmCode>>, UniqueArray<u8>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<Ptr<WasmCode>>, __args_2: Ptr<UniqueArray<u8>>) -> unique_ptr_2<HashNodeU8, __hash_node_destructor<allocator<HashNodeU8>>> = Self::__construct_node_hash_move::<Ptr<WasmCode>>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy>
    ConstructNodeHashWasmCode<
        Ptr<T>,
        unique_ptr<U, default_delete<U>>,
        unique_ptr<U, default_delete<U>>,
        Ptr<V>,
        unique_ptr<U, default_delete<U>>,
    >
    for __hash_table<
        __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
        __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, unique_ptr<U, default_delete<U>>>, W, equal_to<Ptr<T>>>,
        __unordered_map_equal<Ptr<T>, pair<Ptr<T>, unique_ptr<U, default_delete<U>>>, equal_to<Ptr<T>>, W>,
        pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
    >
where
    unique_ptr_2<
        __hash_node<
            __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
            pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                    pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<Ptr<T>>,
        __args_2: Ptr<unique_ptr<U, default_delete<U>>>,
    ) -> unique_ptr_2<
        __hash_node<
            __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
            pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                    pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >,
    > {
        __hash_table::<
            __hash_value_type<Ptr<T>, unique_ptr<U, default_delete<U>>>,
            __unordered_map_hasher<Ptr<T>, pair<Ptr<T>, unique_ptr<U, default_delete<U>>>, W, equal_to<Ptr<T>>>,
            __unordered_map_equal<Ptr<T>, pair<Ptr<T>, unique_ptr<U, default_delete<U>>>, equal_to<Ptr<T>>, W>,
            pair<Ptr<T>, unique_ptr<U, default_delete<U>>>,
        >::__construct_node_hash_move::<V>(self, __hash, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableBuiltin as ConstructNodeHashWasmCode<i32, SetI32AllocatorI32, SetI32AllocatorI32, Ptr<i32>, SetI32AllocatorI32>: __construct_node_hash(&self, __hash: usize, __args: Ptr<i32>, __args_2: Ptr<SetI32AllocatorI32>) -> unique_ptr_2<HashNodeBuiltin, __hash_node_destructor<allocator<HashNodeBuiltin>>> = Self::__construct_node_hash_move::<i32>);
#[cfg(feature = "v8")]
rt::forward!(HashTableWasmWrapperHandleSharedPtrI32 as ConstructNodeHashWasmCode<i32, shared_ptr<WasmWrapperHandle>, shared_ptr<WasmWrapperHandle>, Ptr<i32>, shared_ptr<WasmWrapperHandle>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<i32>, __args_2: Ptr<shared_ptr<WasmWrapperHandle>>) -> unique_ptr_2<HashNodeWasmWrapperHandleSharedPtr, __hash_node_destructor<allocator<HashNodeWasmWrapperHandleSharedPtr>>> = Self::__construct_node_hash_move::<i32>);

#[cfg(feature = "v8")]
impl<T: Copy>
    ConstructNodeHashWasmCode<i32, vector<T, allocator<T>>, vector<T, allocator<T>>, Ptr<i32>, vector<T, allocator<T>>>
    for __hash_table<
        __hash_value_type<i32, vector<T, allocator<T>>>,
        __unordered_map_hasher<i32, pair<i32, vector<T, allocator<T>>>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, vector<T, allocator<T>>>, equal_to<i32>, functional::hash<i32>>,
        pair<i32, vector<T, allocator<T>>>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<i32, vector<T, allocator<T>>>, pair<i32, vector<T, allocator<T>>>>,
        __hash_node_destructor<
            allocator<__hash_node<__hash_value_type<i32, vector<T, allocator<T>>>, pair<i32, vector<T, allocator<T>>>>>,
        >,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<i32>,
        __args_2: Ptr<vector<T, allocator<T>>>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<i32, vector<T, allocator<T>>>, pair<i32, vector<T, allocator<T>>>>,
        __hash_node_destructor<
            allocator<__hash_node<__hash_value_type<i32, vector<T, allocator<T>>>, pair<i32, vector<T, allocator<T>>>>>,
        >,
    > {
        __hash_table::<
            __hash_value_type<i32, vector<T, allocator<T>>>,
            __unordered_map_hasher<i32, pair<i32, vector<T, allocator<T>>>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<i32, pair<i32, vector<T, allocator<T>>>, equal_to<i32>, functional::hash<i32>>,
            pair<i32, vector<T, allocator<T>>>,
        >::__construct_node_hash_move::<i32>(self, __hash, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableI32SmallVector as ConstructNodeHashWasmCode<i32, SmallVector<i32, 32>, SmallVector<i32, 32>, Ptr<i32>, SmallVector<i32, 32>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<i32>, __args_2: Ptr<SmallVector<i32, 32>>) -> unique_ptr_2<HashNodeI32SmallVector, __hash_node_destructor<allocator<HashNodeI32SmallVector>>> = Self::__construct_node_hash_move::<i32>);
#[cfg(feature = "v8")]
rt::forward!(HashTableBranchHintMap as ConstructNodeHashWasmCode<u32, BranchHintMap, BranchHintMap, Ptr<u32>, BranchHintMap>: __construct_node_hash(&self, __hash: usize, __args: Ptr<u32>, __args_2: Ptr<BranchHintMap>) -> unique_ptr_2<HashNodeBranchHintMap, __hash_node_destructor<allocator<HashNodeBranchHintMap>>> = Self::__construct_node_hash_move::<u32>);
#[cfg(feature = "v8")]
rt::forward!(HashTableFunctionTypeFeedback as ConstructNodeHashWasmCode<u32, FunctionTypeFeedback, FunctionTypeFeedback, Ptr<u32>, FunctionTypeFeedback>: __construct_node_hash(&self, __hash: usize, __args: Ptr<u32>, __args_2: Ptr<FunctionTypeFeedback>) -> unique_ptr_2<HashNodeFunctionTypeFeedback, __hash_node_destructor<allocator<HashNodeFunctionTypeFeedback>>> = Self::__construct_node_hash_move::<u32>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    ConstructNodeHashWasmCode<
        Builtin,
        unordered_map::unordered_map<i32, T, U, equal_to<i32>>,
        unordered_map::unordered_map<i32, T, U, equal_to<i32>>,
        Ptr<Builtin>,
        unordered_map::unordered_map<i32, T, U, equal_to<i32>>,
    >
    for __hash_table<
        __hash_value_type<Builtin, unordered_map::unordered_map<i32, T, U, equal_to<i32>>>,
        __unordered_map_hasher<
            Builtin,
            pair<Builtin, unordered_map::unordered_map<i32, T, U, equal_to<i32>>>,
            HashBuiltin,
            equal_to<i32>,
        >,
        __unordered_map_equal<
            Builtin,
            pair<Builtin, unordered_map::unordered_map<i32, T, U, equal_to<i32>>>,
            equal_to<i32>,
            HashBuiltin,
        >,
        pair<Builtin, unordered_map::unordered_map<i32, T, U, equal_to<i32>>>,
    >
where
    unique_ptr_2<
        __hash_node<
            __hash_value_type<Builtin, unordered_map::unordered_map<i32, T, U, equal_to<i32>>>,
            pair<Builtin, unordered_map::unordered_map<i32, T, U, equal_to<i32>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<Builtin, unordered_map::unordered_map<i32, T, U, equal_to<i32>>>,
                    pair<Builtin, unordered_map::unordered_map<i32, T, U, equal_to<i32>>>,
                >,
            >,
        >,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<Builtin>,
        __args_2: Ptr<unordered_map::unordered_map<i32, T, U, equal_to<i32>>>,
    ) -> unique_ptr_2<
        __hash_node<
            __hash_value_type<Builtin, unordered_map::unordered_map<i32, T, U, equal_to<i32>>>,
            pair<Builtin, unordered_map::unordered_map<i32, T, U, equal_to<i32>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<Builtin, unordered_map::unordered_map<i32, T, U, equal_to<i32>>>,
                    pair<Builtin, unordered_map::unordered_map<i32, T, U, equal_to<i32>>>,
                >,
            >,
        >,
    > {
        __hash_table::<
            __hash_value_type<Builtin, unordered_map::unordered_map<i32, T, U, equal_to<i32>>>,
            __unordered_map_hasher<
                Builtin,
                pair<Builtin, unordered_map::unordered_map<i32, T, U, equal_to<i32>>>,
                HashBuiltin,
                equal_to<i32>,
            >,
            __unordered_map_equal<
                Builtin,
                pair<Builtin, unordered_map::unordered_map<i32, T, U, equal_to<i32>>>,
                equal_to<i32>,
                HashBuiltin,
            >,
            pair<Builtin, unordered_map::unordered_map<i32, T, U, equal_to<i32>>>,
        >::__construct_node_hash_move::<Builtin>(self, __hash, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableI32FlatHashSet as ConstructNodeHashWasmCode<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator, FlatHashSetI32Allocator, Ptr<Tagged<EphemeronHashTable>>, FlatHashSetI32Allocator>: __construct_node_hash(&self, __hash: usize, __args: Ptr<Tagged<EphemeronHashTable>>, __args_2: Ptr<FlatHashSetI32Allocator>) -> unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>> = Self::__construct_node_hash_move::<Tagged<EphemeronHashTable>>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy>
    ConstructNodeHashWasmCode<T, shared_ptr<U>, weak_ptr<U>, Ptr<T>, Ptr<shared_ptr<U>>>
    for __hash_table<
        __hash_value_type<T, weak_ptr<U>>,
        __unordered_map_hasher<T, pair<T, weak_ptr<U>>, V, W>,
        __unordered_map_equal<T, pair<T, weak_ptr<U>>, W, V>,
        pair<T, weak_ptr<U>>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<T>,
        __args_2: Ptr<shared_ptr<U>>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>,
    > {
        __hash_table::<
            __hash_value_type<T, weak_ptr<U>>,
            __unordered_map_hasher<T, pair<T, weak_ptr<U>>, V, W>,
            __unordered_map_equal<T, pair<T, weak_ptr<U>>, W, V>,
            pair<T, weak_ptr<U>>,
        >::__construct_node_hash_shared_ptr(self, __hash, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableScriptData as ConstructNodeHashPiecewiseConstructT<i32, TupleScript, AllocationTrackerScriptData, tuple_1<Ptr<i32>>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<piecewise_construct_t>, __args_2: Ptr<tuple_1<Ptr<i32>>>, __args_3: Ptr<TupleScript>) -> unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>> = Self::__construct_node_hash_i32_unordered_map_hasher);
#[cfg(feature = "unittests")]
rt::forward!(HashTableCachedKey as ConstructNodeHashPiecewiseConstructT<string, tuple_0, CachedKey, tuple_1<Ptr<string>>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<piecewise_construct_t>, __args_2: Ptr<tuple_1<Ptr<string>>>, __args_3: Ptr<tuple_0>) -> unique_ptr_2<HashNodeCachedKey, __hash_node_destructor<allocator<HashNodeCachedKey>>> = Self::__construct_node_hash_string_unordered_map_hasher);
#[cfg(feature = "v8")]
rt::forward!(HashTableVariableTrackerState as ConstructNodeHashBlock<u32, VariableTrackerState, pair<u32, VariableTrackerState>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<pair<u32, VariableTrackerState>>) -> unique_ptr_2<HashNodeVariableTrackerState, __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>> = Self::__construct_node_hash_u32);
#[cfg(feature = "v8")]
rt::forward!(HashTableVirtualObjectU32 as ConstructNodeHashCompilationDependency<pair<u32, Ptr<escape_analysis::VirtualObject>>, __hash_value_type<u32, Ptr<escape_analysis::VirtualObject>>, pair<u32, Ptr<escape_analysis::VirtualObject>>, pair<u32, Ptr<escape_analysis::VirtualObject>>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<pair<u32, Ptr<escape_analysis::VirtualObject>>>) -> unique_ptr_2<HashNodeVirtualObject, __hash_node_destructor<ZoneAllocator<HashNodeVirtualObject>>> = Self::__construct_node_hash_u32);
#[cfg(feature = "v8")]
rt::forward!(HashTableObjectString as ConstructNodeHashCompilationDependency<pair<Handle_2<String>, Handle_2<Cell>>, __hash_value_type<Handle_2<String>, Handle<Object>>, pair<Handle_2<String>, Handle<Object>>, pair<Handle_2<String>, Handle_2<Cell>>>: __construct_node_hash(&self, __hash: usize, __args: Ptr<pair<Handle_2<String>, Handle_2<Cell>>>) -> unique_ptr_2<HashNodeObjectString, __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>> = Self::__construct_node_hash_string);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> ConstructNodeHashNode<T, ZoneVector<Ptr<U>>, ZoneVector<Ptr<U>>, Ptr<T>, ZoneVector<Ptr<U>>>
    for HashTableZoneAllocator<
        __hash_value_type<T, ZoneVector<Ptr<U>>>,
        __unordered_map_hasher<T, pair<T, ZoneVector<Ptr<U>>>, hash<T>, equal_to<T>>,
        __unordered_map_equal<T, pair<T, ZoneVector<Ptr<U>>>, equal_to<T>, hash<T>>,
        pair<T, ZoneVector<Ptr<U>>>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, ZoneVector<Ptr<U>>>, pair<T, ZoneVector<Ptr<U>>>>,
        __hash_node_destructor<
            ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<Ptr<U>>>, pair<T, ZoneVector<Ptr<U>>>>>,
        >,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<T>,
        __args_2: Ptr<ZoneVector<Ptr<U>>>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, ZoneVector<Ptr<U>>>, pair<T, ZoneVector<Ptr<U>>>>,
        __hash_node_destructor<
            ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<Ptr<U>>>, pair<T, ZoneVector<Ptr<U>>>>>,
        >,
    > {
        HashTableZoneAllocator::<
            __hash_value_type<T, ZoneVector<Ptr<U>>>,
            __unordered_map_hasher<T, pair<T, ZoneVector<Ptr<U>>>, hash<T>, equal_to<T>>,
            __unordered_map_equal<T, pair<T, ZoneVector<Ptr<U>>>, equal_to<T>, hash<T>>,
            pair<T, ZoneVector<Ptr<U>>>,
        >::__construct_node_hash_zone_vector(self, __hash, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> ConstructNodeHash<Ptr<shared_ptr<T>>, shared_ptr<T>, shared_ptr<T>, Ptr<shared_ptr<T>>, false>
    for __hash_table<shared_ptr<T>, HashSharedPtr<shared_ptr<T>>, equal_to<shared_ptr<T>>>
where
    unique_ptr_2<
        __hash_node<shared_ptr<T>, shared_ptr<T>>,
        __hash_node_destructor<allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>>,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        &self,
        __hash: usize,
        __args: Ptr<shared_ptr<T>>,
    ) -> unique_ptr_2<
        __hash_node<shared_ptr<T>, shared_ptr<T>>,
        __hash_node_destructor<allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>>,
    > {
        <__hash_table<shared_ptr<T>, HashSharedPtr<shared_ptr<T>>, equal_to<shared_ptr<T>>>>::__construct_node_hash_shared_ptr(self, __hash, __args)
    }
}

pub trait Find<_Key, _Tp, T>: Sized {
    unsafe fn find(&self, __k: Ptr<_Key>) -> __hash_iterator<Ptr<__hash_node<_Tp, T>>>;
}

pub trait FindBasicBlock<_Key, _Tp, T>: Sized {
    unsafe fn find(&self, __k: Ptr<_Key>) -> __hash_const_iterator<Ptr<__hash_node<_Tp, T>>>;
}

pub trait FindOperation<_Tp>: Sized {
    unsafe fn find(&self, __k: Ptr<_Tp>) -> __hash_const_iterator<Ptr<__hash_node<_Tp, _Tp>>>;
}

impl<T: Copy, U: Copy>
    __hash_table<
        __hash_value_type<i32, T>,
        __unordered_map_hasher<i32, pair<i32, T>, U, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, U>,
        pair<i32, T>,
    >
{
    #[inline]
    pub unsafe fn __count_unique_2(&self, __k: Ptr<i32>) -> usize
    where
        __unordered_map_hasher<i32, pair<i32, T>, U, equal_to<i32>>: Call<i32>,
    {
        ne_hash_const_iterator(self.find_2(__k), self.end()) as usize
    }
}
