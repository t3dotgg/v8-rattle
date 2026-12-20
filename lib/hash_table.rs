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
use crate::include::v8_maybe;
use crate::include::v8_maybe::{Dtor, NewWithZone};
use crate::include::v8_platform::TraceStateObserver;
use crate::lib::{functional, memory, unordered_map, utility};
use crate::lib::algorithm::Eq;
use crate::lib::bit::__countl_zero;
use crate::lib::functional::{HashPtr, equal_to};
use crate::lib::math::{ceil, ceil_2};
use crate::lib::memory::{
    AllocatorI32I32, AllocatorI32PairI32I32, ConstructAtClassType, ConstructAtI32Pair, ConstructAtSimd128ReplaceLaneOp,
    ConstructWithHash, ConstructWithHashExpression, HashSharedPtr, NewMoveWithValue, NewWithI32, New_2, UniquePtrArray,
    UniquePtrArrayStringHashNode, UniquePtrArrayStringHashValueType_8, UniquePtrArray_2, UniquePtrStringHashNode,
    UniquePtrU32HashValueTypeU32, UniquePtrUsizeHashValueTypeI8, __construct_at, __construct_at_i32_hash_node,
    __construct_at_i32_hash_value_type, __construct_at_i32_i32_move, __construct_at_i32_ptr_ref,
    __construct_at_i32_ref, __construct_at_usize_allocator, __construct_at_usize_hash_node,
    __construct_at_usize_hash_node_2, __construct_at_usize_hash_value_type, __construct_at_usize_ref,
    __construct_at_usize_usize, __construct_at_with_5_args, __destroy_at, allocator, allocator_traits, default_delete,
    pointer_traits, shared_ptr, unique_ptr, unique_ptr_2, weak_ptr,
};
use crate::lib::set::SetI32Allocator;
use crate::lib::string::{HashBasicString, __string_hash, string};
use crate::lib::tuple::{tuple_0, tuple_1, tuple_1_2};
use crate::lib::type_traits::false_type;
use crate::lib::unordered_map::{
    UnorderedMapBuiltin, UnorderedMapEqualBranchHint, UnorderedMapEqualBuiltin, UnorderedMapEqualI32I32,
    UnorderedMapEqualI32I32Pair, UnorderedMapEqualI32SmallVector, UnorderedMapEqualI32U32, UnorderedMapEqualI32U32_2,
    UnorderedMapEqualI32VectorI32, UnorderedMapEqualI8Array, UnorderedMapEqualI8CharTraitsBool,
    UnorderedMapEqualI8CharTraitsF64, UnorderedMapEqualI8CharTraitsI32, UnorderedMapEqualI8CharTraitsString,
    UnorderedMapEqualI8CharTraitsUsize, UnorderedMapEqualStr, UnorderedMapEqualStringBasicString, UnorderedMapEqualU16,
    UnorderedMapEqualU32U32, UnorderedMapEqualU32Usize, UnorderedMapEqualU32Vector, UnorderedMapEqualUsizeI32,
    UnorderedMapEqualUsizePtr, UnorderedMapEqualUsizeUsize, UnorderedMapEqualUsizeVectorU32,
    UnorderedMapEqualUsizeVectorUsize, UnorderedMapEqualUsizeVoid, UnorderedMapEqualUsizeVoid_2,
    UnorderedMapEqualVoidPtr, UnorderedMapEqualVoidUsize, UnorderedMapEqualVoidVoid, UnorderedMapHasherBranchHint,
    UnorderedMapHasherBuiltin, UnorderedMapHasherI32I32, UnorderedMapHasherI32I32Pair,
    UnorderedMapHasherI32SmallVector, UnorderedMapHasherI32U32, UnorderedMapHasherI32U32_2,
    UnorderedMapHasherI32VectorI32, UnorderedMapHasherI8Array, UnorderedMapHasherI8CharTraitsBool,
    UnorderedMapHasherI8CharTraitsF64, UnorderedMapHasherI8CharTraitsI32, UnorderedMapHasherI8CharTraitsString,
    UnorderedMapHasherI8CharTraitsUsize, UnorderedMapHasherStr, UnorderedMapHasherStringBasicString,
    UnorderedMapHasherU16, UnorderedMapHasherU32U32, UnorderedMapHasherU32Usize, UnorderedMapHasherU32Vector,
    UnorderedMapHasherUsizeI32, UnorderedMapHasherUsizePtr, UnorderedMapHasherUsizeUsize,
    UnorderedMapHasherUsizeVectorU32, UnorderedMapHasherUsizeVectorUsize, UnorderedMapHasherUsizeVoid,
    UnorderedMapHasherUsizeVoid_2, UnorderedMapHasherVoidPtr, UnorderedMapHasherVoidUsize, UnorderedMapHasherVoidVoid,
    UnorderedMapI32String, __unordered_map_equal, __unordered_map_hasher,
};
use crate::lib::unordered_set::{
    Begin, Begin_2, CountUnique, Destroy, EmplaceUnique, End, End_2, EraseUnique, Find, FindHeapEntry, Size,
    UnorderedSetI32EqualTo,
};
use crate::lib::utility::{
    CallWithKeyBasicBlock, CallWithKeyIdentifier, CallWithKeyWasmCode, ConstructWithPiecewiseConstructT, Get,
    NewPiecewiseConstructT, NewPiecewiseConstructTI32, PairI32ConstI32Vector, PairStringHashNodeHashIterator,
    PairU32ConstU32, PairU32ConstUsize, PairUsizeConstI8, PairUsizeConstUsize,
    TryKeyExtractionImplEmplaceUniqueClosure, TryKeyExtractionImplEmplaceUniqueClosureClosure,
    TryKeyExtractionImplEmplaceUniqueClosureClosureWithArg1, TryKeyExtractionImplEmplaceUniqueClosureClosureWithPc,
    TryKeyExtractionImplEmplaceUniqueClosureWithPc, TryKeyExtractionImplEmplaceUniqueClosureWithWithoutKeyWasmCode,
    __exception_guard_noexceptions, __exchange_usize, __make_exception_guard, __priority_tag_0, __priority_tag_1,
    __try_key_extraction_2, __try_key_extraction_3, __try_key_extraction_emplace_unique_closure,
    __try_key_extraction_emplace_unique_closure_3, __try_key_extraction_emplace_unique_closure_4,
    __try_key_extraction_emplace_unique_closure_emplace_unique_closure,
    __try_key_extraction_emplace_unique_closure_move, __try_key_extraction_emplace_unique_closure_tuple,
    __try_key_extraction_piecewise_construct_t_tuple, pair, piecewise_construct_t,
};
use crate::lib::vector::{VectorI32PairI32, VectorUsizePairUsize, vector};
use crate::opaque::{
    HashValueTypeI32VectorI32, HashValueTypeI8, HashValueTypeU32, HashValueTypeUsizeU32, HashValueTypeUsizeUsize,
    __hash_value_type,
};
use crate::src::base::{hashing, small_map};
use crate::src::base::hashing::{HashValue, HashValueWithCStr, hash};
use crate::src::base::logging::NeWithValue;
use crate::src::base::small_map::Inc_2;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::thread_id::ThreadId;
use crate::src::base::unique_array::{New, UniqueArray};
use crate::src::common::globals::{BranchHint, InlineCacheState};
use crate::src::heap::memory_pool::Ctor;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetI32Allocator;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use std::ptr;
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
use crate::lib::memory::{
    AllocatorStringPairLocalLabel, AllocatorStringPairLocalValue, UniquePtrStringHashValueTypeDeclarable,
    __construct_at_usize_string,
};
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
use crate::lib::utility::{
    PairStringBasicStringDeclarable, __try_key_extraction_emplace_unique_closure_emplace_unique_closure_move_3,
    __try_key_extraction_emplace_unique_closure_ptr,
};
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
use crate::lib::unordered_map::{
    UnorderedMapEqualI32ScriptType, UnorderedMapEqualI8CharTraitsCachedKey,
    UnorderedMapEqualI8CharTraitsCrashKeyStoreEntry, UnorderedMapHasherI32ScriptType,
    UnorderedMapHasherI8CharTraitsCachedKey, UnorderedMapHasherI8CharTraitsCrashKeyStoreEntry,
};
#[cfg(feature = "unittests")]
use crate::lib::utility::PairStringBasicStringCrashKeyStoreEntry;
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
use crate::include::v8_value;
#[cfg(feature = "v8")]
use crate::include::v8_context::Context;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::lib::functional::EqualToSharedFunctionInfo;
#[cfg(feature = "v8")]
use crate::lib::map::MapV8InspectorSessionImpl;
#[cfg(feature = "v8")]
use crate::lib::memory::{
    AllocatorSharedFunctionInfoTagged, UniquePtrArrayHeapObjectTagged_4, UniquePtrHeapObjectTagged,
    UniquePtrModuleZoneAllocator, UniquePtrOperation, UniquePtrScript, UniquePtrString16HashNode,
    UniquePtrWasmWrapperHandle, __construct_at_i32_i32_hash_value_type, __construct_at_i32_zone_allocator,
    __construct_at_usize_i32, __construct_at_usize_zone_allocator,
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
    UnorderedMapEqualVirtualObjectU32, UnorderedMapEqualVirtualObjectValueNode, UnorderedMapEqualWasmCode,
    UnorderedMapEqualWasmGCForegroundTask, UnorderedMapEqualWasmWrapperHandleSharedPtr,
    UnorderedMapEqualWasmWrapperHandleWeakPtrImportWrapperCacheKey,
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
    UnorderedMapHasherVariableTrackerState, UnorderedMapHasherVirtualObjectU32,
    UnorderedMapHasherVirtualObjectValueNode, UnorderedMapHasherWasmCode, UnorderedMapHasherWasmGCForegroundTask,
    UnorderedMapHasherWasmWrapperHandleSharedPtr, UnorderedMapHasherWasmWrapperHandleWeakPtrImportWrapperCacheKey,
    UnorderedMapHasherWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey, UnorderedMapHasherWeakScriptHandle,
};
#[cfg(feature = "v8")]
use crate::lib::unordered_set::UnorderedSetHeapObject;
#[cfg(feature = "v8")]
use crate::lib::utility::{
    PairAsyncCompileJobConst, PairBasePageConst, PairBasicBlockConstGeneratorSplitEdge, PairBasicBlockConstNodeBase,
    PairBytecodeConst, PairI32ConstI32UnorderedMap, PairI32ConstSampler, PairI32ConstV8ConsoleMessageStorage,
    PairIsolateConstIsolateInfo, PairMutablePage, PairNativeModuleConstWasmCode, PairNativeModuleConstWeakScriptHandle,
    PairNativeModulePtr, PairOperationHashIterator, PairPageMemoryRegionConst, PairSamplingHeapProfilerSampleConst,
    PairString16ConstI32, PairString16ConstValue, PairStringBasicStringFlag, PairWasmCodeConst, __try_key_extraction_4,
    __try_key_extraction_5, __try_key_extraction_handle, __try_key_extraction_pair, __try_key_extraction_pair_3,
    __try_key_extraction_pair_4, __try_key_extraction_pair_5, __try_key_extraction_piecewise_construct_t_tuple_tuple_2,
    __try_key_extraction_ptr, __try_key_extraction_ref, __try_key_extraction_shared_ptr, __try_key_extraction_string,
    __try_key_extraction_string_2, __try_key_extraction_unique_ptr,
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
use crate::src::api::api;
#[cfg(feature = "v8")]
use crate::src::ast::scopes::Scope;
#[cfg(feature = "v8")]
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::JSDispatchHandle;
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
use crate::src::copies::lib::tuple::TupleValueNode;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::{Isolate, PerIsolateThreadData};
#[cfg(feature = "v8")]
use crate::src::handles::handles::{DirectHandle, Handle, HandleEqualTo, HandleHash};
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
    ZoneAllocatorStringPair,
};
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::{NodeVector, ZoneUnorderedSetInlinedAllocation, ZoneVector};
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::ZoneList;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::dispatch::WeakPtr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::TaskRunner;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{__construct_at_ref, __construct_at_with_3_args};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::optional;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::tuple_2;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::{CallWithKey, CallWithKeyString};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::{v8_isolate, v8_script};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::Local;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::builtins::profile_data_reader::ProfileDataFromFileInternal;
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
    pub __next: *mut __hash_node_base<_NodePtr>,
    pub _of: PhantomData<_NodePtr>,
}

#[cfg(feature = "shell")]
pub type HashNodeBaseWorker = __hash_node_base<*mut __hash_node<shared_ptr<Worker>, shared_ptr<Worker>>>;

#[cfg(feature = "v8")]
pub type HashNodeBaseWasmWrapperHandle =
    __hash_node_base<*mut __hash_node<shared_ptr<WasmWrapperHandle>, shared_ptr<WasmWrapperHandle>>>;

#[cfg(feature = "v8")]
pub type HashNodeBaseEvaluateCallback =
    __hash_node_base<*mut __hash_node<shared_ptr<EvaluateCallback>, shared_ptr<EvaluateCallback>>>;

#[cfg(feature = "v8")]
pub type HashNodeBaseHeapObject = __hash_node_base<*mut __hash_node<Handle<HeapObject>, Handle<HeapObject>>>;

#[cfg(feature = "v8")]
pub type HashNodeBaseModule = __hash_node_base<*mut __hash_node<Handle<Module>, Handle<Module>>>;

#[cfg(feature = "v8")]
pub type HashNodeBaseString = __hash_node_base<*mut __hash_node<Handle<String>, Handle<String>>>;

#[cfg(feature = "v8")]
pub type HashNodeBaseNativeContext = __hash_node_base<*mut __hash_node<Tagged<NativeContext>, Tagged<NativeContext>>>;

#[cfg(feature = "v8")]
pub type HashNodeBaseSourceTextModule =
    __hash_node_base<*mut __hash_node<Tagged<SourceTextModule>, Tagged<SourceTextModule>>>;

impl<T: Copy, U: Copy> __hash_node_base<*mut __hash_node<T, U>> {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self {
        pointer_traits::<*mut __hash_node_base<*mut __hash_node<T, U>>>::pointer_to(this)
    }

    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node<T, U> {
        pointer_traits::pointer_to(this) as *mut __hash_node<T, U>
    }

    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node<T, U>)).__hash }

    #[inline]
    pub unsafe fn new() -> Self { Self { __next: ptr::null_mut(), _of: PhantomData } }

    #[inline]
    pub unsafe fn with_next(__next: *mut Self) -> Self { Self { __next, _of: PhantomData } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node<_Tp, T> {
    pub base: __hash_node_base<*mut __hash_node<_Tp, T>>,
    pub __hash: usize,
    pub __value: T,
    pub _of: PhantomData<_Tp>,
}

#[cfg(feature = "v8")]
pub type HashNodeIterationCount =
    __hash_node<__hash_value_type<*const Block, IterationCount>, pair<*const Block, IterationCount>>;

#[cfg(feature = "v8")]
pub type HashNodeLoopInfo =
    __hash_node<__hash_value_type<*const Block, LoopFinderLoopInfo>, pair<*const Block, LoopFinderLoopInfo>>;

#[cfg(feature = "v8")]
pub type HashNodeSimd128ReplaceLaneOp = __hash_node<
    __hash_value_type<*const LoadOp, *const Simd128ReplaceLaneOp>,
    pair<*const LoadOp, *const Simd128ReplaceLaneOp>,
>;

#[cfg(feature = "v8")]
pub type HashNodeOpIndexSimd128ReplaceLaneOp =
    __hash_node<__hash_value_type<*const Simd128ReplaceLaneOp, OpIndex>, pair<*const Simd128ReplaceLaneOp, OpIndex>>;

#[cfg(feature = "v8")]
pub type HashNodeBasicBlockBasicBlock =
    __hash_node<__hash_value_type<*const BasicBlock, *const BasicBlock>, pair<*const BasicBlock, *const BasicBlock>>;

#[cfg(feature = "v8")]
pub type HashNodeBlock =
    __hash_node<__hash_value_type<*const BasicBlock, *mut Block>, pair<*const BasicBlock, *mut Block>>;

#[cfg(feature = "v8")]
pub type HashNodeI32DeoptFrame = __hash_node<__hash_value_type<*const DeoptFrame, i32>, pair<*const DeoptFrame, i32>>;

#[cfg(feature = "v8")]
pub type HashNodeBasicBlockNodeBase =
    __hash_node<__hash_value_type<*const NodeBase, *const BasicBlock>, pair<*const NodeBase, *const BasicBlock>>;

#[cfg(feature = "v8")]
pub type HashNodeOpIndexNodeBase =
    __hash_node<__hash_value_type<*const NodeBase, OpIndex>, pair<*const NodeBase, OpIndex>>;

#[cfg(feature = "v8")]
pub type HashNodeI32VirtualObject =
    __hash_node<__hash_value_type<*const VirtualObject, i32>, pair<*const VirtualObject, i32>>;

#[cfg(feature = "torque_base")]
pub type HashNodeInstanceTypeTree = __hash_node<
    __hash_value_type<*const ClassType, *mut InstanceTypeTree>,
    pair<*const ClassType, *mut InstanceTypeTree>,
>;

#[cfg(feature = "torque_base")]
pub type HashNodeUsizeDeclarable =
    __hash_node<__hash_value_type<*const Declarable, usize>, pair<*const Declarable, usize>>;

#[cfg(feature = "torque_base")]
pub type HashNodeIdentifier =
    __hash_node<__hash_value_type<*const Expression, *const Identifier>, pair<*const Expression, *const Identifier>>;

#[cfg(feature = "torque_base")]
pub type HashNodeSourcePosition =
    __hash_node<__hash_value_type<*const Field, SetSourcePosition>, pair<*const Field, SetSourcePosition>>;

#[cfg(feature = "torque_base")]
pub type HashNodeUsizeField = __hash_node<__hash_value_type<*const Field, usize>, pair<*const Field, usize>>;

#[cfg(feature = "torque_base")]
pub type HashNodeUsizeValue = __hash_node<__hash_value_type<*const Value, usize>, pair<*const Value, usize>>;

#[cfg(feature = "v8")]
pub type HashNodeU8 =
    __hash_node<__hash_value_type<*const WasmCode, UniqueArray<u8>>, pair<*const WasmCode, UniqueArray<u8>>>;

pub type HashNodeVoidPtr = __hash_node<
    __hash_value_type<*const rt::c_void, *mut *const rt::c_void>,
    pair<*const rt::c_void, *mut *const rt::c_void>,
>;

#[cfg(feature = "v8")]
pub type HashNodeBackingStore = __hash_node<
    __hash_value_type<*const rt::c_void, weak_ptr<BackingStore>>,
    pair<*const rt::c_void, weak_ptr<BackingStore>>,
>;

pub type HashNodeUsizeVoid = __hash_node<__hash_value_type<*const rt::c_void, usize>, pair<*const rt::c_void, usize>>;

pub type HashNodeI32I32HashValueType = __hash_node<__hash_value_type<i32, i32>, pair<i32, i32>>;

#[cfg(feature = "v8")]
pub type HashNodeI32Map =
    __hash_node<__hash_value_type<i32, MapV8InspectorSessionImpl>, pair<i32, MapV8InspectorSessionImpl>>;

pub type HashNodeBuiltin = __hash_node<__hash_value_type<i32, SetI32Allocator>, pair<i32, SetI32Allocator>>;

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
pub type HashNodeScopeInfoHandle = __hash_node<__hash_value_type<i32, Handle<ScopeInfo>>, pair<i32, Handle<ScopeInfo>>>;

#[cfg(feature = "v8")]
pub type HashNodeScopeInfoTagged = __hash_node<__hash_value_type<i32, Tagged<ScopeInfo>>, pair<i32, Tagged<ScopeInfo>>>;

#[cfg(feature = "v8")]
pub type HashNodeConstant = __hash_node<__hash_value_type<i32, Constant>, pair<i32, Constant>>;

#[cfg(feature = "v8")]
pub type HashNodeScheduleGraphNode =
    __hash_node<__hash_value_type<i32, *mut ScheduleGraphNode>, pair<i32, *mut ScheduleGraphNode>>;

#[cfg(feature = "v8")]
pub type HashNodeNodeI32HashValueType = __hash_node<__hash_value_type<i32, *mut Node>, pair<i32, *mut Node>>;

#[cfg(feature = "v8")]
pub type HashNodeValueNode = __hash_node<
    __hash_value_type<i32, SnapshotTableKey<*const ValueNode, NoKeyData>>,
    pair<i32, SnapshotTableKey<*const ValueNode, NoKeyData>>,
>;

#[cfg(feature = "v8")]
pub type HashNodeVariable = __hash_node<__hash_value_type<i32, Variable>, pair<i32, Variable>>;

#[cfg(feature = "v8")]
pub type HashNodeString16 = __hash_node<__hash_value_type<i32, String16>, pair<i32, String16>>;

#[cfg(feature = "v8")]
pub type HashNodeV8DebuggerId = __hash_node<__hash_value_type<i32, V8DebuggerId>, pair<i32, V8DebuggerId>>;

#[cfg(feature = "v8")]
pub type HashNodeNodeIsizeHashValueType = __hash_node<__hash_value_type<isize, *mut Node>, pair<isize, *mut Node>>;

#[cfg(feature = "v8")]
pub type HashNodeNodeI32Pair = __hash_node<__hash_value_type<pair<i32, i8>, *mut Node>, pair<pair<i32, i8>, *mut Node>>;

pub type HashNodeI32I32Pair = __hash_node<__hash_value_type<pair<i32, i32>, i32>, pair<pair<i32, i32>, i32>>;

#[cfg(feature = "v8")]
pub type HashNodeNodeIsizePair =
    __hash_node<__hash_value_type<pair<isize, i8>, *mut Node>, pair<pair<isize, i8>, *mut Node>>;

#[cfg(feature = "cctest")]
pub type HashNodeCcTest = __hash_node<__hash_value_type<string, *mut CcTest>, pair<string, *mut CcTest>>;

pub type HashNodeBoolString = __hash_node<__hash_value_type<string, bool>, pair<string, bool>>;

pub type HashNodeF64 = __hash_node<__hash_value_type<string, f64>, pair<string, f64>>;

pub type HashNodeI32String = __hash_node<__hash_value_type<string, i32>, pair<string, i32>>;

#[cfg(feature = "redline")]
pub type HashNodeAction = __hash_node<__hash_value_type<string, Action>, pair<string, Action>>;

#[cfg(feature = "torque_base")]
pub type HashNodeLocalLabel = __hash_node<
    __hash_value_type<string, optional<*mut Binding<LocalLabel>>>,
    pair<string, optional<*mut Binding<LocalLabel>>>,
>;

#[cfg(feature = "torque_base")]
pub type HashNodeLocalValue = __hash_node<
    __hash_value_type<string, optional<*mut Binding<LocalValue>>>,
    pair<string, optional<*mut Binding<LocalValue>>>,
>;

pub type HashNodeStringBasicStringString = __hash_node<__hash_value_type<string, string>, pair<string, string>>;

#[cfg(feature = "testing")]
pub type HashNodeTestSuite = __hash_node<__hash_value_type<string, *mut TestSuite>, pair<string, *mut TestSuite>>;

pub type HashNodeUsizeString = __hash_node<__hash_value_type<string, usize>, pair<string, usize>>;

#[cfg(feature = "shell")]
pub type HashNodeCounter = __hash_node<__hash_value_type<string, *mut Counter>, pair<string, *mut Counter>>;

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
pub type HashNodeNodeValueNode =
    __hash_node<__hash_value_type<TupleValueNode, *mut maglev_ir::Node>, pair<TupleValueNode, *mut maglev_ir::Node>>;

#[cfg(feature = "torque_base")]
pub type HashNodeType = __hash_node<__hash_value_type<TypeVector, *const Type>, pair<TypeVector, *const Type>>;

#[cfg(feature = "torque_base")]
pub type HashNodeCallable = __hash_node<__hash_value_type<TypeVector, *mut Callable>, pair<TypeVector, *mut Callable>>;

pub type HashNodeI32U32 = __hash_node<__hash_value_type<u32, i32>, pair<u32, i32>>;

pub type HashNodeU32U32 = __hash_node<__hash_value_type<u32, u32>, pair<u32, u32>>;

pub type HashNodeUsizePtr = __hash_node<__hash_value_type<u32, *mut usize>, pair<u32, *mut usize>>;

pub type HashNodeBranchHint = __hash_node<__hash_value_type<u32, BranchHint>, pair<u32, BranchHint>>;

#[cfg(feature = "v8")]
pub type HashNodeFixedUInt16Array =
    __hash_node<__hash_value_type<u32, Handle<FixedUInt16Array>>, pair<u32, Handle<FixedUInt16Array>>>;

#[cfg(feature = "v8")]
pub type HashNodeCharacterRange =
    __hash_node<__hash_value_type<u32, *mut ZoneList<CharacterRange>>, pair<u32, *mut ZoneList<CharacterRange>>>;

#[cfg(feature = "v8")]
pub type HashNodeVariableTrackerState =
    __hash_node<__hash_value_type<u32, VariableTrackerState>, pair<u32, VariableTrackerState>>;

#[cfg(feature = "v8")]
pub type HashNodeVirtualObjectU32 = __hash_node<
    __hash_value_type<u32, *mut escape_analysis::VirtualObject>,
    pair<u32, *mut escape_analysis::VirtualObject>,
>;

#[cfg(feature = "v8")]
pub type HashNodeBranchHintMap = __hash_node<__hash_value_type<u32, BranchHintMap>, pair<u32, BranchHintMap>>;

#[cfg(feature = "v8")]
pub type HashNodeFunctionTypeFeedback =
    __hash_node<__hash_value_type<u32, FunctionTypeFeedback>, pair<u32, FunctionTypeFeedback>>;

pub type HashNodeStrUsize = __hash_node<__hash_value_type<usize, *const u8>, pair<usize, *const u8>>;

pub type HashNodeU16 = __hash_node<__hash_value_type<usize, *const u16>, pair<usize, *const u16>>;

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
pub type HashNodeCancelable = __hash_node<__hash_value_type<usize, *mut Cancelable>, pair<usize, *mut Cancelable>>;

pub type HashNodeVoidUsize = __hash_node<__hash_value_type<usize, *mut rt::c_void>, pair<usize, *mut rt::c_void>>;

#[cfg(feature = "shell")]
pub type HashNodeStringBasicStringModule =
    __hash_node<__hash_value_type<Global<v8_script::Module>, string>, pair<Global<v8_script::Module>, string>>;

#[cfg(feature = "shell")]
pub type HashNodeDelayedTaskRunner = __hash_node<
    __hash_value_type<*mut TaskRunner, weak_ptr<DelayedTaskRunner>>,
    pair<*mut TaskRunner, weak_ptr<DelayedTaskRunner>>,
>;

#[cfg(feature = "v8")]
pub type HashNodeU32JSDispatchHandle =
    __hash_node<__hash_value_type<JSDispatchHandle, u32>, pair<JSDispatchHandle, u32>>;

#[cfg(feature = "v8")]
pub type HashNodePerIsolateThreadData =
    __hash_node<__hash_value_type<ThreadId, *mut PerIsolateThreadData>, pair<ThreadId, *mut PerIsolateThreadData>>;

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
pub type HashNodeCluster = __hash_node<__hash_value_type<Builtin, *mut Cluster>, pair<Builtin, *mut Cluster>>;

#[cfg(feature = "v8")]
pub type HashNodeProfileNode = __hash_node<
    __hash_value_type<CodeEntryAndPosition, *mut ProfileNode>,
    pair<CodeEntryAndPosition, *mut ProfileNode>,
>;

#[cfg(feature = "v8")]
pub type HashNodeUsizeHeapObject =
    __hash_node<__hash_value_type<Handle<HeapObject>, usize>, pair<Handle<HeapObject>, usize>>;

#[cfg(feature = "v8")]
pub type HashNodeUnorderedStringSet = __hash_node<
    __hash_value_type<Handle<Module>, *mut UnorderedStringSet>,
    pair<Handle<Module>, *mut UnorderedStringSet>,
>;

#[cfg(feature = "v8")]
pub type HashNodeObjectString =
    __hash_node<__hash_value_type<Handle<String>, Handle<Object>>, pair<Handle<String>, Handle<Object>>>;

#[cfg(feature = "v8")]
pub type HashNodeStringUnorderedMap =
    __hash_node<__hash_value_type<InstanceType, UnorderedMapI32String>, pair<InstanceType, UnorderedMapI32String>>;

#[cfg(feature = "v8")]
pub type HashNodeCpuProfiler =
    __hash_node<__hash_value_type<*mut Isolate, *mut CpuProfiler>, pair<*mut Isolate, *mut CpuProfiler>>;

#[cfg(feature = "v8")]
pub type HashNodeWasmGCForegroundTask = __hash_node<
    __hash_value_type<*mut Isolate, *mut WasmGCForegroundTask>,
    pair<*mut Isolate, *mut WasmGCForegroundTask>,
>;

#[cfg(feature = "v8")]
pub type HashNodePerIsolateDebugData =
    __hash_node<__hash_value_type<*mut Isolate, PerIsolateDebugData>, pair<*mut Isolate, PerIsolateDebugData>>;

#[cfg(feature = "v8")]
pub type HashNodeUsizePair = __hash_node<
    __hash_value_type<*mut MemoryChunk, VectorUsizePairUsize>,
    pair<*mut MemoryChunk, VectorUsizePairUsize>,
>;

#[cfg(feature = "v8")]
pub type HashNodeIsize = __hash_node<__hash_value_type<*mut MutablePage, isize>, pair<*mut MutablePage, isize>>;

#[cfg(feature = "v8")]
pub type HashNodeI32Scope = __hash_node<__hash_value_type<*mut Scope, i32>, pair<*mut Scope, i32>>;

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
pub type HashNodeStrHeapObject =
    __hash_node<__hash_value_type<TaggedHeapObject, *const i8>, pair<TaggedHeapObject, *const i8>>;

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
    __hash_value_type<FeedbackSource, *const ProcessedFeedback>,
    pair<FeedbackSource, *const ProcessedFeedback>,
>;

#[cfg(feature = "v8")]
pub type HashNodeCachedStateValues = __hash_node<
    __hash_value_type<FrameStateInput, *mut CachedStateValues>,
    pair<FrameStateInput, *mut CachedStateValues>,
>;

#[cfg(feature = "v8")]
pub type HashNodeBoolNode = __hash_node<__hash_value_type<*mut Node, bool>, pair<*mut Node, bool>>;

#[cfg(feature = "v8")]
pub type HashNodeI32Node = __hash_node<__hash_value_type<*mut Node, i32>, pair<*mut Node, i32>>;

#[cfg(feature = "v8")]
pub type HashNodeNodeVector = __hash_node<__hash_value_type<*mut Node, NodeVector>, pair<*mut Node, NodeVector>>;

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
    __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut PackNode>>, pair<OpIndex, ZoneVector<*mut PackNode>>>;

#[cfg(feature = "v8")]
pub type HashNodeShufflePackNode = __hash_node<
    __hash_value_type<OpIndex, ZoneVector<*mut ShufflePackNode>>,
    pair<OpIndex, ZoneVector<*mut ShufflePackNode>>,
>;

#[cfg(feature = "v8")]
pub type HashNodePackNode = __hash_node<__hash_value_type<OpIndex, *mut PackNode>, pair<OpIndex, *mut PackNode>>;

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
    __hash_value_type<*mut InlinedAllocation, *mut ZoneUnorderedSetInlinedAllocation>,
    pair<*mut InlinedAllocation, *mut ZoneUnorderedSetInlinedAllocation>,
>;

#[cfg(feature = "v8")]
pub type HashNodeVirtualObjectValueNode =
    __hash_node<__hash_value_type<*mut ValueNode, *mut VirtualObject>, pair<*mut ValueNode, *mut VirtualObject>>;

#[cfg(feature = "torque_base")]
pub type HashNodeUsizeCallable = __hash_node<__hash_value_type<*mut Callable, usize>, pair<*mut Callable, usize>>;

#[cfg(feature = "v8")]
pub type HashNodeWasmWrapperHandleWeakPtrImportWrapperCacheKey = __hash_node<
    __hash_value_type<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>,
    pair<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>,
>;

#[cfg(feature = "v8")]
pub type HashNodeCodeToLogPerModule =
    __hash_node<__hash_value_type<*mut NativeModule, CodeToLogPerModule>, pair<*mut NativeModule, CodeToLogPerModule>>;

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
    __hash_node<__hash_value_type<String16, *mut PropertyPreview>, pair<String16, *mut PropertyPreview>>;

#[cfg(feature = "v8")]
pub type HashNodeStackFrame = __hash_node<
    __hash_value_type<CachedStackFrameKey, weak_ptr<StackFrame>>,
    pair<CachedStackFrameKey, weak_ptr<StackFrame>>,
>;

#[cfg(feature = "v8")]
pub type HashNodeI32V8DebuggerAgentImpl =
    __hash_node<__hash_value_type<*mut V8DebuggerAgentImpl, i32>, pair<*mut V8DebuggerAgentImpl, i32>>;

#[cfg(feature = "v8")]
pub type HashNodeI32V8RuntimeAgentImpl =
    __hash_node<__hash_value_type<*mut V8RuntimeAgentImpl, i32>, pair<*mut V8RuntimeAgentImpl, i32>>;

#[cfg(feature = "v8")]
pub type HashNodeAsyncStackTraceVoid = __hash_node<
    __hash_value_type<*mut rt::c_void, weak_ptr<AsyncStackTrace>>,
    pair<*mut rt::c_void, weak_ptr<AsyncStackTrace>>,
>;

pub type HashNodeUsizeVoid_2 = __hash_node<__hash_value_type<*mut rt::c_void, usize>, pair<*mut rt::c_void, usize>>;

#[cfg(feature = "v8")]
pub type HashNodeSerializerReference =
    __hash_node<__hash_value_type<*mut rt::c_void, SerializerReference>, pair<*mut rt::c_void, SerializerReference>>;

pub type HashNodeVoidVoid =
    __hash_node<__hash_value_type<*mut rt::c_void, *mut rt::c_void>, pair<*mut rt::c_void, *mut rt::c_void>>;

#[cfg(feature = "v8")]
pub type HashNodeAbstractCode = __hash_node<
    pair<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>>,
    pair<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>>,
>;

#[cfg(feature = "redline")]
pub type HashNodeStatement = __hash_node<
    *mut vector<*mut Statement, allocator<*mut Statement>>,
    *mut vector<*mut Statement, allocator<*mut Statement>>,
>;

impl<_Tp: Copy, T: Copy> __hash_node<_Tp, T> {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut T { &raw mut (*this).__value }

    #[inline]
    pub unsafe fn construct<_Alloc: Copy, U: Copy>(this: *mut Self, __hash: usize, __na: U, __args: T) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<_Alloc>::construct_with_arg_ref(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn construct_ref<_Alloc: Copy, U: Copy>(this: *mut Self, __hash: usize, __na: U, __args: *mut T) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<_Alloc>::construct_with_arg_ref_2(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn construct_hash_node<U: Copy, V: Copy, const N: bool, W: Copy, X: Copy>(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: U,
    ) where
        T: NewWithZone<U, V, N, W, X, N>,
    {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::construct_with_arg::<_, _, V, N, W, X, N>(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl<_Tp: Copy> __hash_node<_Tp, _Tp> {
    #[inline]
    pub unsafe fn construct_ptr(this: *mut Self, __hash: usize, __na: allocator<Self>, __args: _Tp) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::construct_with_arg_allocator(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn construct_hash_node_move(this: *mut Self, __hash: usize, __na: allocator<Self>, __args: *mut _Tp)
    where
        _Tp: Ctor<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::construct_with_arg_allocator_4::<_Tp, _>(__na, Self::__get_value(this), __args);
    }
}

impl<T: Copy, U: Copy> __hash_node<__hash_value_type<*const T, *const U>, pair<*const T, *const U>> {
    #[inline]
    pub unsafe fn construct_ptr_2<_Alloc: Copy, V: Copy>(
        this: *mut Self,
        __hash: usize,
        __na: V,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const *const T>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<_Alloc>::construct_ref_ptr(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }
}

impl<T: Copy, U: Copy> __hash_node<__hash_value_type<T, U>, pair<T, U>> {
    #[inline]
    pub unsafe fn construct_tuple<_Alloc: Copy, _Args1: Copy, _Args2: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        __hash: usize,
        __na: V,
        __args: piecewise_construct_t,
        __args_2: _Args1,
        __args_3: W,
    ) where
        *mut pair<T, U>:
            ConstructAtI32Pair<piecewise_construct_t, _Args1, W, *const piecewise_construct_t, _Args1, _Args2, X, 0>,
    {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<_Alloc>::construct_with_3_args::<
            _,
            *const piecewise_construct_t,
            _Args1,
            _Args2,
            _,
            _,
            _,
            _,
            X,
            0,
        >(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn construct_move_hash_value_type___hash_node_allocator_2(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut T>,
        __args_3: tuple_0,
    ) where
        *mut pair<T, U>: ConstructAtClassType<
                piecewise_construct_t,
                tuple_1_2<*mut T>,
                tuple_0,
                *const piecewise_construct_t,
                tuple_1_2<*mut T>,
                tuple_0,
            >,
    {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::construct_with_3_args_allocator::<
            pair<T, U>,
            *const piecewise_construct_t,
            tuple_1_2<*mut T>,
            tuple_0,
            _,
            _,
            _,
        >(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn construct_tuple_hash_value_type___hash_node_allocator_tuple<V: Copy>(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const T>,
        __args_3: tuple_0,
    ) where
        U: New<V>,
    {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::construct_hash_value_type::<V>(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn construct_ref_pair<_Alloc: Copy, V: Copy, W: Copy>(this: *mut Self, __hash: usize, __na: V, __args: W)
    where
        pair<T, U>: NewWithI32<W>,
    {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<_Alloc>::construct_pair_ref(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn construct_hash_value_type_allocator_2(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: *mut pair<T, U>,
    ) where
        U: NewWithZone<*mut U, (), false, (), (), false>,
    {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::construct_pair_allocator(__na, Self::__get_value(this), __args);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_hash_value_type_zone_allocator(
        this: *mut Self,
        __hash: usize,
        __na: *mut ZoneAllocator<Self>,
        __args: *mut pair<T, U>,
    ) where
        U: Ctor<*mut U, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::construct_with_arg_ref_3::<
            pair<T, U>,
            *mut ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            *mut pair<T, U>,
            0,
        >(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn construct_tuple_hash_value_type___hash_node_allocator_tuple_2<_Args1: Copy, V: Copy>(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: _Args1,
        __args_3: tuple_0,
    ) where
        T: NewWithZone<V, (), false, (), (), false>,
        *mut _Args1: Get<V>,
        U: v8_maybe::New,
    {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::construct_allocator_tuple_pair_3::<_, _, _, V>(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn construct_tuple_hash_value_type___hash_node_allocator_move_tuple<_Args1: Copy, V: Copy>(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: _Args1,
        __args_3: tuple_1_2<*mut U>,
    ) where
        pair<T, U>: NewPiecewiseConstructTI32<_Args1, tuple_1_2<*mut U>, V, *mut U>,
    {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::construct_with_3_args_ref::<
            _,
            _,
            _,
            _,
            _,
            V,
            *mut U,
        >(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }
}

impl<T: Copy, U: Copy> __hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>> {
    #[inline]
    pub unsafe fn construct_tuple_tuple<_Alloc: Copy, V: Copy>(
        this: *mut Self,
        __hash: usize,
        __na: V,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const T>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<_Alloc>::construct_ref_tuple_2(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn construct_move<_Alloc: Copy, V: Copy>(
        this: *mut Self,
        __hash: usize,
        __na: V,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut T>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<_Alloc>::construct_ref_tuple_3(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn construct_tuple_hash_value_type___hash_node_allocator_tuple_3<_Args1: Copy, V: Copy>(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: _Args1,
        __args_3: tuple_0,
    ) where
        T: NewWithZone<V, (), false, (), (), false>,
        *mut _Args1: Get<V>,
    {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<allocator<__hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>>>>::construct_hash_value_type_2::<_Args1, V>(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }
}

impl<_Tp: Copy, T: Copy, U: Copy> __hash_node<_Tp, pair<T, U>> {
    #[inline]
    pub unsafe fn construct_usize<_Alloc: Copy, _Args0: Copy, _Args1: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        __hash: usize,
        __na: V,
        __args: W,
        __args_2: X,
    ) where
        *mut pair<T, U>: memory::ConstructAt<W, X, _Args0, _Args1>,
    {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<_Alloc>::construct_with_2_args::<pair<T, U>, _Args0, _Args1, V, W, X>(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
        );
    }
}

impl<T: Copy> __hash_node<__hash_value_type<T, i32>, pair<T, i32>> {
    #[inline]
    pub unsafe fn construct_move_hash_value_type___hash_node_allocator(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut T>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::construct_allocator_move(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn construct_tuple_tuple<_Alloc: Copy, U: Copy>(
        this: *mut Self,
        __hash: usize,
        __na: U,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const T>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<_Alloc>::construct_ref_tuple_4(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }
}

impl<T: Copy> __hash_node<__hash_value_type<T, usize>, pair<T, usize>> {
    #[inline]
    pub unsafe fn construct_hash_value_type_allocator(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: pair<T, usize>,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::construct_pair_hash_value_type(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn construct_tuple_hash_value_type___hash_node_allocator_tuple_3(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const T>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<allocator<__hash_node<__hash_value_type<T, usize>, pair<T, usize>>>>::construct_ref_tuple_6(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

#[cfg(feature = "v8")]
impl HashNodeI32Map {
    #[inline]
    pub unsafe fn construct_tuple_i32<_Args1: Copy, T: Copy>(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: _Args1,
        __args_3: tuple_0,
    ) where
        pair<i32, MapV8InspectorSessionImpl>: ConstructWithPiecewiseConstructT<_Args1, T>,
    {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<allocator<HashNodeI32Map>>::construct_allocator_tuple_pair::<
            _Args1,
            i32,
            MapV8InspectorSessionImpl,
            T,
        >(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }
}

impl HashNodeI32String {
    #[inline]
    pub unsafe fn construct_tuple_string<_Args1: Copy, T: Copy>(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: _Args1,
        __args_3: tuple_0,
    ) where
        string: NewWithZone<T, (), false, (), (), false>,
        *mut _Args1: Get<T>,
    {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<allocator<HashNodeI32String>>::construct_allocator_tuple_pair_5::<_Args1, string, T>(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy>
    __hash_node<__hash_value_type<string, optional<*mut Binding<T>>>, pair<string, optional<*mut Binding<T>>>>
{
    #[inline]
    pub unsafe fn construct_string(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const string>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::construct_string_ref_hash_value_type(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl<T: Copy> __hash_node<__hash_value_type<T, u32>, pair<T, u32>> {
    #[inline]
    pub unsafe fn construct_tuple_hash_value_type___hash_node_allocator_tuple_3(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const T>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::<allocator<__hash_node<__hash_value_type<T, u32>, pair<T, u32>>>>::construct_ref_tuple_5(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __hash_node<
        __hash_value_type<String16, unique_ptr<T, default_delete<T>>>,
        pair<String16, unique_ptr<T, default_delete<T>>>,
    >
{
    #[inline]
    pub unsafe fn construct_string16(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const String16>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) = __hash_node_base::with_next(ptr::null_mut());
        (*this).__hash = __hash;
        allocator_traits::construct_allocator_tuple_pair_4(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }
}

impl<T: Copy, U: Copy> ConstructWithHash<*const T, allocator<__hash_node<*const T, *const T>>, *const U>
    for __hash_node<*const T, *const T>
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        __hash: usize,
        __na: allocator<__hash_node<*const T, *const T>>,
        __args: *const T,
    ) {
        __hash_node::<*const T, *const T>::construct_ptr(this, __hash, __na, __args)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(__hash_node<*mut cfg::Block, *mut cfg::Block> as ConstructWithHash<*mut cfg::Block, allocator<__hash_node<*mut cfg::Block, *mut cfg::Block>>, *const *mut cfg::Block>: construct(this: *mut Self, __hash: usize, __na: allocator<__hash_node<*mut cfg::Block, *mut cfg::Block>>, __args: *mut cfg::Block) = Self::construct_ptr);
#[cfg(feature = "torque_base")]
rt::forward!(HashNodeInstanceTypeTree as ConstructWithHashExpression<tuple_1<*const *const ClassType>, allocator<HashNodeInstanceTypeTree>>: construct(this: *mut Self, __hash: usize, __na: allocator<HashNodeInstanceTypeTree>, __args: piecewise_construct_t, __args_2: tuple_1<*const *const ClassType>, __args_3: tuple_0) = Self::construct_instance_type_tree);

impl<T: Copy>
    ConstructWithHash<
        pair<T, usize>,
        allocator<__hash_node<__hash_value_type<T, usize>, pair<T, usize>>>,
        pair<T, usize>,
    > for __hash_node<__hash_value_type<T, usize>, pair<T, usize>>
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        __hash: usize,
        __na: allocator<__hash_node<__hash_value_type<T, usize>, pair<T, usize>>>,
        __args: pair<T, usize>,
    ) {
        __hash_node::<__hash_value_type<T, usize>, pair<T, usize>>::construct_hash_value_type_allocator(
            this, __hash, __na, __args,
        )
    }
}

impl<T: Copy, U: Copy>
    ConstructWithHashExpression<tuple_1_2<*mut T>, allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>
    for __hash_node<__hash_value_type<T, U>, pair<T, U>>
where
    *mut pair<T, U>: ConstructAtClassType<
            piecewise_construct_t,
            tuple_1_2<*mut T>,
            tuple_0,
            *const piecewise_construct_t,
            tuple_1_2<*mut T>,
            tuple_0,
        >,
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        __hash: usize,
        __na: allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut T>,
        __args_3: tuple_0,
    ) {
        __hash_node::<__hash_value_type<T, U>, pair<T, U>>::construct_move_hash_value_type___hash_node_allocator_2(
            this, __hash, __na, __args, __args_2, __args_3,
        )
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(HashNodeIdentifier as ConstructWithHashExpression<tuple_1<*const *const Expression>, allocator<HashNodeIdentifier>>: construct(this: *mut Self, __hash: usize, __na: allocator<HashNodeIdentifier>, __args: piecewise_construct_t, __args_2: tuple_1<*const *const Expression>, __args_3: tuple_0) = Self::construct_identifier);
#[cfg(feature = "torque_base")]
rt::forward!(HashNodeStringBasicStringString as ConstructWithHash<*const pair<string, string>, allocator<HashNodeStringBasicStringString>, *const pair<string, string>>: construct(this: *mut Self, __hash: usize, __na: allocator<HashNodeStringBasicStringString>, __args: *const pair<string, string>) = Self::construct_i8_char_traits);
#[cfg(feature = "torque_base")]
rt::forward!(HashNodeUsizeString as ConstructWithHashExpression<tuple_1<*const string>, allocator<HashNodeUsizeString>>: construct(this: *mut Self, __hash: usize, __na: allocator<HashNodeUsizeString>, __args: piecewise_construct_t, __args_2: tuple_1<*const string>, __args_3: tuple_0) = Self::construct_usize_2);
#[cfg(feature = "torque_base")]
rt::forward!(HashNodeType as ConstructWithHashExpression<tuple_1<*const TypeVector>, allocator<HashNodeType>>: construct(this: *mut Self, __hash: usize, __na: allocator<HashNodeType>, __args: piecewise_construct_t, __args_2: tuple_1<*const TypeVector>, __args_3: tuple_0) = Self::construct_type);
#[cfg(feature = "torque_base")]
rt::forward!(HashNodeCallable as ConstructWithHashExpression<tuple_1<*const TypeVector>, allocator<HashNodeCallable>>: construct(this: *mut Self, __hash: usize, __na: allocator<HashNodeCallable>, __args: piecewise_construct_t, __args_2: tuple_1<*const TypeVector>, __args_3: tuple_0) = Self::construct_callable);
#[cfg(feature = "torque_base")]
rt::forward!(__hash_node<string, string> as ConstructWithHash<*const string, allocator<__hash_node<string, string>>, *const string>: construct(this: *mut Self, __hash: usize, __na: allocator<__hash_node<string, string>>, __args: *const string) = Self::construct_i8);
#[cfg(feature = "torque_base")]
rt::forward!(__hash_node<BuiltinPointerType, BuiltinPointerType> as ConstructWithHash<*mut BuiltinPointerType, allocator<__hash_node<BuiltinPointerType, BuiltinPointerType>>, BuiltinPointerType>: construct(this: *mut Self, __hash: usize, __na: allocator<__hash_node<BuiltinPointerType, BuiltinPointerType>>, __args: *mut BuiltinPointerType) = Self::construct_hash_node_move);
#[cfg(feature = "torque_base")]
rt::forward!(__hash_node<UnionType, UnionType> as ConstructWithHash<*mut UnionType, allocator<__hash_node<UnionType, UnionType>>, UnionType>: construct(this: *mut Self, __hash: usize, __na: allocator<__hash_node<UnionType, UnionType>>, __args: *mut UnionType) = Self::construct_hash_node_move);

impl<_Tp: Copy, T: Copy> Dtor<(), (), (), 0, 0, 0> for __hash_node<_Tp, T> {
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { __hash_node::<_Tp, T>::destroy(this) }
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
    pub __node: *mut __hash_node_base<_NodePtr>,
    pub _of: PhantomData<_NodePtr>,
}

#[cfg(feature = "shell")]
pub type HashIteratorWorker = __hash_iterator<*mut __hash_node<shared_ptr<Worker>, shared_ptr<Worker>>>;

#[cfg(feature = "v8")]
pub type HashIteratorWasmWrapperHandle =
    __hash_iterator<*mut __hash_node<shared_ptr<WasmWrapperHandle>, shared_ptr<WasmWrapperHandle>>>;

#[cfg(feature = "v8")]
pub type HashIteratorEvaluateCallback =
    __hash_iterator<*mut __hash_node<shared_ptr<EvaluateCallback>, shared_ptr<EvaluateCallback>>>;

#[cfg(feature = "v8")]
pub type HashIteratorHeapObject = __hash_iterator<*mut __hash_node<Handle<HeapObject>, Handle<HeapObject>>>;

#[cfg(feature = "v8")]
pub type HashIteratorModule = __hash_iterator<*mut __hash_node<Handle<Module>, Handle<Module>>>;

#[cfg(feature = "v8")]
pub type HashIteratorString = __hash_iterator<*mut __hash_node<Handle<String>, Handle<String>>>;

#[cfg(feature = "v8")]
pub type HashIteratorSourceTextModule =
    __hash_iterator<*mut __hash_node<Tagged<SourceTextModule>, Tagged<SourceTextModule>>>;

impl<T: Copy, U: Copy> __hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __node: ptr::null_mut(), _of: PhantomData } }

    #[inline]
    pub unsafe fn deref(self) -> *mut pair<T, U> {
        rt::check!(!self.__node.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:246: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        __hash_node::<__hash_value_type<T, U>, pair<T, U>>::__get_value(__hash_node_base::__upcast(self.__node))
    }

    #[inline]
    pub unsafe fn arrow(self) -> *mut pair<T, U> {
        rt::check!(!self.__node.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:252: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        pointer_traits::<*mut pair<T, U>>::pointer_to(__hash_node::<__hash_value_type<T, U>, pair<T, U>>::__get_value(
            __hash_node_base::__upcast(self.__node),
        ))
    }
}

impl<T: Copy, U: Copy> __hash_iterator<*mut __hash_node<T, U>> {
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:258: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container iterator\n".as_ptr()));
        (*this).__node = (*(*this).__node).__next;
        this
    }

    #[inline]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::inc(this);
        t
    }

    #[inline]
    pub unsafe fn with_node(__node: *mut __hash_node_base<*mut __hash_node<T, U>>) -> Self {
        Self { __node, _of: PhantomData }
    }
}

#[inline]
pub unsafe fn eq<T: Copy, U: Copy>(
    __x: __hash_iterator<*mut __hash_node<T, U>>,
    __y: __hash_iterator<*mut __hash_node<T, U>>,
) -> bool {
    __x.__node == __y.__node
}

#[inline]
pub unsafe fn ne<T: Copy, U: Copy>(
    __x: __hash_iterator<*mut __hash_node<T, U>>,
    __y: __hash_iterator<*mut __hash_node<T, U>>,
) -> bool {
    !eq(__x, __y)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator<_NodePtr> {
    pub __node: *mut __hash_node_base<_NodePtr>,
    pub _of: PhantomData<_NodePtr>,
}

#[cfg(feature = "shell")]
pub type HashConstIteratorWorker = __hash_const_iterator<*mut __hash_node<shared_ptr<Worker>, shared_ptr<Worker>>>;

#[cfg(feature = "v8")]
pub type HashConstIteratorWasmWrapperHandle =
    __hash_const_iterator<*mut __hash_node<shared_ptr<WasmWrapperHandle>, shared_ptr<WasmWrapperHandle>>>;

#[cfg(feature = "v8")]
pub type HashConstIteratorEvaluateCallback =
    __hash_const_iterator<*mut __hash_node<shared_ptr<EvaluateCallback>, shared_ptr<EvaluateCallback>>>;

#[cfg(feature = "v8")]
pub type HashConstIteratorHeapObject = __hash_const_iterator<*mut __hash_node<Handle<HeapObject>, Handle<HeapObject>>>;

#[cfg(feature = "v8")]
pub type HashConstIteratorModule = __hash_const_iterator<*mut __hash_node<Handle<Module>, Handle<Module>>>;

#[cfg(feature = "v8")]
pub type HashConstIteratorString = __hash_const_iterator<*mut __hash_node<Handle<String>, Handle<String>>>;

#[cfg(feature = "v8")]
pub type HashConstIteratorSourceTextModule =
    __hash_const_iterator<*mut __hash_node<Tagged<SourceTextModule>, Tagged<SourceTextModule>>>;

impl<T: Copy, U: Copy> __hash_const_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __node: ptr::null_mut(), _of: PhantomData } }
}

impl<T: Copy, U: Copy> __hash_const_iterator<*mut __hash_node<T, U>> {
    #[inline]
    pub unsafe fn from___hash_node(__x: __hash_iterator<*mut __hash_node<T, U>>) -> Self {
        Self { __node: __x.__node, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn deref(self) -> *const U {
        rt::check!(!self.__node.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:315: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container const_iterator\n".as_ptr()));
        __hash_node::<T, U>::__get_value(__hash_node_base::__upcast(self.__node))
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        rt::check!(!(*this).__node.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:326: libc++ Hardening assertion __node_ != nullptr failed: Attempted to increment a non-incrementable unordered container const_iterator\n".as_ptr()));
        (*this).__node = (*(*this).__node).__next;
        this
    }

    #[inline]
    pub unsafe fn with_node(__node: *mut __hash_node_base<*mut __hash_node<T, U>>) -> Self {
        Self { __node, _of: PhantomData }
    }
}

impl<T: Copy> __hash_const_iterator<*mut __hash_node<T, T>> {
    #[inline]
    pub unsafe fn arrow(self) -> *const T {
        rt::check!(!self.__node.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:320: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container const_iterator\n".as_ptr()));
        pointer_traits::<*const T>::pointer_to(__hash_node::__get_value(__hash_node_base::__upcast(self.__node)))
    }
}

#[inline]
pub unsafe fn eq_hash_const_iterator<T: Copy, U: Copy>(
    __x: __hash_const_iterator<*mut __hash_node<T, U>>,
    __y: __hash_const_iterator<*mut __hash_node<T, U>>,
) -> bool {
    __x.__node == __y.__node
}

#[inline]
pub unsafe fn ne_hash_const_iterator<T: Copy, U: Copy>(
    __x: __hash_const_iterator<*mut __hash_node<T, U>>,
    __y: __hash_const_iterator<*mut __hash_node<T, U>>,
) -> bool {
    !eq_hash_const_iterator(__x, __y)
}

impl<T: Copy, U: Copy> utility::New<__hash_iterator<*mut __hash_node<T, U>>>
    for __hash_const_iterator<*mut __hash_node<T, U>>
{
    #[inline(always)]
    unsafe fn new(__x: __hash_iterator<*mut __hash_node<T, U>>) -> Self {
        __hash_const_iterator::<*mut __hash_node<T, U>>::from___hash_node(__x)
    }
}

impl<T: Copy, U: Copy> Inc_2 for __hash_const_iterator<*mut __hash_node<T, U>> {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self { __hash_const_iterator::<*mut __hash_node<T, U>>::inc(this) }
}

impl<T: Copy, U: Copy> NeWithValue<*mut __hash_node<T, U>> for __hash_const_iterator<*mut __hash_node<T, U>> {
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
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<*const i8, *const i8>>>>;

#[cfg(feature = "redline")]
pub type BucketListDeallocatorIdentifier = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<*const ast::Identifier, *const ast::Identifier>>>,
>;

#[cfg(feature = "unittests")]
pub type BucketListDeallocatorHeapEntry =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<*const HeapEntry, *const HeapEntry>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorMemoryChunk = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<*const MemoryChunk, *const MemoryChunk>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorZone =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<*const Zone, *const Zone>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorBasicBlockHashNode =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<*const BasicBlock, *const BasicBlock>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorDeoptFrame =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<*const DeoptFrame, *const DeoptFrame>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorVirtualObject = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<*const VirtualObject, *const VirtualObject>>>,
>;

#[cfg(feature = "torque_base")]
pub type BucketListDeallocatorClassType =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<*const ClassType, *const ClassType>>>>;

#[cfg(feature = "torque_base")]
pub type BucketListDeallocatorMacro =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<*const Macro, *const Macro>>>>;

pub type BucketListDeallocatorI32Ptr =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<*mut i32, *mut i32>>>>;

pub type BucketListDeallocatorI32HashNode =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<i32, i32>>>>;

pub type BucketListDeallocatorIsize =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<isize, isize>>>>;

#[cfg(feature = "redline")]
pub type BucketListDeallocatorStatement =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<*mut Statement, *mut Statement>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorBasicBlockHashValueType = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<HashValueTypeNodeBase, PairBasicBlockConstNodeBase>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorBasicBlockHashValueType_2 = __bucket_list_deallocator<
    allocator<
        *mut __hash_node_base<*mut __hash_node<HashValueTypeGeneratorSplitEdge, PairBasicBlockConstGeneratorSplitEdge>>,
    >,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorWasmCodeHashValueType = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<HashValueTypeDebugSideTable, PairWasmCodeConst>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorPageMemoryRegion = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<HashValueTypePageMemoryRegion, PairPageMemoryRegionConst>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorI32HashValueType = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<HashValueTypeI32UnorderedMap, PairI32ConstI32UnorderedMap>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorI32HashValueType_2 = __bucket_list_deallocator<
    allocator<
        *mut __hash_node_base<
            *mut __hash_node<HashValueTypeV8ConsoleMessageStorage, PairI32ConstV8ConsoleMessageStorage>,
        >,
    >,
>;

pub type BucketListDeallocatorI32HashValueType_3 = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<HashValueTypeI32VectorI32, PairI32ConstI32Vector>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorI32HashValueType_4 = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<HashValueTypeSampler, PairI32ConstSampler>>>,
>;

#[cfg(feature = "unittests")]
pub type BucketListDeallocatorStringHashValueType = __bucket_list_deallocator<
    allocator<
        *mut __hash_node_base<
            *mut __hash_node<HashValueTypeCrashKeyStoreEntry, PairStringBasicStringCrashKeyStoreEntry>,
        >,
    >,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorStringHashValueType_2 = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<HashValueTypeFlag, PairStringBasicStringFlag>>>,
>;

#[cfg(feature = "torque_base")]
pub type BucketListDeallocatorStringHashValueType_3 = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>>>,
>;

pub type BucketListDeallocatorU32HashValueType =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<HashValueTypeU32, PairU32ConstU32>>>>;

pub type BucketListDeallocatorU32HashValueType_2 = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<HashValueTypeUsizeU32, PairU32ConstUsize>>>,
>;

pub type BucketListDeallocatorUsizeHashValueType =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<HashValueTypeI8, PairUsizeConstI8>>>>;

pub type BucketListDeallocatorUsizeHashValueType_2 = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<HashValueTypeUsizeUsize, PairUsizeConstUsize>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorBasePage = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<HashValueTypeHeapObject, PairBasePageConst>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorIsolateHashValueType = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<HashValueTypeIsolateInfo, PairIsolateConstIsolateInfo>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorMutablePage = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<HashValueTypeTypedSlots, PairMutablePage>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorSamplingHeapProfilerSample = __bucket_list_deallocator<
    allocator<
        *mut __hash_node_base<
            *mut __hash_node<HashValueTypeSamplingHeapProfilerSample, PairSamplingHeapProfilerSampleConst>,
        >,
    >,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorBytecode = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<HashValueTypeBytecodeSequenceNode, PairBytecodeConst>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorAsyncCompileJob = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<HashValueTypeAsyncCompileJob, PairAsyncCompileJobConst>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorNativeModuleHashValueType = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<HashValueTypeNativeModuleInfo, PairNativeModulePtr>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorNativeModuleHashValueType_2 = __bucket_list_deallocator<
    allocator<
        *mut __hash_node_base<*mut __hash_node<HashValueTypeWeakScriptHandle, PairNativeModuleConstWeakScriptHandle>>,
    >,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorNativeModuleHashValueType_3 = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<HashValueTypeWasmCode, PairNativeModuleConstWasmCode>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorString16HashValueType = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<HashValueTypeValue, PairString16ConstValue>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorString16HashValueType_2 = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<HashValueTypeI32VectorString16, PairString16ConstI32>>>,
>;

pub type BucketListDeallocatorStringHashNode =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<string, string>>>>;

pub type BucketListDeallocatorU32HashNode =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<u32, u32>>>>;

pub type BucketListDeallocatorUsizeHashNode =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<usize, usize>>>>;

#[cfg(feature = "shell")]
pub type BucketListDeallocatorDynamicImportData = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<*mut DynamicImportData, *mut DynamicImportData>>>,
>;

pub type BucketListDeallocatorTraceStateObserver = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<*mut TraceStateObserver, *mut TraceStateObserver>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorAllocationObserver = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<*mut AllocationObserver, *mut AllocationObserver>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorCodeEntry =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>>>;

pub type BucketListDeallocatorInlineCacheState =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<InlineCacheState, InlineCacheState>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorIsolateHashNode =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<*mut Isolate, *mut Isolate>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorHeapObject =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorObject =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<TaggedObject, TaggedObject>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorNodeAllocator =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<*mut Node, *mut Node>>>>;

#[cfg(feature = "unittests")]
pub type BucketListDeallocatorOpIndexAllocator =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<OpIndex, OpIndex>>>>;

#[cfg(feature = "torque_base")]
pub type BucketListDeallocatorBlock =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<*mut cfg::Block, *mut cfg::Block>>>>;

#[cfg(feature = "torque_base")]
pub type BucketListDeallocatorBuiltinPointerType = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<BuiltinPointerType, BuiltinPointerType>>>,
>;

#[cfg(feature = "torque_base")]
pub type BucketListDeallocatorUnionType =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<UnionType, UnionType>>>>;

#[cfg(feature = "unittests")]
pub type BucketListDeallocatorMockJobHandle = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<*mut MockPlatformMockJobHandle, *mut MockPlatformMockJobHandle>>>,
>;

#[cfg(feature = "unittests")]
pub type BucketListDeallocatorMockJobHandle_2 = __bucket_list_deallocator<
    allocator<
        *mut __hash_node_base<
            *mut __hash_node<
                *mut wasm_metrics_unittest::MockPlatformMockJobHandle,
                *mut wasm_metrics_unittest::MockPlatformMockJobHandle,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type BucketListDeallocatorCanonicalTypeIndex = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<CanonicalTypeIndex, CanonicalTypeIndex>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorNativeModuleHashNode =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<*mut NativeModule, *mut NativeModule>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorCanonicalGroup =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<CanonicalGroup, CanonicalGroup>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorCanonicalSingletonGroup = __bucket_list_deallocator<
    allocator<*mut __hash_node_base<*mut __hash_node<CanonicalSingletonGroup, CanonicalSingletonGroup>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorWasmCodeHashNode =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<*mut WasmCode, *mut WasmCode>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorWeakPtr =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<*mut WeakPtr, *mut WeakPtr>>>>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorString16HashNode =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<String16, String16>>>>;

pub type BucketListDeallocatorVoid =
    __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<*mut rt::c_void, *mut rt::c_void>>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BucketListDeallocatorHashNodePtrHashNodeBasePtr<_Alloc> {
    pub __size: usize,
    pub __alloc: _Alloc,
}

#[cfg(feature = "v8")]
pub type BucketListDeallocatorCompilationDependency = BucketListDeallocatorHashNodePtrHashNodeBasePtr<
    ZoneAllocator<*mut __hash_node_base<*mut __hash_node<*const CompilationDependency, *const CompilationDependency>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorOperation = BucketListDeallocatorHashNodePtrHashNodeBasePtr<
    ZoneAllocator<*mut __hash_node_base<*mut __hash_node<*const Operation, *const Operation>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorNodeZoneAllocator = BucketListDeallocatorHashNodePtrHashNodeBasePtr<
    ZoneAllocator<*mut __hash_node_base<*mut __hash_node<*mut Node, *mut Node>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorOpIndexZoneAllocator = BucketListDeallocatorHashNodePtrHashNodeBasePtr<
    ZoneAllocator<*mut __hash_node_base<*mut __hash_node<OpIndex, OpIndex>>>,
>;

#[cfg(feature = "v8")]
pub type BucketListDeallocatorInlinedAllocation = BucketListDeallocatorHashNodePtrHashNodeBasePtr<
    ZoneAllocator<*mut __hash_node_base<*mut __hash_node<*mut InlinedAllocation, *mut InlinedAllocation>>>,
>;

impl<T: Copy, U: Copy> __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<T, U>>>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size: 0, _of: PhantomData } }

    #[inline]
    pub unsafe fn new_move(__x: *mut Self) -> Self {
        Self { __size: __exchange_usize(&raw mut (*__x).__size, 0), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn size_mut(this: *mut Self) -> *mut usize { &raw mut (*this).__size }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size }

    #[inline]
    pub unsafe fn __alloc_mut(this: *mut Self) -> *mut allocator<*mut __hash_node_base<*mut __hash_node<T, U>>> {
        &raw mut (*this).__size as *mut allocator<*mut __hash_node_base<*mut __hash_node<T, U>>>
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base<*mut __hash_node<T, U>>) {
        allocator_traits::deallocate(Self::__alloc_mut(this), __p, *Self::size_mut(this));
    }

    #[inline]
    pub unsafe fn call_2(this: *mut Self, __p: *mut *mut __hash_node_base<*mut __hash_node<T, U>>) {
        allocator_traits::deallocate_allocator(Self::__alloc_mut(this), __p, *Self::size_mut(this));
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<*mut __hash_node_base<*mut __hash_node<T, U>>>>
{
    #[inline]
    pub unsafe fn new(__a: ZoneAllocator<*mut __hash_node_base<*mut __hash_node<T, U>>>, __size: usize) -> Self {
        Self { __size, __alloc: __a }
    }

    #[inline]
    pub unsafe fn new_move(__x: *mut Self) -> Self {
        Self { __size: __exchange_usize(&raw mut (*__x).__size, 0), __alloc: (*__x).__alloc }
    }

    #[inline]
    pub unsafe fn size_mut(this: *mut Self) -> *mut usize { &raw mut (*this).__size }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size }

    #[inline]
    pub unsafe fn __alloc_mut(this: *mut Self) -> *mut ZoneAllocator<*mut __hash_node_base<*mut __hash_node<T, U>>> {
        &raw mut (*this).__alloc
    }
}

impl<T: Copy, U: Copy> New_2 for __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<T, U>>>> {
    #[inline(always)]
    unsafe fn new() -> Self {
        __bucket_list_deallocator::<allocator<*mut __hash_node_base<*mut __hash_node<T, U>>>>::new()
    }
}

impl<T: Copy, U: Copy> NewMoveWithValue
    for __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<T, U>>>>
{
    #[inline(always)]
    unsafe fn new_move(__x: *mut Self) -> Self {
        __bucket_list_deallocator::<allocator<*mut __hash_node_base<*mut __hash_node<T, U>>>>::new_move(__x)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> NewMoveWithValue
    for BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<*mut __hash_node_base<*mut __hash_node<T, U>>>>
{
    #[inline(always)]
    unsafe fn new_move(__x: *mut Self) -> Self {
        BucketListDeallocatorHashNodePtrHashNodeBasePtr::<ZoneAllocator<*mut __hash_node_base<*mut __hash_node<T, U>>>>::new_move(__x)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor<_Alloc> {
    pub __na: *mut _Alloc,
    pub __value_constructed: bool,
}

impl<_Alloc: Copy> __hash_node_destructor<_Alloc> {
    #[inline]
    pub unsafe fn new(__na: *mut _Alloc, __constructed: bool) -> Self {
        Self { __na, __value_constructed: __constructed }
    }
}

impl<T: Copy, U: Copy> __hash_node_destructor<allocator<__hash_node<T, U>>> {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node<T, U>) {
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }

    #[inline]
    pub unsafe fn call_hash_node_2(this: *mut Self, __p: *mut __hash_node<T, U>) {
        if !__p.is_null() {
            allocator_traits::deallocate_allocator((*this).__na, __p, 1);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_hash_node(this: *mut Self, __p: *mut __hash_node<T, U>)
    where
        U: Dtor<(), (), (), 0, 0, 0>,
    {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__hash_node<T, U>>>::destroy::<_, (), (), 0>(
                *(*this).__na,
                __hash_node::__get_value(__p),
            );
            __destroy_at::<__hash_node<T, U>, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }
}

impl<T: Copy, U: Copy>
    __hash_node_destructor<
        allocator<
            __hash_node<
                __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
                pair<T, unique_ptr<U, default_delete<U>>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn call_hash_value_type(
        this: *mut Self,
        __p: *mut __hash_node<
            __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
            pair<T, unique_ptr<U, default_delete<U>>>,
        >,
    ) where
        U: Dtor<(), (), (), 0, 0, 0>,
    {
        if (*this).__value_constructed {
            allocator_traits::destroy_pair_3(*(*this).__na, __hash_node::__get_value(__p));
            __destroy_at::<
                __hash_node<
                    __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
                (),
                (),
                0,
            >(__p);
        }
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }

    #[inline]
    pub unsafe fn call_hash_value_type_4(
        this: *mut Self,
        __p: *mut __hash_node<
            __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
            pair<T, unique_ptr<U, default_delete<U>>>,
        >,
    ) where
        U: Dtor<(), (), (), 0, 0, 0>,
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        if (*this).__value_constructed {
            allocator_traits::destroy_pair_5(*(*this).__na, __hash_node::__get_value(__p));
            __destroy_at::<
                __hash_node<
                    __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
                (),
                (),
                0,
            >(__p);
        }
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }
}

impl<T: Copy> __hash_node_destructor<allocator<__hash_node<__hash_value_type<string, T>, pair<string, T>>>> {
    #[inline]
    pub unsafe fn call_string_ptr(
        this: *mut Self,
        __p: *mut __hash_node<__hash_value_type<string, T>, pair<string, T>>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::destroy_pair_2::<string, T>(*(*this).__na, __hash_node::__get_value(__p));
            __destroy_at::<_, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::deallocate_allocator((*this).__na, __p, 1);
        }
    }
}

impl<T: Copy, U: Copy> __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>> {
    #[inline]
    pub unsafe fn call_hash_value_type_3(this: *mut Self, __p: *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        if (*this).__value_constructed {
            allocator_traits::destroy_pair_2(*(*this).__na, __hash_node::__get_value(__p));
            __destroy_at::<__hash_node<__hash_value_type<T, U>, pair<T, U>>, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }

    #[inline]
    pub unsafe fn call_hash_value_type_2(this: *mut Self, __p: *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>)
    where
        U: Dtor<(), (), (), 0, 0, 0>,
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        if (*this).__value_constructed {
            allocator_traits::destroy_pair(*(*this).__na, __hash_node::__get_value(__p));
            __destroy_at::<__hash_node<__hash_value_type<T, U>, pair<T, U>>, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }
}

impl __hash_node_destructor<allocator<HashNodeStringBasicStringString>> {
    #[inline]
    pub unsafe fn call_string_allocator(this: *mut Self, __p: *mut HashNodeStringBasicStringString) {
        if (*this).__value_constructed {
            allocator_traits::destroy_pair::<string, string>(
                *(*this).__na,
                HashNodeStringBasicStringString::__get_value(__p),
            );
            __destroy_at::<_, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::deallocate_allocator((*this).__na, __p, 1);
        }
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy> __hash_node_destructor<allocator<__hash_node<__hash_value_type<TypeVector, T>, pair<TypeVector, T>>>> {
    #[inline]
    pub unsafe fn call_type_vector(
        this: *mut Self,
        __p: *mut __hash_node<__hash_value_type<TypeVector, T>, pair<TypeVector, T>>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::destroy_type_vector(*(*this).__na, __hash_node::__get_value(__p));
            __destroy_at::<_, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::deallocate_allocator((*this).__na, __p, 1);
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> __hash_node_destructor<allocator<__hash_node<T, T>>> {
    #[inline]
    pub unsafe fn call_hash_node_3(this: *mut Self, __p: *mut __hash_node<T, T>)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__hash_node<T, T>>>::destroy::<T, (), (), 0>(
                *(*this).__na,
                __hash_node::__get_value(__p),
            );
            __destroy_at::<__hash_node<T, T>, (), (), 0>(__p);
        }
        if !__p.is_null() {
            allocator_traits::deallocate_allocator((*this).__na, __p, 1);
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>> {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>) {
        if (*this).__value_constructed {
            __destroy_at::<_, (), (), 0>(__p);
        }
        if !__p.is_null() {}
    }
}

impl<T: Copy, U: Copy> memory::Call<__hash_node<T, U>, ()> for __hash_node_destructor<allocator<__hash_node<T, U>>> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, __p: *mut __hash_node<T, U>) {
        __hash_node_destructor::<allocator<__hash_node<T, U>>>::call(this, __p)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> memory::Call<__hash_node<__hash_value_type<T, U>, pair<T, U>>, ()>
    for __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, __p: *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>) {
        __hash_node_destructor::<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>::call(this, __p)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table<_Tp, _Hash, _Equal, T = _Tp> {
    /// --- Member data begin ---
    pub __bucket_list: UniquePtrArray<
        __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<_Tp, T>>>>,
        *mut __hash_node_base<*mut __hash_node<_Tp, T>>,
    >,
    pub __first_node: __hash_node_base<*mut __hash_node<_Tp, T>>,
    pub __size: usize,
    pub __max_load_factor: f32,
    pub _of: PhantomData<(_Tp, _Hash, _Equal, T)>,
}

pub type HashTableStrStr = __hash_table<*const i8, HashPtr<*const i8>, equal_to<*const i8>>;

#[cfg(feature = "redline")]
pub type HashTableIdentifierIdentifier =
    __hash_table<*const ast::Identifier, HashPtr<*const ast::Identifier>, equal_to<*const ast::Identifier>>;

#[cfg(feature = "unittests")]
pub type HashTableHeapEntry = __hash_table<*const HeapEntry, HashPtr<*const HeapEntry>, equal_to<*const HeapEntry>>;

#[cfg(feature = "v8")]
pub type HashTableZone = __hash_table<*const Zone, HashPtr<*const Zone>, equal_to<*const Zone>>;

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTableZoneAllocator<_Tp, _Hash, _Equal, T> {
    /// --- Member data begin ---
    pub __bucket_list: UniquePtrArray<
        BucketListDeallocatorHashNodePtrHashNodeBasePtr<ZoneAllocator<*mut __hash_node_base<*mut __hash_node<_Tp, T>>>>,
        *mut __hash_node_base<*mut __hash_node<_Tp, T>>,
    >,
    pub __first_node: __hash_node_base<*mut __hash_node<_Tp, T>>,
    pub __node_alloc: ZoneAllocator<__hash_node<_Tp, T>>,
    pub __size: usize,
    pub __max_load_factor: f32,
    pub _of: PhantomData<(_Tp, _Hash, _Equal, T)>,
}

#[cfg(feature = "v8")]
pub type HashTableOperation =
    HashTableZoneAllocator<*const Operation, hash<*const Operation>, equal_to<*const Operation>, *const Operation>;

#[cfg(feature = "v8")]
pub type HashTableBasicBlockBasicBlock =
    __hash_table<*const BasicBlock, HashPtr<*const BasicBlock>, equal_to<*const BasicBlock>>;

#[cfg(feature = "v8")]
pub type HashTableDeoptFrame = __hash_table<*const DeoptFrame, HashPtr<*const DeoptFrame>, equal_to<*const DeoptFrame>>;

#[cfg(feature = "v8")]
pub type HashTableVirtualObjectVirtualObject =
    __hash_table<*const VirtualObject, HashPtr<*const VirtualObject>, equal_to<*const VirtualObject>>;

#[cfg(feature = "torque_base")]
pub type HashTableClassType = __hash_table<*const ClassType, HashPtr<*const ClassType>, equal_to<*const ClassType>>;

#[cfg(feature = "torque_base")]
pub type HashTableMacro = __hash_table<*const Macro, HashPtr<*const Macro>, equal_to<*const Macro>>;

pub type HashTableI32Ptr = __hash_table<*mut i32, HashPtr<*mut i32>, equal_to<*mut i32>>;

pub type HashTableI32I32 = __hash_table<i32, functional::hash<i32>, equal_to<i32>>;

pub type HashTableIsizeIsize = __hash_table<isize, functional::hash<isize>, equal_to<isize>>;

#[cfg(feature = "redline")]
pub type HashTableStatement = __hash_table<*mut Statement, HashPtr<*mut Statement>, equal_to<*mut Statement>>;

#[cfg(feature = "v8")]
pub type HashTableIterationCount = HashTableZoneAllocator<
    __hash_value_type<*const Block, IterationCount>,
    UnorderedMapHasherIterationCount,
    UnorderedMapEqualIterationCount,
    pair<*const Block, IterationCount>,
>;

#[cfg(feature = "v8")]
pub type HashTableLoopInfo = HashTableZoneAllocator<
    __hash_value_type<*const Block, LoopFinderLoopInfo>,
    UnorderedMapHasherLoopInfo,
    UnorderedMapEqualLoopInfo,
    pair<*const Block, LoopFinderLoopInfo>,
>;

#[cfg(feature = "v8")]
pub type HashTableSimd128ReplaceLaneOp = HashTableZoneAllocator<
    __hash_value_type<*const LoadOp, *const Simd128ReplaceLaneOp>,
    UnorderedMapHasherSimd128ReplaceLaneOp,
    UnorderedMapEqualSimd128ReplaceLaneOp,
    pair<*const LoadOp, *const Simd128ReplaceLaneOp>,
>;

#[cfg(feature = "v8")]
pub type HashTableOpIndexSimd128ReplaceLaneOp = HashTableZoneAllocator<
    __hash_value_type<*const Simd128ReplaceLaneOp, OpIndex>,
    UnorderedMapHasherOpIndexSimd128ReplaceLaneOp,
    UnorderedMapEqualOpIndexSimd128ReplaceLaneOp,
    pair<*const Simd128ReplaceLaneOp, OpIndex>,
>;

#[cfg(feature = "v8")]
pub type HashTableBasicBlockBasicBlockHashValueType = __hash_table<
    __hash_value_type<*const BasicBlock, *const BasicBlock>,
    UnorderedMapHasherBasicBlockBasicBlock,
    UnorderedMapEqualBasicBlockBasicBlock,
    pair<*const BasicBlock, *const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type HashTableBlockBasicBlock = HashTableZoneAllocator<
    __hash_value_type<*const BasicBlock, *mut Block>,
    UnorderedMapHasherBlock,
    UnorderedMapEqualBlock,
    pair<*const BasicBlock, *mut Block>,
>;

#[cfg(feature = "v8")]
pub type HashTableI32DeoptFrame = __hash_table<
    __hash_value_type<*const DeoptFrame, i32>,
    UnorderedMapHasherI32DeoptFrame,
    UnorderedMapEqualI32DeoptFrame,
    pair<*const DeoptFrame, i32>,
>;

#[cfg(feature = "v8")]
pub type HashTableBasicBlockNodeBase = __hash_table<
    __hash_value_type<*const NodeBase, *const BasicBlock>,
    UnorderedMapHasherBasicBlockNodeBase,
    UnorderedMapEqualBasicBlockNodeBase,
    pair<*const NodeBase, *const BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type HashTableOpIndexNodeBase = HashTableZoneAllocator<
    __hash_value_type<*const NodeBase, OpIndex>,
    UnorderedMapHasherOpIndexNodeBase,
    UnorderedMapEqualOpIndexNodeBase,
    pair<*const NodeBase, OpIndex>,
>;

#[cfg(feature = "v8")]
pub type HashTableI32VirtualObject = __hash_table<
    __hash_value_type<*const VirtualObject, i32>,
    UnorderedMapHasherI32VirtualObject,
    UnorderedMapEqualI32VirtualObject,
    pair<*const VirtualObject, i32>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableInstanceTypeTree = __hash_table<
    __hash_value_type<*const ClassType, *mut InstanceTypeTree>,
    UnorderedMapHasherInstanceTypeTree,
    UnorderedMapEqualInstanceTypeTree,
    pair<*const ClassType, *mut InstanceTypeTree>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableUsizeDeclarable = __hash_table<
    __hash_value_type<*const Declarable, usize>,
    UnorderedMapHasherUsizeDeclarable,
    UnorderedMapEqualUsizeDeclarable,
    pair<*const Declarable, usize>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableIdentifierExpression = __hash_table<
    __hash_value_type<*const Expression, *const Identifier>,
    UnorderedMapHasherIdentifier,
    UnorderedMapEqualIdentifier,
    pair<*const Expression, *const Identifier>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableSourcePosition = __hash_table<
    __hash_value_type<*const Field, SetSourcePosition>,
    UnorderedMapHasherSourcePosition,
    UnorderedMapEqualSourcePosition,
    pair<*const Field, SetSourcePosition>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableUsizeField = __hash_table<
    __hash_value_type<*const Field, usize>,
    UnorderedMapHasherUsizeField,
    UnorderedMapEqualUsizeField,
    pair<*const Field, usize>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableUsizeValue = __hash_table<
    __hash_value_type<*const Value, usize>,
    UnorderedMapHasherUsizeValue,
    UnorderedMapEqualUsizeValue,
    pair<*const Value, usize>,
>;

#[cfg(feature = "v8")]
pub type HashTableU8 = __hash_table<
    __hash_value_type<*const WasmCode, UniqueArray<u8>>,
    UnorderedMapHasherU8,
    UnorderedMapEqualU8,
    pair<*const WasmCode, UniqueArray<u8>>,
>;

pub type HashTableVoidPtr = __hash_table<
    __hash_value_type<*const rt::c_void, *mut *const rt::c_void>,
    UnorderedMapHasherVoidPtr,
    UnorderedMapEqualVoidPtr,
    pair<*const rt::c_void, *mut *const rt::c_void>,
>;

#[cfg(feature = "v8")]
pub type HashTableBackingStore = __hash_table<
    __hash_value_type<*const rt::c_void, weak_ptr<BackingStore>>,
    UnorderedMapHasherBackingStore,
    UnorderedMapEqualBackingStore,
    pair<*const rt::c_void, weak_ptr<BackingStore>>,
>;

pub type HashTableUsizeVoid = __hash_table<
    __hash_value_type<*const rt::c_void, usize>,
    UnorderedMapHasherUsizeVoid,
    UnorderedMapEqualUsizeVoid,
    pair<*const rt::c_void, usize>,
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
    __hash_value_type<i32, SetI32Allocator>,
    UnorderedMapHasherBuiltin,
    UnorderedMapEqualBuiltin,
    pair<i32, SetI32Allocator>,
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
    __hash_value_type<i32, Handle<ScopeInfo>>,
    UnorderedMapHasherScopeInfoHandle,
    UnorderedMapEqualScopeInfoHandle,
    pair<i32, Handle<ScopeInfo>>,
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
    __hash_value_type<i32, *mut ScheduleGraphNode>,
    UnorderedMapHasherScheduleGraphNode,
    UnorderedMapEqualScheduleGraphNode,
    pair<i32, *mut ScheduleGraphNode>,
>;

#[cfg(feature = "v8")]
pub type HashTableNodeI32ZoneAllocator = HashTableZoneAllocator<
    __hash_value_type<i32, *mut Node>,
    UnorderedMapHasherNodeI32,
    UnorderedMapEqualNodeI32,
    pair<i32, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type HashTableValueNode = HashTableZoneAllocator<
    __hash_value_type<i32, SnapshotTableKey<*const ValueNode, NoKeyData>>,
    UnorderedMapHasherValueNode,
    UnorderedMapEqualValueNode,
    pair<i32, SnapshotTableKey<*const ValueNode, NoKeyData>>,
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
    __hash_value_type<isize, *mut Node>,
    UnorderedMapHasherNodeIsize,
    UnorderedMapEqualNodeIsize,
    pair<isize, *mut Node>,
>;

#[cfg(feature = "v8")]
pub type HashTableNodeI32Pair = HashTableZoneAllocator<
    __hash_value_type<pair<i32, i8>, *mut Node>,
    UnorderedMapHasherI8I32,
    UnorderedMapEqualI8I32,
    pair<pair<i32, i8>, *mut Node>,
>;

pub type HashTableI32I32Pair = __hash_table<
    __hash_value_type<pair<i32, i32>, i32>,
    UnorderedMapHasherI32I32Pair,
    UnorderedMapEqualI32I32Pair,
    pair<pair<i32, i32>, i32>,
>;

#[cfg(feature = "v8")]
pub type HashTableNodeIsizePair = HashTableZoneAllocator<
    __hash_value_type<pair<isize, i8>, *mut Node>,
    UnorderedMapHasherI8Isize,
    UnorderedMapEqualI8Isize,
    pair<pair<isize, i8>, *mut Node>,
>;

#[cfg(feature = "cctest")]
pub type HashTableCcTest = __hash_table<
    __hash_value_type<string, *mut CcTest>,
    UnorderedMapHasherI8CharTraitsCcTest,
    UnorderedMapEqualI8CharTraitsCcTest,
    pair<string, *mut CcTest>,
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
    __hash_value_type<string, optional<*mut Binding<LocalLabel>>>,
    UnorderedMapHasherI8CharTraitsLocalLabel,
    UnorderedMapEqualI8CharTraitsLocalLabel,
    pair<string, optional<*mut Binding<LocalLabel>>>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableLocalValue = __hash_table<
    __hash_value_type<string, optional<*mut Binding<LocalValue>>>,
    UnorderedMapHasherI8CharTraitsLocalValue,
    UnorderedMapEqualI8CharTraitsLocalValue,
    pair<string, optional<*mut Binding<LocalValue>>>,
>;

pub type HashTableStringBasicStringString = __hash_table<
    __hash_value_type<string, string>,
    UnorderedMapHasherI8CharTraitsString,
    UnorderedMapEqualI8CharTraitsString,
    pair<string, string>,
>;

#[cfg(feature = "testing")]
pub type HashTableTestSuite = __hash_table<
    __hash_value_type<string, *mut TestSuite>,
    UnorderedMapHasherI8CharTraitsTestSuite,
    UnorderedMapEqualI8CharTraitsTestSuite,
    pair<string, *mut TestSuite>,
>;

pub type HashTableUsizeString = __hash_table<
    __hash_value_type<string, usize>,
    UnorderedMapHasherI8CharTraitsUsize,
    UnorderedMapEqualI8CharTraitsUsize,
    pair<string, usize>,
>;

#[cfg(feature = "shell")]
pub type HashTableCounter = __hash_table<
    __hash_value_type<string, *mut Counter>,
    UnorderedMapHasherI8CharTraitsCounter,
    UnorderedMapEqualI8CharTraitsCounter,
    pair<string, *mut Counter>,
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
    __hash_value_type<TupleValueNode, *mut maglev_ir::Node>,
    UnorderedMapHasherI32ValueNode,
    UnorderedMapEqualI32ValueNode,
    pair<TupleValueNode, *mut maglev_ir::Node>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableType = __hash_table<
    __hash_value_type<TypeVector, *const Type>,
    UnorderedMapHasherTypeType,
    UnorderedMapEqualTypeType,
    pair<TypeVector, *const Type>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableCallable = __hash_table<
    __hash_value_type<TypeVector, *mut Callable>,
    UnorderedMapHasherTypeCallable,
    UnorderedMapEqualTypeCallable,
    pair<TypeVector, *mut Callable>,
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
    __hash_value_type<u32, *mut usize>,
    UnorderedMapHasherUsizePtr,
    UnorderedMapEqualUsizePtr,
    pair<u32, *mut usize>,
>;

pub type HashTableBranchHint = __hash_table<
    __hash_value_type<u32, BranchHint>,
    UnorderedMapHasherBranchHint,
    UnorderedMapEqualBranchHint,
    pair<u32, BranchHint>,
>;

#[cfg(feature = "v8")]
pub type HashTableFixedUInt16Array = HashTableZoneAllocator<
    __hash_value_type<u32, Handle<FixedUInt16Array>>,
    UnorderedMapHasherFixedUInt16Array,
    UnorderedMapEqualFixedUInt16Array,
    pair<u32, Handle<FixedUInt16Array>>,
>;

#[cfg(feature = "v8")]
pub type HashTableCharacterRange = HashTableZoneAllocator<
    __hash_value_type<u32, *mut ZoneList<CharacterRange>>,
    UnorderedMapHasherCharacterRange,
    UnorderedMapEqualCharacterRange,
    pair<u32, *mut ZoneList<CharacterRange>>,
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
    __hash_value_type<u32, *mut escape_analysis::VirtualObject>,
    UnorderedMapHasherVirtualObjectU32,
    UnorderedMapEqualVirtualObjectU32,
    pair<u32, *mut escape_analysis::VirtualObject>,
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

pub type HashTableStrUsize = __hash_table<
    __hash_value_type<usize, *const u8>,
    UnorderedMapHasherStr,
    UnorderedMapEqualStr,
    pair<usize, *const u8>,
>;

pub type HashTableU16 = __hash_table<
    __hash_value_type<usize, *const u16>,
    UnorderedMapHasherU16,
    UnorderedMapEqualU16,
    pair<usize, *const u16>,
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
    __hash_value_type<usize, *mut Cancelable>,
    UnorderedMapHasherCancelable,
    UnorderedMapEqualCancelable,
    pair<usize, *mut Cancelable>,
>;

pub type HashTableVoidUsize = __hash_table<
    __hash_value_type<usize, *mut rt::c_void>,
    UnorderedMapHasherVoidUsize,
    UnorderedMapEqualVoidUsize,
    pair<usize, *mut rt::c_void>,
>;

#[cfg(feature = "shell")]
pub type HashTableDelayedTaskRunner = __hash_table<
    __hash_value_type<*mut TaskRunner, weak_ptr<DelayedTaskRunner>>,
    UnorderedMapHasherDelayedTaskRunner,
    UnorderedMapEqualDelayedTaskRunner,
    pair<*mut TaskRunner, weak_ptr<DelayedTaskRunner>>,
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
    __hash_value_type<ThreadId, *mut PerIsolateThreadData>,
    UnorderedMapHasherPerIsolateThreadData,
    UnorderedMapEqualPerIsolateThreadData,
    pair<ThreadId, *mut PerIsolateThreadData>,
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
    __hash_value_type<Builtin, *mut Cluster>,
    UnorderedMapHasherCluster,
    UnorderedMapEqualCluster,
    pair<Builtin, *mut Cluster>,
>;

#[cfg(feature = "v8")]
pub type HashTableProfileNode = __hash_table<
    __hash_value_type<CodeEntryAndPosition, *mut ProfileNode>,
    UnorderedMapHasherProfileNode,
    UnorderedMapEqualProfileNode,
    pair<CodeEntryAndPosition, *mut ProfileNode>,
>;

#[cfg(feature = "v8")]
pub type HashTableUsizeHeapObject = __hash_table<
    __hash_value_type<Handle<HeapObject>, usize>,
    UnorderedMapHasherHeapObjectHandle,
    UnorderedMapEqualHeapObjectHandle,
    pair<Handle<HeapObject>, usize>,
>;

#[cfg(feature = "v8")]
pub type HashTableUnorderedStringSet = HashTableZoneAllocator<
    __hash_value_type<Handle<Module>, *mut UnorderedStringSet>,
    UnorderedMapHasherModuleHandle,
    UnorderedMapEqualModuleHandle,
    pair<Handle<Module>, *mut UnorderedStringSet>,
>;

#[cfg(feature = "v8")]
pub type HashTableObjectString = HashTableZoneAllocator<
    __hash_value_type<Handle<String>, Handle<Object>>,
    UnorderedMapHasherString,
    UnorderedMapEqualString,
    pair<Handle<String>, Handle<Object>>,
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
    __hash_value_type<*mut Isolate, *mut CpuProfiler>,
    UnorderedMapHasherCpuProfiler,
    UnorderedMapEqualCpuProfiler,
    pair<*mut Isolate, *mut CpuProfiler>,
>;

#[cfg(feature = "v8")]
pub type HashTableWasmGCForegroundTask = __hash_table<
    __hash_value_type<*mut Isolate, *mut WasmGCForegroundTask>,
    UnorderedMapHasherWasmGCForegroundTask,
    UnorderedMapEqualWasmGCForegroundTask,
    pair<*mut Isolate, *mut WasmGCForegroundTask>,
>;

#[cfg(feature = "v8")]
pub type HashTablePerIsolateDebugData = __hash_table<
    __hash_value_type<*mut Isolate, PerIsolateDebugData>,
    UnorderedMapHasherPerIsolateDebugData,
    UnorderedMapEqualPerIsolateDebugData,
    pair<*mut Isolate, PerIsolateDebugData>,
>;

#[cfg(feature = "v8")]
pub type HashTableUsizePair = __hash_table<
    __hash_value_type<*mut MemoryChunk, VectorUsizePairUsize>,
    UnorderedMapHasherUsizePair,
    UnorderedMapEqualUsizePair,
    pair<*mut MemoryChunk, VectorUsizePairUsize>,
>;

#[cfg(feature = "v8")]
pub type HashTableIsizeMutablePage = __hash_table<
    __hash_value_type<*mut MutablePage, isize>,
    UnorderedMapHasherIsize,
    UnorderedMapEqualIsize,
    pair<*mut MutablePage, isize>,
>;

#[cfg(feature = "v8")]
pub type HashTableI32Scope = __hash_table<
    __hash_value_type<*mut Scope, i32>,
    UnorderedMapHasherI32Scope,
    UnorderedMapEqualI32Scope,
    pair<*mut Scope, i32>,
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
    __hash_value_type<TaggedHeapObject, *const i8>,
    UnorderedMapHasherHeapObjectTaggedStr,
    UnorderedMapEqualHeapObjectTaggedStr,
    pair<TaggedHeapObject, *const i8>,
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
    __hash_value_type<FeedbackSource, *const ProcessedFeedback>,
    UnorderedMapHasherProcessedFeedback,
    UnorderedMapEqualProcessedFeedback,
    pair<FeedbackSource, *const ProcessedFeedback>,
>;

#[cfg(feature = "v8")]
pub type HashTableCachedStateValues = HashTableZoneAllocator<
    __hash_value_type<FrameStateInput, *mut CachedStateValues>,
    UnorderedMapHasherCachedStateValues,
    UnorderedMapEqualCachedStateValues,
    pair<FrameStateInput, *mut CachedStateValues>,
>;

#[cfg(feature = "v8")]
pub type HashTableBoolNode = HashTableZoneAllocator<
    __hash_value_type<*mut Node, bool>,
    UnorderedMapHasherBool,
    UnorderedMapEqualBool,
    pair<*mut Node, bool>,
>;

#[cfg(feature = "v8")]
pub type HashTableI32Node = HashTableZoneAllocator<
    __hash_value_type<*mut Node, i32>,
    UnorderedMapHasherI32Node,
    UnorderedMapEqualI32Node,
    pair<*mut Node, i32>,
>;

#[cfg(feature = "v8")]
pub type HashTableNodeVector = HashTableZoneAllocator<
    __hash_value_type<*mut Node, NodeVector>,
    UnorderedMapHasherNodeVector,
    UnorderedMapEqualNodeVector,
    pair<*mut Node, NodeVector>,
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
    __hash_value_type<OpIndex, ZoneVector<*mut PackNode>>,
    UnorderedMapHasherPackNodeZoneVector,
    UnorderedMapEqualPackNodeZoneVector,
    pair<OpIndex, ZoneVector<*mut PackNode>>,
>;

#[cfg(feature = "v8")]
pub type HashTableShufflePackNode = HashTableZoneAllocator<
    __hash_value_type<OpIndex, ZoneVector<*mut ShufflePackNode>>,
    UnorderedMapHasherShufflePackNode,
    UnorderedMapEqualShufflePackNode,
    pair<OpIndex, ZoneVector<*mut ShufflePackNode>>,
>;

#[cfg(feature = "v8")]
pub type HashTablePackNode = HashTableZoneAllocator<
    __hash_value_type<OpIndex, *mut PackNode>,
    UnorderedMapHasherPackNode,
    UnorderedMapEqualPackNode,
    pair<OpIndex, *mut PackNode>,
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
    __hash_value_type<*mut InlinedAllocation, *mut ZoneUnorderedSetInlinedAllocation>,
    UnorderedMapHasherInlinedAllocation,
    UnorderedMapEqualInlinedAllocation,
    pair<*mut InlinedAllocation, *mut ZoneUnorderedSetInlinedAllocation>,
>;

#[cfg(feature = "v8")]
pub type HashTableVirtualObjectValueNode = __hash_table<
    __hash_value_type<*mut ValueNode, *mut VirtualObject>,
    UnorderedMapHasherVirtualObjectValueNode,
    UnorderedMapEqualVirtualObjectValueNode,
    pair<*mut ValueNode, *mut VirtualObject>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableUsizeCallable = __hash_table<
    __hash_value_type<*mut Callable, usize>,
    UnorderedMapHasherUsizeCallable,
    UnorderedMapEqualUsizeCallable,
    pair<*mut Callable, usize>,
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
    __hash_value_type<*mut NativeModule, CodeToLogPerModule>,
    UnorderedMapHasherCodeToLogPerModule,
    UnorderedMapEqualCodeToLogPerModule,
    pair<*mut NativeModule, CodeToLogPerModule>,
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
    __hash_value_type<String16, *mut PropertyPreview>,
    UnorderedMapHasherPropertyPreview,
    UnorderedMapEqualPropertyPreview,
    pair<String16, *mut PropertyPreview>,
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
    __hash_value_type<*mut V8DebuggerAgentImpl, i32>,
    UnorderedMapHasherI32V8DebuggerAgentImpl,
    UnorderedMapEqualI32V8DebuggerAgentImpl,
    pair<*mut V8DebuggerAgentImpl, i32>,
>;

#[cfg(feature = "v8")]
pub type HashTableI32V8RuntimeAgentImpl = __hash_table<
    __hash_value_type<*mut V8RuntimeAgentImpl, i32>,
    UnorderedMapHasherI32V8RuntimeAgentImpl,
    UnorderedMapEqualI32V8RuntimeAgentImpl,
    pair<*mut V8RuntimeAgentImpl, i32>,
>;

#[cfg(feature = "v8")]
pub type HashTableAsyncStackTraceVoid = __hash_table<
    __hash_value_type<*mut rt::c_void, weak_ptr<AsyncStackTrace>>,
    UnorderedMapHasherAsyncStackTraceVoid,
    UnorderedMapEqualAsyncStackTraceVoid,
    pair<*mut rt::c_void, weak_ptr<AsyncStackTrace>>,
>;

pub type HashTableUsizeVoid_2 = __hash_table<
    __hash_value_type<*mut rt::c_void, usize>,
    UnorderedMapHasherUsizeVoid_2,
    UnorderedMapEqualUsizeVoid_2,
    pair<*mut rt::c_void, usize>,
>;

#[cfg(feature = "v8")]
pub type HashTableSerializerReference = __hash_table<
    __hash_value_type<*mut rt::c_void, SerializerReference>,
    UnorderedMapHasherSerializerReference,
    UnorderedMapEqualSerializerReference,
    pair<*mut rt::c_void, SerializerReference>,
>;

pub type HashTableVoidVoidHashValueType = __hash_table<
    __hash_value_type<*mut rt::c_void, *mut rt::c_void>,
    UnorderedMapHasherVoidVoid,
    UnorderedMapEqualVoidVoid,
    pair<*mut rt::c_void, *mut rt::c_void>,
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
    *mut vector<*mut Statement, allocator<*mut Statement>>,
    HashPtr<*mut vector<*mut Statement, allocator<*mut Statement>>>,
    equal_to<*mut vector<*mut Statement, allocator<*mut Statement>>>,
>;

pub type HashTableU32 = __hash_table<u32, functional::hash<u32>, equal_to<u32>>;

pub type HashTableUsizeUsize = __hash_table<usize, functional::hash<usize>, equal_to<usize>>;

#[cfg(feature = "shell")]
pub type HashTableDynamicImportData =
    __hash_table<*mut DynamicImportData, HashPtr<*mut DynamicImportData>, equal_to<*mut DynamicImportData>>;

pub type HashTableTraceStateObserver =
    __hash_table<*mut TraceStateObserver, HashPtr<*mut TraceStateObserver>, equal_to<*mut TraceStateObserver>>;

#[cfg(feature = "v8")]
pub type HashTableAllocationObserver =
    __hash_table<*mut AllocationObserver, HashPtr<*mut AllocationObserver>, equal_to<*mut AllocationObserver>>;

#[cfg(feature = "v8")]
pub type HashTableHeapObjectHandle =
    __hash_table<Handle<HeapObject>, HandleHash<HeapObject>, HandleEqualTo<HeapObject>>;

#[cfg(feature = "v8")]
pub type HashTableModule = HashTableZoneAllocator<Handle<Module>, ModuleHandleHash, ModuleHandleEqual, Handle<Module>>;

#[cfg(feature = "v8")]
pub type HashTableStringHandleHash =
    HashTableZoneAllocator<Handle<String>, HandleHash<String>, HandleEqualTo<String>, Handle<String>>;

#[cfg(feature = "v8")]
pub type HashTableStringStringHandleHash =
    HashTableZoneAllocator<Handle<String>, StringHandleHash, StringHandleEqual, Handle<String>>;

pub type HashTableInlineCacheState =
    __hash_table<InlineCacheState, functional::hash<InlineCacheState>, equal_to<InlineCacheState>>;

#[cfg(feature = "v8")]
pub type HashTableIsolate = __hash_table<*mut Isolate, HashPtr<*mut Isolate>, equal_to<*mut Isolate>>;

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
pub type HashTableNodeNodeAllocator = __hash_table<*mut Node, HashPtr<*mut Node>, equal_to<*mut Node>>;

#[cfg(feature = "v8")]
pub type HashTableNodeNodeZoneAllocator =
    HashTableZoneAllocator<*mut Node, hash<*mut Node>, equal_to<*mut Node>, *mut Node>;

#[cfg(feature = "unittests")]
pub type HashTableOpIndexOpIndexAllocator = __hash_table<OpIndex, hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type HashTableOpIndexOpIndexZoneAllocator =
    HashTableZoneAllocator<OpIndex, hash<OpIndex>, equal_to<OpIndex>, OpIndex>;

#[cfg(feature = "v8")]
pub type HashTableInlinedAllocation = HashTableZoneAllocator<
    *mut InlinedAllocation,
    hash<*mut InlinedAllocation>,
    equal_to<*mut InlinedAllocation>,
    *mut InlinedAllocation,
>;

#[cfg(feature = "torque_base")]
pub type HashTableBlockBlock = __hash_table<*mut cfg::Block, HashPtr<*mut cfg::Block>, equal_to<*mut cfg::Block>>;

#[cfg(feature = "torque_base")]
pub type HashTableBuiltinPointerType =
    __hash_table<BuiltinPointerType, hash<BuiltinPointerType>, equal_to<BuiltinPointerType>>;

#[cfg(feature = "torque_base")]
pub type HashTableUnionType = __hash_table<UnionType, hash<UnionType>, equal_to<UnionType>>;

#[cfg(feature = "unittests")]
pub type HashTableMockJobHandle_2 = __hash_table<
    *mut MockPlatformMockJobHandle,
    HashPtr<*mut MockPlatformMockJobHandle>,
    equal_to<*mut MockPlatformMockJobHandle>,
>;

#[cfg(feature = "unittests")]
pub type HashTableMockJobHandle = __hash_table<
    *mut wasm_metrics_unittest::MockPlatformMockJobHandle,
    HashPtr<*mut wasm_metrics_unittest::MockPlatformMockJobHandle>,
    equal_to<*mut wasm_metrics_unittest::MockPlatformMockJobHandle>,
>;

#[cfg(feature = "unittests")]
pub type HashTableCanonicalTypeIndex =
    __hash_table<CanonicalTypeIndex, hash<CanonicalTypeIndex>, equal_to<CanonicalTypeIndex>>;

#[cfg(feature = "v8")]
pub type HashTableNativeModule =
    __hash_table<*mut NativeModule, HashPtr<*mut NativeModule>, equal_to<*mut NativeModule>>;

#[cfg(feature = "v8")]
pub type HashTableCanonicalGroup = __hash_table<CanonicalGroup, hash<CanonicalGroup>, equal_to<CanonicalGroup>>;

#[cfg(feature = "v8")]
pub type HashTableCanonicalSingletonGroup =
    __hash_table<CanonicalSingletonGroup, hash<CanonicalSingletonGroup>, equal_to<CanonicalSingletonGroup>>;

#[cfg(feature = "v8")]
pub type HashTableWasmCode = __hash_table<*mut WasmCode, HashPtr<*mut WasmCode>, equal_to<*mut WasmCode>>;

#[cfg(feature = "v8")]
pub type HashTableWeakPtr = __hash_table<*mut WeakPtr, HashPtr<*mut WeakPtr>, equal_to<*mut WeakPtr>>;

pub type HashTableVoidVoid = __hash_table<*mut rt::c_void, HashPtr<*mut rt::c_void>, equal_to<*mut rt::c_void>>;

impl<_Tp: Copy, _Hash: Copy, _Equal: Copy, T: Copy> __hash_table<_Tp, _Hash, _Equal, T> {
    // --- Member data end ---

    #[inline]
    pub unsafe fn size_mut(this: *mut Self) -> *mut usize { &raw mut (*this).__size }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __copy_construct_with_own_iter(
        this: *mut Self,
        mut __other_iter: *mut __hash_node_base<*mut __hash_node<_Tp, T>>,
        mut __own_iter: *mut __hash_node_base<*mut __hash_node<_Tp, T>>,
        mut __current_chash: usize,
    ) where
        unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>: rt::Destroy,
    {
        let bucket_count = Self::bucket_count(this);
        while !__other_iter.is_null() {
            {
                rt::scoped!(
                    unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>,
                    new_node = Self::__construct_node_hash(
                        this,
                        __hash_node_base::__hash(__other_iter),
                        *__hash_node::__get_value(__hash_node_base::__upcast(__other_iter))
                    )
                );
                let new_chash = __constrain_hash_2(
                    __hash_node_base::__hash(
                        unique_ptr_2::arrow(&raw const new_node) as *const __hash_node_base<*mut __hash_node<_Tp, T>>
                    ),
                    bucket_count,
                );
                if new_chash != __current_chash {
                    *UniquePtrArray::index(&raw const (*this).__bucket_list, new_chash) = __own_iter;
                    __current_chash = new_chash;
                }
                (*__own_iter).__next =
                    unique_ptr_2::release(&raw mut new_node) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>;
                __own_iter = (*__own_iter).__next;
            }
            __other_iter = (*__other_iter).__next;
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __copy_construct(this: *mut Self, mut __other_iter: *mut __hash_node_base<*mut __hash_node<_Tp, T>>)
    where
        unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>: rt::Destroy,
    {
        let mut own_iter = __hash_node_base::__ptr(&raw mut (*this).__first_node);
        // If copying a node throws, the nodes that have already been constructed and linked into the
        // list have to be deallocated. When this is called from the copy constructor the enclosing
        // __hash_table is not fully constructed yet, so its destructor would not run to release them.
        // This is also reached from operator= when assigning into an empty table; there the table
        // stays alive, so we must leave it in a valid empty state: besides releasing the nodes we
        // clear the bucket pointers, which were made to point into the now-deallocated node list.
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                CopyConstructClosure<_Tp, _Hash, _Equal, allocator<T>, __hash_table<_Tp, _Hash, _Equal, T>>,
            >,
        >();
        __make_exception_guard(
            &raw mut guard,
            CopyConstructClosure::<_Tp, _Hash, _Equal, allocator<T>, __hash_table<_Tp, _Hash, _Equal, T>> {
                this_: this,
                _of: PhantomData,
            },
        );
        {
            rt::scoped!(
                unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>,
                new_node = Self::__construct_node_hash(
                    this,
                    __hash_node_base::__hash(__other_iter),
                    *__hash_node::__get_value(__hash_node_base::__upcast(__other_iter))
                )
            );
            (*own_iter).__next =
                unique_ptr_2::release(&raw mut new_node) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>;
        }
        let current_chash = __constrain_hash_2(__hash_node_base::__hash((*own_iter).__next), Self::bucket_count(this));
        *UniquePtrArray::index(&raw const (*this).__bucket_list, current_chash) = own_iter;
        __other_iter = (*__other_iter).__next;
        own_iter = (*own_iter).__next;
        Self::__copy_construct_with_own_iter(this, __other_iter, own_iter, current_chash);
        __exception_guard_noexceptions::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size }

    #[inline]
    pub unsafe fn hash_function_mut(this: *mut Self) -> *mut _Hash { &raw mut (*this).__bucket_list as *mut _Hash }

    #[inline]
    pub unsafe fn hash_function(this: *const Self) -> *const _Hash { &raw const (*this).__bucket_list as *const _Hash }

    #[inline]
    pub unsafe fn max_load_factor_mut(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor }

    #[inline]
    pub unsafe fn max_load_factor(this: *const Self) -> f32 { (*this).__max_load_factor }

    #[inline]
    pub unsafe fn key_eq_mut(this: *mut Self) -> *mut _Equal { &raw mut (*this).__bucket_list as *mut _Equal }

    #[inline]
    pub unsafe fn key_eq(this: *const Self) -> *const _Equal { &raw const (*this).__bucket_list as *const _Equal }

    #[inline]
    pub unsafe fn __node_alloc_mut(this: *mut Self) -> *mut allocator<__hash_node<_Tp, T>> {
        &raw mut (*this).__bucket_list as *mut allocator<__hash_node<_Tp, T>>
    }

    #[inline]
    pub unsafe fn __emplace_unique_5<_Args0: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __args: U,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, T>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImplEmplaceUniqueClosureClosure<
                _Tp,
                _Hash,
                _Equal,
                allocator<T>,
                _Args0,
                Self,
                T,
                T,
                U,
                V,
                pair<__hash_iterator<*mut __hash_node<_Tp, T>>, bool>,
                HashTableEmplaceUniqueClosure<_Tp, _Hash, _Equal, allocator<T>, _Args0, Self>,
            >,
        *mut __hash_node<_Tp, T>:
            ConstructAt<allocator<__hash_node<_Tp, T>>, T, *mut allocator<__hash_node<_Tp, T>>, _Args0>,
        _Hash: hashing::Call<T, ()>,
        _Equal: small_map::Call<T, T>,
    {
        __try_key_extraction_emplace_unique_closure::<
            V,
            _Args0,
            _Tp,
            _Hash,
            _Equal,
            allocator<T>,
            __hash_table<_Tp, _Hash, _Equal, T>,
            T,
            T,
            U,
        >(
            HashTableEmplaceUniqueClosure::<
                _Tp,
                _Hash,
                _Equal,
                allocator<T>,
                _Args0,
                __hash_table<_Tp, _Hash, _Equal, T>,
            > {
                this_: this,
                _of: PhantomData,
            },
            move |__args2: T| -> pair<__hash_iterator<*mut __hash_node<_Tp, T>>, bool> {
                rt::scoped!(
                    unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>,
                    h = Self::__construct_node::<_Args0, T>(this, __args2)
                );
                let r = Self::__node_insert_unique_hash_node(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique<_Args0: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __args: U,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, T>>, bool>
    where
        __priority_tag_1: TryKeyExtractionImplEmplaceUniqueClosure<
                HashTableEmplaceUniqueClosure<_Tp, _Hash, _Equal, allocator<T>, _Args0, Self>,
                HashTableEmplaceUniqueClosureAllocator<_Tp, _Hash, _Equal, _Args0, T>,
                U,
                __hash_iterator<*mut __hash_node<_Tp, T>>,
                V,
                pair<__hash_iterator<*mut __hash_node<_Tp, T>>, bool>,
                _Args0,
                (),
            >,
    {
        __try_key_extraction_emplace_unique_closure_emplace_unique_closure::<
            V,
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
            U,
            __hash_iterator<*mut __hash_node<_Tp, T>>,
            (),
        >(
            HashTableEmplaceUniqueClosure::<
                _Tp,
                _Hash,
                _Equal,
                allocator<T>,
                _Args0,
                __hash_table<_Tp, _Hash, _Equal, T>,
            > {
                this_: this,
                _of: PhantomData,
            },
            HashTableEmplaceUniqueClosureAllocator::<_Tp, _Hash, _Equal, _Args0, T> { this_: this, _of: PhantomData },
            __args,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_4<_Args0: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        __args: U,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, T>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>: rt::Destroy,
        HashTableEmplaceUniqueClosure<_Tp, _Hash, _Equal, allocator<T>, _Args0, Self>: TryKeyExtraction<U, _Tp, T, V>,
        *mut __hash_node<_Tp, T>:
            ConstructAt<allocator<__hash_node<_Tp, T>>, U, *mut allocator<__hash_node<_Tp, T>>, _Args0>,
        _Hash: hashing::Call<*const T, ()>,
        _Equal: small_map::Call<*const T, *const T>,
    {
        <HashTableEmplaceUniqueClosure<_Tp, _Hash, _Equal, allocator<T>, _Args0, Self> as TryKeyExtraction<
            U,
            _Tp,
            T,
            V,
        >>::__try_key_extraction(
            HashTableEmplaceUniqueClosure::<
                _Tp,
                _Hash,
                _Equal,
                allocator<T>,
                _Args0,
                __hash_table<_Tp, _Hash, _Equal, T>,
            > {
                this_: this,
                _of: PhantomData,
            },
            move |__args2: U| -> pair<__hash_iterator<*mut __hash_node<_Tp, T>>, bool> {
                rt::scoped!(
                    unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>,
                    h = Self::__construct_node_4::<_Args0, U>(this, __args2)
                );
                let r = Self::__node_insert_unique(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash::<true>(this, __n); }

    #[inline]
    pub unsafe fn __rehash_unique_2(this: *mut Self, __n: usize) { Self::__rehash_2(this, __n); }

    #[inline]
    pub unsafe fn __reserve_unique(this: *mut Self, __n: usize) {
        Self::__rehash_unique(this, rt::f32_to_usize(ceil_2(__n as f32 / *Self::max_load_factor_mut(this))));
    }

    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator::<allocator<*mut __hash_node_base<*mut __hash_node<_Tp, T>>>>::size(
            UniquePtrArray::get_deleter(&raw const (*this).__bucket_list),
        )
    }

    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __u: *mut Self) {
        Self::__move_assign_alloc_with_true_type(this, __u, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __move_assign_alloc_with_true_type(this: *mut Self, __u: *mut Self, p2: false_type) {}

    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node<_Tp, T>) {
        let alloc_ = Self::__node_alloc_mut(this);
        allocator_traits::deallocate(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_hash_node_2(this: *mut Self, __nd: *mut __hash_node<_Tp, T>) {
        let alloc_: *mut allocator<__hash_node<_Tp, T>> = Self::__node_alloc_mut(this);
        allocator_traits::deallocate_allocator(alloc_, __nd, 1);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __deallocate_node_hash_node(this: *mut Self, __nd: *mut __hash_node<_Tp, T>)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        let alloc_ = Self::__node_alloc_mut(this);
        allocator_traits::<allocator<__hash_node<_Tp, T>>>::destroy::<_, (), (), 0>(
            *alloc_,
            __hash_node::__get_value(__nd),
        );
        __destroy_at::<__hash_node<_Tp, T>, (), (), 0>(__nd);
        allocator_traits::deallocate(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base<*mut __hash_node<_Tp, T>>) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node(this, __hash_node_base::__upcast(__np));
            __np = next;
        }
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_hash_node_2(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut __hash_node<_Tp, T>>,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_hash_node_2(this, __hash_node_base::__upcast(__np));
            __np = next;
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __deallocate_node_list_hash_node(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut __hash_node<_Tp, T>>,
    ) where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_hash_node(this, __hash_node_base::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn construct_move(this: *mut Self, __u: *mut Self) {
        (*this).__bucket_list = UniquePtrArray::new_move(&raw mut (*__u).__bucket_list);
        (*this).__first_node = (*__u).__first_node;
        (*this).__size = (*__u).__size;
        (*this).__max_load_factor = (*__u).__max_load_factor;
        if *Self::size_mut(this) > 0 {
            *UniquePtrArray::index(
                &raw const (*this).__bucket_list,
                __constrain_hash_2(__hash_node_base::__hash((*this).__first_node.__next), Self::bucket_count(this)),
            ) = __hash_node_base::__ptr(&raw mut (*this).__first_node);
            (*__u).__first_node.__next = ptr::null_mut();
            *Self::size_mut(__u) = 0;
        }
    }

    pub unsafe fn destroy_4(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node.__next);
        UniquePtrArray::destroy_2(&raw mut (*this).__bucket_list);
    }

    pub unsafe fn destroy(this: *mut Self) {
        Self::__deallocate_node_list_hash_node_2(this, (*this).__first_node.__next);
        UniquePtrArray::destroy(&raw mut (*this).__bucket_list);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__deallocate_node_list_hash_node(this, (*this).__first_node.__next);
        UniquePtrArray::destroy_2(&raw mut (*this).__bucket_list);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __u: *mut Self) -> *mut Self
    where
        Self: MoveAssign,
    {
        <Self as MoveAssign>::__move_assign(this, __u, rt::zeroed!(false_type));
        this
    }

    #[inline]
    pub unsafe fn begin_mut(this: *mut Self) -> __hash_iterator<*mut __hash_node<_Tp, T>> {
        __hash_iterator::with_node((*this).__first_node.__next)
    }

    #[inline]
    pub unsafe fn end_mut(this: *mut Self) -> __hash_iterator<*mut __hash_node<_Tp, T>> {
        __hash_iterator::with_node(ptr::null_mut())
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> __hash_const_iterator<*mut __hash_node<_Tp, T>> {
        __hash_const_iterator::with_node((*this).__first_node.__next)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_const_iterator<*mut __hash_node<_Tp, T>> {
        __hash_const_iterator::with_node(ptr::null_mut())
    }

    pub unsafe fn clear(this: *mut Self) {
        if *Self::size_mut(this) > 0 {
            Self::__deallocate_node_list(this, (*this).__first_node.__next);
            (*this).__first_node.__next = ptr::null_mut();
            let bc = Self::bucket_count(this);
            for __i in 0..bc {
                *UniquePtrArray::index(&raw const (*this).__bucket_list, __i) = ptr::null_mut();
            }
            *Self::size_mut(this) = 0;
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn clear_2(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        if *Self::size_mut(this) > 0 {
            Self::__deallocate_node_list_hash_node(this, (*this).__first_node.__next);
            (*this).__first_node.__next = ptr::null_mut();
            let bc = Self::bucket_count(this);
            for __i in 0..bc {
                *UniquePtrArray::index(&raw const (*this).__bucket_list, __i) = ptr::null_mut();
            }
            *Self::size_mut(this) = 0;
        }
    }

    /// Prepare the container for an insertion of the value __value with the hash
    /// __hash. This does a lookup into the container to see if __value is already
    /// present, and performs a rehash if necessary. Returns a pointer to the
    /// existing element if it exists, otherwise nullptr.
    ///
    /// Note that this function does forward exceptions if key_eq() throws, and never
    /// mutates __value or actually inserts into the map.
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut T,
    ) -> *mut __hash_node_base<*mut __hash_node<_Tp, T>>
    where
        _Equal: small_map::Call<T, T>,
    {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::__hash(ndptr), bc) == chash)
                {
                    if __hash_node_base::__hash(ndptr) == __hash
                        && <_Equal as small_map::Call<T, T>>::call(
                            *Self::key_eq_mut(this),
                            *__hash_node::__get_value(__hash_node_base::__upcast(ndptr)),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        ptr::null_mut()
    }

    pub unsafe fn __node_insert_unique_prepare_usize(
        this: *mut Self,
        __hash: usize,
        __value: *mut T,
    ) -> *mut __hash_node_base<*mut __hash_node<_Tp, T>>
    where
        _Equal: small_map::Call<*const T, *const T>,
    {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::__hash(ndptr), bc) == chash)
                {
                    if __hash_node_base::__hash(ndptr) == __hash
                        && <_Equal as small_map::Call<*const T, *const T>>::call(
                            *Self::key_eq_mut(this),
                            __hash_node::__get_value(__hash_node_base::__upcast(ndptr)),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        ptr::null_mut()
    }

    /// Insert the node __nd into the container by pushing it into the right bucket,
    /// and updating size(). Assumes that __nd->__hash is up-to-date, and that
    /// rehashing has already occurred and that no element with the same key exists
    /// in the map.
    pub unsafe fn __node_insert_unique_perform(this: *mut Self, __nd: *mut __hash_node<_Tp, T>) {
        let bc = Self::bucket_count(this);
        let chash =
            __constrain_hash_2(__hash_node_base::__hash(__nd as *const __hash_node_base<*mut __hash_node<_Tp, T>>), bc);
        // insert_after __bucket_list_[__chash], or __first_node if bucket is null
        let mut pn = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
        if pn.is_null() {
            pn = __hash_node_base::__ptr(&raw mut (*this).__first_node);
            (*(__nd as *mut __hash_node_base<*mut __hash_node<_Tp, T>>)).__next = (*pn).__next;
            (*pn).__next = __hash_node_base::__ptr(__nd as *mut __hash_node_base<*mut __hash_node<_Tp, T>>);
            // fix up __bucket_list_
            *UniquePtrArray::index(&raw const (*this).__bucket_list, chash) = pn;
            if !(*(__nd as *mut __hash_node_base<*mut __hash_node<_Tp, T>>)).__next.is_null() {
                *UniquePtrArray::index(
                    &raw const (*this).__bucket_list,
                    __constrain_hash_2(
                        __hash_node_base::__hash((*(__nd as *mut __hash_node_base<*mut __hash_node<_Tp, T>>)).__next),
                        bc,
                    ),
                ) = __hash_node_base::__ptr(__nd as *mut __hash_node_base<*mut __hash_node<_Tp, T>>);
            }
        } else {
            (*(__nd as *mut __hash_node_base<*mut __hash_node<_Tp, T>>)).__next = (*pn).__next;
            (*pn).__next = __hash_node_base::__ptr(__nd as *mut __hash_node_base<*mut __hash_node<_Tp, T>>);
        }
        let p = Self::size_mut(this);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn __node_insert_unique_hash_node(
        this: *mut Self,
        __nd: *mut __hash_node<_Tp, T>,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, T>>, bool>
    where
        _Hash: hashing::Call<T, ()>,
        _Equal: small_map::Call<T, T>,
    {
        (*__nd).__hash =
            <_Hash as hashing::Call<T, ()>>::call(*Self::hash_function_mut(this), *__hash_node::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::__hash(__nd as *const __hash_node_base<*mut __hash_node<_Tp, T>>),
            __hash_node::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::__ptr(__nd as *mut __hash_node_base<*mut __hash_node<_Tp, T>>);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut __hash_node<_Tp, T>,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, T>>, bool>
    where
        _Hash: hashing::Call<*const T, ()>,
        _Equal: small_map::Call<*const T, *const T>,
    {
        (*__nd).__hash = <_Hash as hashing::Call<*const T, ()>>::call(
            *Self::hash_function_mut(this),
            __hash_node::__get_value(__nd),
        );
        let mut existing_node = Self::__node_insert_unique_prepare_usize(
            this,
            __hash_node_base::__hash(__nd as *const __hash_node_base<*mut __hash_node<_Tp, T>>),
            __hash_node::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::__ptr(__nd as *mut __hash_node_base<*mut __hash_node<_Tp, T>>);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn __rehash<const UNIQUE_KEYS: bool>(this: *mut Self, mut __n: usize)
    where
        Self: DoRehash<UNIQUE_KEYS>,
    {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::bucket_count(this);
        if __n > bc {
            <Self as DoRehash<UNIQUE_KEYS>>::__do_rehash(this, __n);
        } else if __n < bc {
            __n = __n.max(if __is_hash_power2_2(bc) {
                __next_hash_pow2_2(rt::f32_to_usize(ceil_2(
                    *Self::size_mut(this) as f32 / *Self::max_load_factor_mut(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(ceil_2(*Self::size_mut(this) as f32 / *Self::max_load_factor_mut(this))))
            });
            if __n < bc {
                <Self as DoRehash<UNIQUE_KEYS>>::__do_rehash(this, __n);
            }
        }
    }

    pub unsafe fn __rehash_2(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc: usize = Self::bucket_count(this);
        if __n > bc {
            Self::__do_rehash(this, __n);
        } else if __n < bc {
            __n = __n.max(if __is_hash_power2(bc) {
                __next_hash_pow2(rt::f32_to_usize(ceil(
                    *Self::size_mut(this) as f32 / *Self::max_load_factor_mut(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(ceil(*Self::size_mut(this) as f32 / *Self::max_load_factor_mut(this))))
            });
            if __n < bc {
                Self::__do_rehash(this, __n);
            }
        }
    }

    pub unsafe fn __do_rehash_unique_keys(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc =
            __bucket_list_deallocator::__alloc_mut(UniquePtrArray::get_deleter_mut(&raw mut (*this).__bucket_list));
        UniquePtrArray::<
            __bucket_list_deallocator<allocator<*mut __hash_node_base<*mut __hash_node<_Tp, T>>>>,
            *mut __hash_node_base<*mut __hash_node<_Tp, T>>,
        >::reset_with_ptr(
            &raw mut (*this).__bucket_list,
            if __bucket_count > 0 {
                allocator_traits::allocate::<*mut __hash_node_base<*mut __hash_node<_Tp, T>>>(ptr_alloc, __bucket_count)
            } else {
                ptr::null_mut()
            },
        );
        *__bucket_list_deallocator::size_mut(UniquePtrArray::get_deleter_mut(&raw mut (*this).__bucket_list)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *UniquePtrArray::index(&raw const (*this).__bucket_list, __i) = ptr::null_mut();
        }
        let mut pp = __hash_node_base::__ptr(&raw mut (*this).__first_node);
        let mut cp = (*pp).__next;
        if cp.is_null() {
            return;
        }
        let mut chash = __constrain_hash_2(__hash_node_base::__hash(cp), __bucket_count);
        *UniquePtrArray::index(&raw const (*this).__bucket_list, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next;
        while !cp.is_null() {
            chash = __constrain_hash_2(__hash_node_base::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*UniquePtrArray::index(&raw const (*this).__bucket_list, chash)).is_null() {
                *UniquePtrArray::index(&raw const (*this).__bucket_list, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next = (*np).__next;
                (*np).__next = (**UniquePtrArray::index(&raw const (*this).__bucket_list, chash)).__next;
                (**UniquePtrArray::index(&raw const (*this).__bucket_list, chash)).__next = cp;
            }
            cp = (*pp).__next;
        }
    }

    pub unsafe fn __do_rehash(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator<*mut __hash_node_base<*mut __hash_node<_Tp, T>>> =
            __bucket_list_deallocator::<allocator<*mut __hash_node_base<*mut __hash_node<_Tp, T>>>>::__alloc_mut(
                UniquePtrArray::get_deleter_mut(&raw mut (*this).__bucket_list),
            );
        UniquePtrArray::reset_with_ptr_hash_node(
            &raw mut (*this).__bucket_list,
            if __bucket_count > 0 {
                allocator_traits::allocate_allocator(ptr_alloc, __bucket_count)
            } else {
                ptr::null_mut()
            },
        );
        *__bucket_list_deallocator::<allocator<*mut __hash_node_base<*mut __hash_node<_Tp, T>>>>::size_mut(
            UniquePtrArray::get_deleter_mut(&raw mut (*this).__bucket_list),
        ) = __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *UniquePtrArray::index(&raw const (*this).__bucket_list, __i) = ptr::null_mut();
        }
        let mut pp: *mut __hash_node_base<*mut __hash_node<_Tp, T>> =
            __hash_node_base::__ptr(&raw mut (*this).__first_node);
        let mut cp = (*pp).__next;
        if cp.is_null() {
            return;
        }
        let mut chash: usize = __constrain_hash(__hash_node_base::__hash(cp), __bucket_count);
        *UniquePtrArray::index(&raw const (*this).__bucket_list, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next;
        while !cp.is_null() {
            chash = __constrain_hash(__hash_node_base::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*UniquePtrArray::index(&raw const (*this).__bucket_list, chash)).is_null() {
                *UniquePtrArray::index(&raw const (*this).__bucket_list, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next = (*np).__next;
                (*np).__next = (**UniquePtrArray::index(&raw const (*this).__bucket_list, chash)).__next;
                (**UniquePtrArray::index(&raw const (*this).__bucket_list, chash)).__next = cp;
            }
            cp = (*pp).__next;
        }
    }

    pub unsafe fn find_mut<_Key: Copy>(this: *mut Self, __k: *const _Key) -> __hash_iterator<*mut __hash_node<_Tp, T>>
    where
        _Hash: hashing::Call<_Key, ()>,
        _Equal: small_map::Call<T, _Key>,
    {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = <_Hash as hashing::Call<_Key, ()>>::call(*Self::hash_function_mut(this), *__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && <_Equal as small_map::Call<T, _Key>>::call(
                            *Self::key_eq_mut(this),
                            *__hash_node::__get_value(__hash_node_base::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn find_mut_3<_Key: Copy>(this: *mut Self, __k: *const _Key) -> __hash_iterator<*mut __hash_node<_Tp, T>>
    where
        _Hash: hashing::Call<_Key, ()>,
        _Equal: small_map::Call<T, _Key>,
    {
        let bc: usize = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash: usize = <_Hash as hashing::Call<_Key, ()>>::call(*Self::hash_function_mut(this), *__k);
            let chash: usize = __constrain_hash(hash, bc);
            let mut nd = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::__hash(nd) == hash
                        || __constrain_hash(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && <_Equal as small_map::Call<T, _Key>>::call(
                            *Self::key_eq_mut(this),
                            *__hash_node::<_Tp, T>::__get_value(__hash_node_base::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn find_mut_2<_Key: Copy>(this: *mut Self, __k: *const _Key) -> __hash_iterator<*mut __hash_node<_Tp, T>>
    where
        _Hash: hashing::Call<*const _Key, ()>,
        _Equal: small_map::Call<*const T, *const _Key>,
    {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = <_Hash as hashing::Call<*const _Key, ()>>::call(*Self::hash_function_mut(this), __k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && <_Equal as small_map::Call<*const T, *const _Key>>::call(
                            *Self::key_eq_mut(this),
                            __hash_node::__get_value(__hash_node_base::__upcast(nd)),
                            __k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn find<_Key: Copy>(
        this: *const Self,
        __k: *const _Key,
    ) -> __hash_const_iterator<*mut __hash_node<_Tp, T>>
    where
        _Hash: hashing::Call<_Key, ()>,
        _Equal: small_map::Call<T, _Key>,
    {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = <_Hash as hashing::Call<_Key, ()>>::call(*Self::hash_function(this), *__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && <_Equal as small_map::Call<T, _Key>>::call(
                            *Self::key_eq(this),
                            *__hash_node::__get_value(__hash_node_base::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn find_3<_Key: Copy>(
        this: *const Self,
        __k: *const _Key,
    ) -> __hash_const_iterator<*mut __hash_node<_Tp, T>>
    where
        _Hash: hashing::Call<*const _Key, ()>,
        _Equal: small_map::Call<*const T, *const _Key>,
    {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = <_Hash as hashing::Call<*const _Key, ()>>::call(*Self::hash_function(this), __k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && <_Equal as small_map::Call<*const T, *const _Key>>::call(
                            *Self::key_eq(this),
                            __hash_node::__get_value(__hash_node_base::__upcast(nd)),
                            __k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __construct_node<_Args0: Copy, U: Copy>(
        this: *mut Self,
        __args: U,
    ) -> unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>
    where
        unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>: rt::Destroy,
        *mut __hash_node<_Tp, T>:
            ConstructAt<allocator<__hash_node<_Tp, T>>, U, *mut allocator<__hash_node<_Tp, T>>, _Args0>,
        _Hash: hashing::Call<T, ()>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>>::with_ptr_move(
                allocator_traits::allocate::<__hash_node<_Tp, T>>(na, 1),
                __hash_node_destructor::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        <*mut __hash_node<_Tp, T> as ConstructAt<
            allocator<__hash_node<_Tp, T>>,
            U,
            *mut allocator<__hash_node<_Tp, T>>,
            _Args0,
        >>::__construct_at(unique_ptr_2::deref(&raw const h), /* hash = */ 0, *na, __args);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash = <_Hash as hashing::Call<T, ()>>::call(
            *Self::hash_function_mut(this),
            *__hash_node::__get_value(unique_ptr_2::arrow(&raw const h)),
        );
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_4<_Args0: Copy, U: Copy>(
        this: *mut Self,
        __args: U,
    ) -> unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>
    where
        unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>: rt::Destroy,
        *mut __hash_node<_Tp, T>:
            ConstructAt<allocator<__hash_node<_Tp, T>>, U, *mut allocator<__hash_node<_Tp, T>>, _Args0>,
        _Hash: hashing::Call<*const T, ()>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>>::with_ptr_move(
                allocator_traits::allocate::<__hash_node<_Tp, T>>(na, 1),
                __hash_node_destructor::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        <*mut __hash_node<_Tp, T> as ConstructAt<
            allocator<__hash_node<_Tp, T>>,
            U,
            *mut allocator<__hash_node<_Tp, T>>,
            _Args0,
        >>::__construct_at(unique_ptr_2::deref(&raw const h), /* hash = */ 0, *na, __args);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash = <_Hash as hashing::Call<*const T, ()>>::call(
            *Self::hash_function_mut(this),
            __hash_node::__get_value(unique_ptr_2::arrow(&raw const h)),
        );
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: T,
    ) -> unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>
    where
        unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>: rt::Destroy,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>>::with_ptr_move(
                allocator_traits::allocate::<__hash_node<_Tp, T>>(na, 1),
                __hash_node_destructor::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_hash_node::<_, _, _, allocator<__hash_node<_Tp, T>>>(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            __args,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn __construct_node_hash_4<_Args0: Copy, U: Copy>(
        this: *mut Self,
        __hash: usize,
        __args: U,
    ) -> unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>
    where
        unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>: rt::Destroy,
        __hash_node<_Tp, T>: ConstructWithHash<U, allocator<__hash_node<_Tp, T>>, _Args0>,
    {
        let na: *mut allocator<__hash_node<_Tp, T>> = Self::__node_alloc_mut(this);
        let mut h: unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>> =
            <unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>>::with_ptr_move(
                allocator_traits::allocate_allocator(na, 1),
                __hash_node_destructor::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        __construct_at_with_3_args::<__hash_node<_Tp, T>, _, _, _Args0, _, _, _>(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            __args,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_hash_3<U: Copy, V: Copy, const N: bool, W: Copy, X: Copy>(
        this: *mut Self,
        __hash: usize,
        __args: U,
    ) -> unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>
    where
        unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>: rt::Destroy,
        T: NewWithZone<U, V, N, W, X, N>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h =
            <unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>>::with_ptr_move(
                allocator_traits::allocate::<__hash_node<_Tp, T>>(na, 1),
                __hash_node_destructor::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_ref::<_, _, _, V, N, W, X>(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            __args,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn erase(
        this: *mut Self,
        __p: __hash_const_iterator<*mut __hash_node<_Tp, T>>,
    ) -> __hash_iterator<*mut __hash_node<_Tp, T>>
    where
        unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>: rt::Destroy,
    {
        let np = __p.__node;
        rt::check!(ne_hash_const_iterator(__p, __hash_const_iterator::from___hash_node(Self::end_mut(this))), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:1869: libc++ Hardening assertion __p != end() failed: unordered container::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let mut r = __hash_iterator::with_node(np);
        __hash_iterator::inc(&raw mut r);
        &mut rt::scoped(Self::remove(this, __p)).0
            as *mut unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>;
        r
    }

    pub unsafe fn __erase_unique<_Key: Copy>(this: *mut Self, __k: *const _Key) -> usize
    where
        unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>: rt::Destroy,
        _Hash: hashing::Call<_Key, ()>,
        _Equal: small_map::Call<T, _Key>,
    {
        let i = Self::find_mut::<_Key>(this, __k);
        if eq(i, Self::end_mut(this)) {
            return 0;
        }
        Self::erase(this, __hash_const_iterator::from___hash_node(i));
        1
    }

    pub unsafe fn remove(
        this: *mut Self,
        __p: __hash_const_iterator<*mut __hash_node<_Tp, T>>,
    ) -> unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>> {
        // current node
        let cn = __p.__node;
        let bc = Self::bucket_count(this);
        let chash = __constrain_hash_2(__hash_node_base::__hash(cn), bc);
        // find previous node
        let mut pn = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
        while (*pn).__next != cn {
            pn = (*pn).__next;
        }
        // Fix up __bucket_list_
        // if __pn is not in same bucket (before begin is not in same bucket) &&
        //    if __cn->__next_ is not in same bucket (nullptr is not in same bucket)
        if pn == __hash_node_base::__ptr(&raw mut (*this).__first_node)
            || __constrain_hash_2(__hash_node_base::__hash(pn), bc) != chash
        {
            if (*cn).__next.is_null() || __constrain_hash_2(__hash_node_base::__hash((*cn).__next), bc) != chash {
                *UniquePtrArray::index(&raw const (*this).__bucket_list, chash) = ptr::null_mut();
            }
        }
        // if __cn->__next_ is not in same bucket (nullptr is in same bucket)
        if !(*cn).__next.is_null() {
            let nhash = __constrain_hash_2(__hash_node_base::__hash((*cn).__next), bc);
            if nhash != chash {
                *UniquePtrArray::index(&raw const (*this).__bucket_list, nhash) = pn;
            }
        }
        // remove __cn
        (*pn).__next = (*cn).__next;
        (*cn).__next = ptr::null_mut();
        let p = Self::size_mut(this);
        *p = (*p).wrapping_sub(1);
        unique_ptr_2::with_ptr_move(
            __hash_node_base::__upcast(cn),
            __hash_node_destructor::new(Self::__node_alloc_mut(this), true),
        )
    }

    #[inline]
    pub unsafe fn __count_unique<_Key: Copy>(this: *const Self, __k: *const _Key) -> usize
    where
        _Hash: hashing::Call<_Key, ()>,
        _Equal: small_map::Call<T, _Key>,
    {
        ne_hash_const_iterator(Self::find::<_Key>(this, __k), Self::end(this)) as usize
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __count_unique_string16(this: *const Self, __k: *const String16) -> usize
    where
        _Hash: hashing::Call<*const String16, ()>,
        _Equal: small_map::Call<*const T, *const String16>,
    {
        ne_hash_const_iterator(Self::find_3::<String16>(this, __k), Self::end(this)) as usize
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Hash: Copy, _Equal: Copy, T: Copy> HashTableZoneAllocator<_Tp, _Hash, _Equal, T> {
    #[inline]
    pub unsafe fn size_mut(this: *mut Self) -> *mut usize { &raw mut (*this).__size }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size }

    #[inline]
    pub unsafe fn hash_function_mut(this: *mut Self) -> *mut _Hash { &raw mut (*this).__bucket_list as *mut _Hash }

    #[inline]
    pub unsafe fn hash_function(this: *const Self) -> *const _Hash { &raw const (*this).__bucket_list as *const _Hash }

    #[inline]
    pub unsafe fn max_load_factor_mut(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor }

    #[inline]
    pub unsafe fn key_eq_mut(this: *mut Self) -> *mut _Equal { &raw mut (*this).__bucket_list as *mut _Equal }

    #[inline]
    pub unsafe fn key_eq(this: *const Self) -> *const _Equal { &raw const (*this).__bucket_list as *const _Equal }

    #[inline]
    pub unsafe fn __node_alloc_mut(this: *mut Self) -> *mut ZoneAllocator<__hash_node<_Tp, T>> {
        &raw mut (*this).__node_alloc
    }

    #[inline]
    pub unsafe fn __node_alloc(this: *const Self) -> *const ZoneAllocator<__hash_node<_Tp, T>> {
        &raw const (*this).__node_alloc
    }

    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash(this, __n); }

    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        BucketListDeallocatorHashNodePtrHashNodeBasePtr::size(UniquePtrArray::get_deleter(
            &raw const (*this).__bucket_list,
        ))
    }

    pub unsafe fn new(__hf: *const _Hash, __eql: *const _Equal, __a: *const ZoneAllocator<T>) -> Self {
        Self {
            __bucket_list: UniquePtrArray::<
                BucketListDeallocatorHashNodePtrHashNodeBasePtr<
                    ZoneAllocator<*mut __hash_node_base<*mut __hash_node<_Tp, T>>>,
                >,
                *mut __hash_node_base<*mut __hash_node<_Tp, T>>,
            >::with_mutrtcvoid(
                ptr::null_mut(),
                &mut BucketListDeallocatorHashNodePtrHashNodeBasePtr::new(
                    ZoneAllocator::<*mut __hash_node_base<*mut __hash_node<_Tp, T>>>::from_other(*__a),
                    0,
                ),
            ),
            __first_node: __hash_node_base::new(),
            __node_alloc: ZoneAllocator::from_other(*__a),
            __size: 0,
            __max_load_factor: 1.0,
            _of: PhantomData,
        }
    }

    pub unsafe fn destroy(this: *mut Self) { UniquePtrArray::destroy_2(&raw mut (*this).__bucket_list); }

    #[inline]
    pub unsafe fn begin_mut(this: *mut Self) -> __hash_iterator<*mut __hash_node<_Tp, T>> {
        __hash_iterator::with_node((*this).__first_node.__next)
    }

    #[inline]
    pub unsafe fn end_mut(this: *mut Self) -> __hash_iterator<*mut __hash_node<_Tp, T>> {
        __hash_iterator::with_node(ptr::null_mut())
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> __hash_const_iterator<*mut __hash_node<_Tp, T>> {
        __hash_const_iterator::with_node((*this).__first_node.__next)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_const_iterator<*mut __hash_node<_Tp, T>> {
        __hash_const_iterator::with_node(ptr::null_mut())
    }

    pub unsafe fn clear(this: *mut Self) {
        if *Self::size_mut(this) > 0 {
            (*this).__first_node.__next = ptr::null_mut();
            let bc = Self::bucket_count(this);
            for __i in 0..bc {
                *UniquePtrArray::index(&raw const (*this).__bucket_list, __i) = ptr::null_mut();
            }
            *Self::size_mut(this) = 0;
        }
    }

    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut T,
    ) -> *mut __hash_node_base<*mut __hash_node<_Tp, T>>
    where
        _Equal: small_map::Call<T, T>,
    {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::__hash(ndptr), bc) == chash)
                {
                    if __hash_node_base::__hash(ndptr) == __hash
                        && <_Equal as small_map::Call<T, T>>::call(
                            *Self::key_eq_mut(this),
                            *__hash_node::__get_value(__hash_node_base::__upcast(ndptr)),
                            *__value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        ptr::null_mut()
    }

    pub unsafe fn __node_insert_unique_perform(this: *mut Self, __nd: *mut __hash_node<_Tp, T>) {
        let bc = Self::bucket_count(this);
        let chash =
            __constrain_hash_2(__hash_node_base::__hash(__nd as *const __hash_node_base<*mut __hash_node<_Tp, T>>), bc);
        // insert_after __bucket_list_[__chash], or __first_node if bucket is null
        let mut pn = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
        if pn.is_null() {
            pn = __hash_node_base::__ptr(&raw mut (*this).__first_node);
            (*(__nd as *mut __hash_node_base<*mut __hash_node<_Tp, T>>)).__next = (*pn).__next;
            (*pn).__next = __hash_node_base::__ptr(__nd as *mut __hash_node_base<*mut __hash_node<_Tp, T>>);
            // fix up __bucket_list_
            *UniquePtrArray::index(&raw const (*this).__bucket_list, chash) = pn;
            if !(*(__nd as *mut __hash_node_base<*mut __hash_node<_Tp, T>>)).__next.is_null() {
                *UniquePtrArray::index(
                    &raw const (*this).__bucket_list,
                    __constrain_hash_2(
                        __hash_node_base::__hash((*(__nd as *mut __hash_node_base<*mut __hash_node<_Tp, T>>)).__next),
                        bc,
                    ),
                ) = __hash_node_base::__ptr(__nd as *mut __hash_node_base<*mut __hash_node<_Tp, T>>);
            }
        } else {
            (*(__nd as *mut __hash_node_base<*mut __hash_node<_Tp, T>>)).__next = (*pn).__next;
            (*pn).__next = __hash_node_base::__ptr(__nd as *mut __hash_node_base<*mut __hash_node<_Tp, T>>);
        }
        let p = Self::size_mut(this);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn __node_insert_unique_hash_node(
        this: *mut Self,
        __nd: *mut __hash_node<_Tp, T>,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, T>>, bool>
    where
        _Hash: hashing::Call<T, ()>,
        _Equal: small_map::Call<T, T>,
    {
        (*__nd).__hash =
            <_Hash as hashing::Call<T, ()>>::call(*Self::hash_function_mut(this), *__hash_node::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::__hash(__nd as *const __hash_node_base<*mut __hash_node<_Tp, T>>),
            __hash_node::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::__ptr(__nd as *mut __hash_node_base<*mut __hash_node<_Tp, T>>);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn __node_handle_merge_unique(this: *mut Self, __source: *mut Self)
    where
        unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, T>>>>: rt::Destroy,
        _Hash: hashing::Call<T, ()>,
        _Equal: small_map::Call<T, T>,
    {
        let mut it = Self::begin_mut(__source);
        while ne(it, Self::end_mut(__source)) {
            let src_ptr = __hash_node_base::__upcast(it.__node);
            let hash = <_Hash as hashing::Call<T, ()>>::call(
                *Self::hash_function_mut(this),
                *__hash_node::__get_value(src_ptr),
            );
            let existing_node = Self::__node_insert_unique_prepare(this, hash, __hash_node::__get_value(src_ptr));
            let prev_iter = __hash_iterator::post_inc(&raw mut it, 0);
            if existing_node.is_null() {
                unique_ptr_2::release(
                    &mut rt::scoped(Self::remove(__source, __hash_const_iterator::from___hash_node(prev_iter))).0,
                );
                (*src_ptr).__hash = hash;
                Self::__node_insert_unique_perform(this, src_ptr);
            }
        }
    }

    pub unsafe fn __rehash(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::bucket_count(this);
        if __n > bc {
            Self::__do_rehash(this, __n);
        } else if __n < bc {
            __n = __n.max(if __is_hash_power2_2(bc) {
                __next_hash_pow2_2(rt::f32_to_usize(ceil_2(
                    *Self::size_mut(this) as f32 / *Self::max_load_factor_mut(this),
                )))
            } else {
                __next_prime(rt::f32_to_usize(ceil_2(*Self::size_mut(this) as f32 / *Self::max_load_factor_mut(this))))
            });
            if __n < bc {
                Self::__do_rehash(this, __n);
            }
        }
    }

    pub unsafe fn __do_rehash(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc = BucketListDeallocatorHashNodePtrHashNodeBasePtr::__alloc_mut(UniquePtrArray::get_deleter_mut(
            &raw mut (*this).__bucket_list,
        ));
        UniquePtrArray::<
            BucketListDeallocatorHashNodePtrHashNodeBasePtr<
                ZoneAllocator<*mut __hash_node_base<*mut __hash_node<_Tp, T>>>,
            >,
            *mut __hash_node_base<*mut __hash_node<_Tp, T>>,
        >::reset_with_ptr(
            &raw mut (*this).__bucket_list,
            if __bucket_count > 0 {
                allocator_traits::allocate::<*mut __hash_node_base<*mut __hash_node<_Tp, T>>>(ptr_alloc, __bucket_count)
            } else {
                ptr::null_mut()
            },
        );
        *BucketListDeallocatorHashNodePtrHashNodeBasePtr::size_mut(UniquePtrArray::get_deleter_mut(
            &raw mut (*this).__bucket_list,
        )) = __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *UniquePtrArray::index(&raw const (*this).__bucket_list, __i) = ptr::null_mut();
        }
        let mut pp = __hash_node_base::__ptr(&raw mut (*this).__first_node);
        let mut cp = (*pp).__next;
        if cp.is_null() {
            return;
        }
        let mut chash = __constrain_hash_2(__hash_node_base::__hash(cp), __bucket_count);
        *UniquePtrArray::index(&raw const (*this).__bucket_list, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next;
        while !cp.is_null() {
            chash = __constrain_hash_2(__hash_node_base::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*UniquePtrArray::index(&raw const (*this).__bucket_list, chash)).is_null() {
                *UniquePtrArray::index(&raw const (*this).__bucket_list, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next = (*np).__next;
                (*np).__next = (**UniquePtrArray::index(&raw const (*this).__bucket_list, chash)).__next;
                (**UniquePtrArray::index(&raw const (*this).__bucket_list, chash)).__next = cp;
            }
            cp = (*pp).__next;
        }
    }

    pub unsafe fn find_mut<_Key: Copy>(this: *mut Self, __k: *const _Key) -> __hash_iterator<*mut __hash_node<_Tp, T>>
    where
        _Hash: hashing::Call<_Key, ()>,
        _Equal: small_map::Call<T, _Key>,
    {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = <_Hash as hashing::Call<_Key, ()>>::call(*Self::hash_function_mut(this), *__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && <_Equal as small_map::Call<T, _Key>>::call(
                            *Self::key_eq_mut(this),
                            *__hash_node::__get_value(__hash_node_base::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn find<_Key: Copy>(
        this: *const Self,
        __k: *const _Key,
    ) -> __hash_const_iterator<*mut __hash_node<_Tp, T>>
    where
        _Hash: hashing::Call<_Key, ()>,
        _Equal: small_map::Call<T, _Key>,
    {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = <_Hash as hashing::Call<_Key, ()>>::call(*Self::hash_function(this), *__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && <_Equal as small_map::Call<T, _Key>>::call(
                            *Self::key_eq(this),
                            *__hash_node::__get_value(__hash_node_base::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn remove(
        this: *mut Self,
        __p: __hash_const_iterator<*mut __hash_node<_Tp, T>>,
    ) -> unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, T>>>> {
        // current node
        let cn = __p.__node;
        let bc = Self::bucket_count(this);
        let chash = __constrain_hash_2(__hash_node_base::__hash(cn), bc);
        // find previous node
        let mut pn = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
        while (*pn).__next != cn {
            pn = (*pn).__next;
        }
        // Fix up __bucket_list_
        // if __pn is not in same bucket (before begin is not in same bucket) &&
        //    if __cn->__next_ is not in same bucket (nullptr is not in same bucket)
        if pn == __hash_node_base::__ptr(&raw mut (*this).__first_node)
            || __constrain_hash_2(__hash_node_base::__hash(pn), bc) != chash
        {
            if (*cn).__next.is_null() || __constrain_hash_2(__hash_node_base::__hash((*cn).__next), bc) != chash {
                *UniquePtrArray::index(&raw const (*this).__bucket_list, chash) = ptr::null_mut();
            }
        }
        // if __cn->__next_ is not in same bucket (nullptr is in same bucket)
        if !(*cn).__next.is_null() {
            let nhash = __constrain_hash_2(__hash_node_base::__hash((*cn).__next), bc);
            if nhash != chash {
                *UniquePtrArray::index(&raw const (*this).__bucket_list, nhash) = pn;
            }
        }
        // remove __cn
        (*pn).__next = (*cn).__next;
        (*cn).__next = ptr::null_mut();
        let p = Self::size_mut(this);
        *p = (*p).wrapping_sub(1);
        unique_ptr_2::with_ptr_move(
            __hash_node_base::__upcast(cn),
            __hash_node_destructor::new(Self::__node_alloc_mut(this), true),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyConstructClosure<_Tp, _Hash, _Equal, _Alloc, T = __hash_table<_Tp, _Hash, _Equal, _Tp>> {
    pub this_: *mut T,
    pub _of: PhantomData<(_Tp, _Hash, _Equal, _Alloc)>,
}

impl<_Tp: Copy, _Hash: Copy> __hash_table<_Tp, _Hash, equal_to<_Tp>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_move(
        this: *mut Self,
        __args: *mut _Tp,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, _Tp>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        _Hash: hashing::Call<_Tp, ()>,
        equal_to<_Tp>: small_map::Call<_Tp, _Tp>,
        *mut __hash_node<_Tp, _Tp>:
            ConstructAt<allocator<__hash_node<_Tp, _Tp>>, _Tp, *mut allocator<__hash_node<_Tp, _Tp>>, _Tp>,
    {
        __try_key_extraction_emplace_unique_closure_move::<_Tp, _Hash>(
            HashTableEmplaceUniqueClosure::<
                _Tp,
                _Hash,
                equal_to<_Tp>,
                allocator<_Tp>,
                _Tp,
                __hash_table<_Tp, _Hash, equal_to<_Tp>>,
            > {
                this_: this,
                _of: PhantomData,
            },
            move |__args2: _Tp| -> pair<__hash_iterator<*mut __hash_node<_Tp, _Tp>>, bool> {
                rt::scoped!(
                    unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>,
                    h = Self::__construct_node::<_Tp, _Tp>(this, __args2)
                );
                let r = Self::__node_insert_unique_hash_node(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __deallocate_node_hash_node_3(this: *mut Self, __nd: *mut __hash_node<_Tp, _Tp>)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        let alloc_: *mut allocator<__hash_node<_Tp, _Tp>> = Self::__node_alloc_mut(this);
        allocator_traits::<allocator<__hash_node<_Tp, _Tp>>>::destroy::<_Tp, (), (), 0>(
            *alloc_,
            __hash_node::__get_value(__nd),
        );
        __destroy_at::<__hash_node<_Tp, _Tp>, (), (), 0>(__nd);
        allocator_traits::deallocate_allocator(alloc_, __nd, 1);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __deallocate_node_list_hash_node_3(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>,
    ) where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_hash_node_3(this, __hash_node_base::__upcast(__np));
            __np = next;
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        _Tp: Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__deallocate_node_list_hash_node_3(this, (*this).__first_node.__next);
        UniquePtrArray::destroy(&raw mut (*this).__bucket_list);
    }
}

impl<_Tp: Copy> __hash_table<_Tp, functional::hash<_Tp>, equal_to<_Tp>> {
    #[inline]
    pub unsafe fn __emplace_unique_2<T: Copy>(
        this: *mut Self,
        __args: *const _Tp,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, _Tp>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        T: functional::Call<_Tp>,
        equal_to<_Tp>: small_map::Call<_Tp, _Tp>,
        *mut __hash_node<_Tp, _Tp>:
            ConstructAt<allocator<__hash_node<_Tp, _Tp>>, _Tp, *mut allocator<__hash_node<_Tp, _Tp>>, *const _Tp>,
    {
        __try_key_extraction_emplace_unique_closure_3::<_Tp, T>(
            HashTableEmplaceUniqueClosure::<
                _Tp,
                functional::hash<_Tp>,
                equal_to<_Tp>,
                allocator<_Tp>,
                *const _Tp,
                __hash_table<_Tp, functional::hash<_Tp>, equal_to<_Tp>>,
            > {
                this_: this,
                _of: PhantomData,
            },
            move |__args2: _Tp| -> pair<__hash_iterator<*mut __hash_node<_Tp, _Tp>>, bool> {
                rt::scoped!(
                    unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>,
                    h = Self::__construct_node_2::<*const _Tp, _Tp, T>(this, __args2)
                );
                let r = Self::__node_insert_unique_hash_node_2::<T>(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_3<_Args0: Copy, T: Copy>(
        this: *mut Self,
        __args: *mut _Tp,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, _Tp>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        T: functional::Call<_Tp>,
        equal_to<_Tp>: small_map::Call<_Tp, _Tp>,
        *mut __hash_node<_Tp, _Tp>:
            ConstructAt<allocator<__hash_node<_Tp, _Tp>>, _Tp, *mut allocator<__hash_node<_Tp, _Tp>>, _Args0>,
    {
        __try_key_extraction_emplace_unique_closure_4::<_Tp, _Args0, T>(
            HashTableEmplaceUniqueClosure::<
                _Tp,
                functional::hash<_Tp>,
                equal_to<_Tp>,
                allocator<_Tp>,
                _Args0,
                __hash_table<_Tp, functional::hash<_Tp>, equal_to<_Tp>>,
            > {
                this_: this,
                _of: PhantomData,
            },
            move |__args2: _Tp| -> pair<__hash_iterator<*mut __hash_node<_Tp, _Tp>>, bool> {
                rt::scoped!(
                    unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>,
                    h = Self::__construct_node_2::<_Args0, _Tp, T>(this, __args2)
                );
                let r = Self::__node_insert_unique_hash_node_2::<T>(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    pub unsafe fn __node_insert_unique_hash_node_2<T: Copy>(
        this: *mut Self,
        __nd: *mut __hash_node<_Tp, _Tp>,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, _Tp>>, bool>
    where
        T: functional::Call<_Tp>,
        equal_to<_Tp>: small_map::Call<_Tp, _Tp>,
    {
        (*__nd).__hash = <T as functional::Call<_Tp>>::call(
            *(Self::hash_function_mut(this) as *const T),
            *__hash_node::__get_value(__nd),
        );
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::__hash(__nd as *const __hash_node_base<*mut __hash_node<_Tp, _Tp>>),
            __hash_node::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::__ptr(__nd as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn find_mut_4<T: Copy>(this: *mut Self, __k: *const _Tp) -> __hash_iterator<*mut __hash_node<_Tp, _Tp>>
    where
        T: functional::Call<_Tp>,
        equal_to<_Tp>: small_map::Call<_Tp, _Tp>,
    {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = <T as functional::Call<_Tp>>::call(*(Self::hash_function_mut(this) as *const T), *__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && <equal_to<_Tp> as small_map::Call<_Tp, _Tp>>::call(
                            *Self::key_eq_mut(this),
                            *__hash_node::__get_value(__hash_node_base::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }

    pub unsafe fn find_2<T: Copy>(
        this: *const Self,
        __k: *const _Tp,
    ) -> __hash_const_iterator<*mut __hash_node<_Tp, _Tp>>
    where
        T: functional::Call<_Tp>,
        equal_to<_Tp>: small_map::Call<_Tp, _Tp>,
    {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = <T as functional::Call<_Tp>>::call(*(Self::hash_function(this) as *const T), *__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && <equal_to<_Tp> as small_map::Call<_Tp, _Tp>>::call(
                            *Self::key_eq(this),
                            *__hash_node::__get_value(__hash_node_base::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __construct_node_2<_Args0: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        __args: T,
    ) -> unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        *mut __hash_node<_Tp, _Tp>:
            ConstructAt<allocator<__hash_node<_Tp, _Tp>>, T, *mut allocator<__hash_node<_Tp, _Tp>>, _Args0>,
        U: functional::Call<_Tp>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>>::with_ptr_move(allocator_traits::allocate::<__hash_node<_Tp, _Tp>>(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        <*mut __hash_node<_Tp, _Tp> as ConstructAt<
            allocator<__hash_node<_Tp, _Tp>>,
            T,
            *mut allocator<__hash_node<_Tp, _Tp>>,
            _Args0,
        >>::__construct_at(unique_ptr_2::deref(&raw const h), /* hash = */ 0, *na, __args);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash = <U as functional::Call<_Tp>>::call(
            *(Self::hash_function_mut(this) as *const U),
            *__hash_node::__get_value(unique_ptr_2::arrow(&raw const h)),
        );
        core::mem::forget(_h);
        h
    }

    #[inline]
    pub unsafe fn __count_unique_2<T: Copy>(this: *const Self, __k: *const _Tp) -> usize
    where
        T: functional::Call<_Tp>,
        equal_to<_Tp>: small_map::Call<_Tp, _Tp>,
    {
        ne_hash_const_iterator(Self::find_2::<T>(this, __k), Self::end(this)) as usize
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    HashTableZoneAllocator<
        __hash_value_type<*const Block, T>,
        __unordered_map_hasher<*const Block, pair<*const Block, T>, hash<*const Block>, equal_to<*const Block>>,
        __unordered_map_equal<*const Block, pair<*const Block, T>, equal_to<*const Block>, hash<*const Block>>,
        pair<*const Block, T>,
    >
{
    #[inline]
    pub unsafe fn __emplace_unique_block(
        this: *mut Self,
        __args: *mut pair<*const Block, T>,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*const Block, T>, pair<*const Block, T>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<*const Block, T>, pair<*const Block, T>>,
            __hash_node_destructor<
                ZoneAllocator<__hash_node<__hash_value_type<*const Block, T>, pair<*const Block, T>>>,
            >,
        >: rt::Destroy,
    {
        __try_key_extraction_pair::<*const Block, T, hash<*const Block>>(
            HashTableEmplaceUniqueClosure::<
                __hash_value_type<*const Block, T>,
                __unordered_map_hasher<*const Block, pair<*const Block, T>, hash<*const Block>, equal_to<*const Block>>,
                __unordered_map_equal<*const Block, pair<*const Block, T>, equal_to<*const Block>, hash<*const Block>>,
                ZoneAllocator<pair<*const Block, T>>,
                pair<*const Block, T>,
                HashTableZoneAllocator<
                    __hash_value_type<*const Block, T>,
                    __unordered_map_hasher<
                        *const Block,
                        pair<*const Block, T>,
                        hash<*const Block>,
                        equal_to<*const Block>,
                    >,
                    __unordered_map_equal<
                        *const Block,
                        pair<*const Block, T>,
                        equal_to<*const Block>,
                        hash<*const Block>,
                    >,
                    pair<*const Block, T>,
                >,
            > {
                this_: this,
                _of: PhantomData,
            },
            move |__args2: *mut pair<*const Block, T>| -> pair<
                __hash_iterator<*mut __hash_node<__hash_value_type<*const Block, T>, pair<*const Block, T>>>,
                bool,
            > {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<*const Block, T>, pair<*const Block, T>>,
                        __hash_node_destructor<
                            ZoneAllocator<__hash_node<__hash_value_type<*const Block, T>, pair<*const Block, T>>>,
                        >,
                    >,
                    h = Self::__construct_node_pair(this, __args2)
                );
                let r = Self::__node_insert_unique(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
        )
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
    pub unsafe fn __emplace_unique_tuple<_Args1: Copy, V: Copy>(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImplEmplaceUniqueClosureClosureWithPc<
                T,
                U,
                hash<T>,
                equal_to<T>,
                ZoneAllocator<pair<T, U>>,
                _Args1,
                tuple_0,
                Self,
                *const piecewise_construct_t,
                *mut _Args1,
                *mut tuple_0,
                pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>,
                HashTableEmplaceUniqueClosureTuple<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
                    ZoneAllocator<pair<T, U>>,
                    _Args1,
                    tuple_0,
                    Self,
                >,
                V,
            >,
        *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                *mut ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                _Args1,
                tuple_0,
                V,
            >,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>: hashing::Call<pair<T, U>, ()>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>: small_map::Call<pair<T, U>, pair<T, U>>,
    {
        __try_key_extraction_piecewise_construct_t_tuple::<
            T,
            _Args1,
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
            *const piecewise_construct_t,
            *mut _Args1,
            *mut tuple_0,
            V,
        >(
            HashTableEmplaceUniqueClosureTuple::<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
                ZoneAllocator<pair<T, U>>,
                _Args1,
                tuple_0,
                HashTableZoneAllocator<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
                    pair<T, U>,
                >,
            > {
                this_: this,
                _of: PhantomData,
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut _Args1,
                  __args2_3: *mut tuple_0|
                  -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = Self::__construct_node_tuple_2::<_Args1, V>(this, __args2, __args2_2, __args2_3)
                );
                let r = Self::__node_insert_unique_hash_node(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique<V: Copy, W: Copy>(
        this: *mut Self,
        __args: *const T,
        __args_2: *mut V,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>:
            hashing::Call<T, ()> + hashing::Call<pair<T, U>, ()>,
        equal_to<T>: small_map::Call<T, T>,
        *mut pair<T, U>: memory::ConstructAt<T, V, *const T, *mut W>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>: small_map::Call<pair<T, U>, pair<T, U>>,
    {
        __try_key_extraction_5::<T, U, W, V>(
            HashTableEmplaceUniqueClosure_2::<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
                ZoneAllocator<pair<T, U>>,
                *const T,
                *mut W,
                HashTableZoneAllocator<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
                    pair<T, U>,
                >,
            > {
                this_: this,
                _of: PhantomData,
            },
            move |__args2: *const T,
                  __args2_2: *mut V|
                  -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = Self::__construct_node_2::<V, W>(this, __args2, __args2_2)
                );
                let r = Self::__node_insert_unique_hash_node(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_2<_Args0: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: _Args0,
        __args_2: *mut U,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __priority_tag_1: TryKeyExtractionImplEmplaceUniqueClosureClosureWithArg1<
                T,
                U,
                hash<T>,
                equal_to<T>,
                ZoneAllocator<pair<T, U>>,
                _Args0,
                _Args1,
                Self,
                _Args0,
                *mut U,
                _Args0,
                *mut U,
                pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>,
                HashTableEmplaceUniqueClosure_2<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
                    ZoneAllocator<pair<T, U>>,
                    _Args0,
                    _Args1,
                    Self,
                >,
            >,
        Self: ConstructNode<_Args0, U, T, _Args1>,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>: hashing::Call<*const pair<T, U>, ()>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>:
            small_map::Call<*const pair<T, U>, *const pair<T, U>>,
    {
        __try_key_extraction_2::<
            T,
            _Args0,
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
            _Args0,
            *mut U,
            _Args0,
            *mut U,
        >(
            HashTableEmplaceUniqueClosure_2::<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
                ZoneAllocator<pair<T, U>>,
                _Args0,
                _Args1,
                HashTableZoneAllocator<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
                    pair<T, U>,
                >,
            > {
                this_: this,
                _of: PhantomData,
            },
            move |__args2: _Args0,
                  __args2_2: *mut U|
                  -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = <Self as ConstructNode<_Args0, U, T, _Args1>>::__construct_node(this, __args2, __args2_2)
                );
                let r = Self::__node_insert_unique(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_tuple_2<_Args1: Copy, V: Copy>(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                *mut ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                _Args1,
                tuple_0,
                V,
            >,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>: hashing::Call<pair<T, U>, ()>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, U>, pair<T, U>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<
            _Args1,
            T,
            U,
            *mut ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            tuple_0,
            V,
        >(unique_ptr_2::deref(&raw const h), /* hash = */ 0, na, *__args, *__args_2, *__args_3);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            <__unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>> as hashing::Call<pair<T, U>, ()>>::call(
                *Self::hash_function_mut(this),
                *__hash_node::__get_value(unique_ptr_2::arrow(&raw const h)),
            );
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_2<V: Copy, W: Copy>(
        this: *mut Self,
        __args: *const T,
        __args_2: *mut V,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        *mut pair<T, U>: memory::ConstructAt<T, V, *const T, *mut W>,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>: hashing::Call<pair<T, U>, ()>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, U>, pair<T, U>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<
            *const T,
            *mut W,
            __hash_value_type<T, U>,
            T,
            U,
            *mut ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            T,
            V,
            ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
        >(unique_ptr_2::deref(&raw const h), /* hash = */ 0, na, *__args, *__args_2);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            <__unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>> as hashing::Call<pair<T, U>, ()>>::call(
                *Self::hash_function_mut(this),
                *__hash_node::__get_value(unique_ptr_2::arrow(&raw const h)),
            );
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_piecewise_construct_t<_Args1: Copy, V: Copy>(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                *mut ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                _Args1,
                tuple_0,
                V,
            >,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, U>, pair<T, U>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_with_5_args::<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            usize,
            *mut ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            piecewise_construct_t,
            _Args1,
            tuple_0,
            V,
        >(unique_ptr_2::deref(&raw const h), /* hash = */ __hash, na, *__args, *__args_2, *__args_3);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_usize<V: Copy, W: Copy>(
        this: *mut Self,
        __hash: usize,
        __args: *const T,
        __args_2: *mut V,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        *mut pair<T, U>: memory::ConstructAt<T, V, *const T, *mut W>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, U>, pair<T, U>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_usize::<
            *const T,
            *mut W,
            T,
            U,
            *mut ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            T,
            V,
            ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
        >(unique_ptr_2::deref(&raw const h), /* hash = */ __hash, na, *__args, *__args_2);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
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
    pub unsafe fn __emplace_unique_tuple_tuple_2<_Args1: Copy, X: Copy>(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, W>,
            __unordered_map_equal<T, pair<T, U>, W, V>,
            allocator<pair<T, U>>,
            _Args1,
            tuple_0,
            Self,
        >: TryKeyExtractionPiecewiseConstructT<piecewise_construct_t, _Args1, tuple_0, T, U, _Args1, tuple_0, X>,
        *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                _Args1,
                tuple_0,
                X,
            >,
        __unordered_map_hasher<T, pair<T, U>, V, W>: hashing::Call<pair<T, U>, ()>,
        __unordered_map_equal<T, pair<T, U>, W, V>: small_map::Call<pair<T, U>, pair<T, U>>,
    {
        <HashTableEmplaceUniqueClosureTuple<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, W>, __unordered_map_equal<T, pair<T, U>, W, V>, allocator<pair<T, U>>, _Args1, tuple_0, Self> as TryKeyExtractionPiecewiseConstructT<piecewise_construct_t, _Args1, tuple_0, T, U, _Args1, tuple_0, X>>::__try_key_extraction(HashTableEmplaceUniqueClosureTuple::<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, W>, __unordered_map_equal<T, pair<T, U>, W, V>, allocator<pair<T, U>>, _Args1, tuple_0, __hash_table<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, W>, __unordered_map_equal<T, pair<T, U>, W, V>, pair<T, U>>> { this_: this, _of: PhantomData }, move |__args2: piecewise_construct_t, __args2_2: _Args1, __args2_3: tuple_0| -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool> {
            rt::scoped!(unique_ptr_2<__hash_node<__hash_value_type<T, U>, pair<T, U>>, __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>, h = Self::__construct_node_tuple_tuple_2::<_Args1, X>(this, __args2, __args2_2, __args2_3));
            let r = Self::__node_insert_unique_hash_node(this, unique_ptr_2::get(&raw const h));
            if r.second {
                unique_ptr_2::release(&raw mut h);
            }
            r
        }, __args, __args_2, __args_3)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_3<_Args0: Copy, _Args1: Copy, X: Copy>(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut X,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, W>: hashing::Call<T, ()> + hashing::Call<pair<T, U>, ()>,
        __unordered_map_equal<T, pair<T, U>, W, V>:
            small_map::Call<pair<T, U>, T> + small_map::Call<pair<T, U>, pair<T, U>>,
        *mut pair<T, U>: memory::ConstructAt<T, X, _Args0, _Args1>,
    {
        __try_key_extraction_4::<T, _Args0, _Args1, U, V, W, X>(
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
                this_: this,
                _of: PhantomData,
            },
            move |__args2: T,
                  __args2_2: X|
                  -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = Self::__construct_node_2::<_Args0, _Args1, T, X>(this, __args2, __args2_2)
                );
                let r = Self::__node_insert_unique_hash_node(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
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
            __bucket_list: UniquePtrArray::new(),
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

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_tuple_tuple_2<_Args1: Copy, X: Copy>(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: _Args1,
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
        *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                _Args1,
                tuple_0,
                X,
            >,
        __unordered_map_hasher<T, pair<T, U>, V, W>: hashing::Call<pair<T, U>, ()>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, U>, pair<T, U>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<
            _Args1,
            T,
            U,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            tuple_0,
            X,
        >(unique_ptr_2::deref(&raw const h), /* hash = */ 0, *na, __args, __args_2, __args_3);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            <__unordered_map_hasher<T, pair<T, U>, V, W> as hashing::Call<pair<T, U>, ()>>::call(
                *Self::hash_function_mut(this),
                *__hash_node::__get_value(unique_ptr_2::arrow(&raw const h)),
            );
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_2<_Args0: Copy, _Args1: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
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
        *mut pair<T, U>: memory::ConstructAt<X, Y, _Args0, _Args1>,
        __unordered_map_hasher<T, pair<T, U>, V, W>: hashing::Call<pair<T, U>, ()>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, U>, pair<T, U>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<
            _Args0,
            _Args1,
            __hash_value_type<T, U>,
            T,
            U,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            X,
            Y,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
        >(unique_ptr_2::deref(&raw const h), /* hash = */ 0, *na, __args, __args_2);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            <__unordered_map_hasher<T, pair<T, U>, V, W> as hashing::Call<pair<T, U>, ()>>::call(
                *Self::hash_function_mut(this),
                *__hash_node::__get_value(unique_ptr_2::arrow(&raw const h)),
            );
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_tuple_tuple<_Args1: Copy>(
        this: *mut Self,
        __args: piecewise_construct_t,
        __args_2: _Args1,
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
        *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                _Args1,
                tuple_0,
                (),
            >,
        __unordered_map_hasher<T, pair<T, U>, V, W>: hashing::Call<*const pair<T, U>, ()>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, U>, pair<T, U>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<
            _Args1,
            T,
            U,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            tuple_0,
            (),
        >(unique_ptr_2::deref(&raw const h), /* hash = */ 0, *na, __args, __args_2, __args_3);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            <__unordered_map_hasher<T, pair<T, U>, V, W> as hashing::Call<*const pair<T, U>, ()>>::call(
                *Self::hash_function_mut(this),
                __hash_node::__get_value(unique_ptr_2::arrow(&raw const h)),
            );
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_hash_tuple_tuple<_Args1: Copy, X: Copy>(
        this: *mut Self,
        __hash: usize,
        __args: piecewise_construct_t,
        __args_2: _Args1,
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
        *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                _Args1,
                tuple_0,
                X,
            >,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, U>, pair<T, U>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_with_5_args::<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            usize,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            piecewise_construct_t,
            _Args1,
            tuple_0,
            X,
        >(unique_ptr_2::deref(&raw const h), /* hash = */ __hash, *na, __args, __args_2, __args_3);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_hash_usize<_Args0: Copy, _Args1: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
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
        *mut pair<T, U>: memory::ConstructAt<X, Y, _Args0, _Args1>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, U>, pair<T, U>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_usize::<
            _Args0,
            _Args1,
            T,
            U,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            X,
            Y,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
        >(unique_ptr_2::deref(&raw const h), /* hash = */ __hash, *na, __args, __args_2);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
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
    pub unsafe fn __emplace_unique_tuple<_Args1: Copy, _Args2: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut _Args2,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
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
            _Args1,
            _Args2,
            Self,
        >: TryKeyExtractionPiecewiseConstructT<
                *const piecewise_construct_t,
                *mut _Args1,
                *mut _Args2,
                T,
                U,
                _Args1,
                _Args2,
                W,
            >,
        *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                _Args1,
                _Args2,
                X,
            >,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: hashing::Call<*const pair<T, U>, ()>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>: small_map::Call<*const pair<T, U>, *const pair<T, U>>,
    {
        <HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            allocator<pair<T, U>>,
            _Args1,
            _Args2,
            Self,
        > as TryKeyExtractionPiecewiseConstructT<
            *const piecewise_construct_t,
            *mut _Args1,
            *mut _Args2,
            T,
            U,
            _Args1,
            _Args2,
            W,
        >>::__try_key_extraction(
            HashTableEmplaceUniqueClosureTuple::<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                allocator<pair<T, U>>,
                _Args1,
                _Args2,
                __hash_table<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                    pair<T, U>,
                >,
            > {
                this_: this,
                _of: PhantomData,
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut _Args1,
                  __args2_3: *mut _Args2|
                  -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = Self::__construct_node_tuple::<_Args1, _Args2, X>(this, __args2, __args2_2, __args2_3)
                );
                let r = Self::__node_insert_unique(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_tuple_tuple<_Args1: Copy>(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        __priority_tag_1: TryKeyExtractionImplEmplaceUniqueClosureWithPc<
                HashTableEmplaceUniqueClosureTuple<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                    allocator<pair<T, U>>,
                    _Args1,
                    tuple_0,
                    Self,
                >,
                HashTableEmplaceUniqueClosureTupleTuple<
                    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                    _Args1,
                    T,
                    U,
                >,
                _Args1,
                __hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                T,
                pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>,
                (),
                (),
            >,
    {
        __try_key_extraction_emplace_unique_closure_tuple::<
            T,
            HashTableEmplaceUniqueClosureTuple<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                allocator<pair<T, U>>,
                _Args1,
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
                _Args1,
                T,
                U,
            >,
            _Args1,
            __hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            (),
            (),
        >(
            HashTableEmplaceUniqueClosureTuple::<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                allocator<pair<T, U>>,
                _Args1,
                tuple_0,
                __hash_table<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                    pair<T, U>,
                >,
            > {
                this_: this,
                _of: PhantomData,
            },
            HashTableEmplaceUniqueClosureTupleTuple::<
                __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                _Args1,
                T,
                U,
            > {
                this_: this,
                _of: PhantomData,
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_tuple_tuple_5(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const T>,
        __args_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: hashing::Call<T, ()> + hashing::Call<pair<T, U>, ()>,
        equal_to<T>: small_map::Call<T, T>,
        *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                tuple_1<*const T>,
                tuple_0,
                (),
            >,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>: small_map::Call<pair<T, U>, pair<T, U>>,
    {
        __try_key_extraction_piecewise_construct_t_tuple_tuple_2::<T, U, V>(
            HashTableEmplaceUniqueClosureTuple::<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                allocator<pair<T, U>>,
                tuple_1<*const T>,
                tuple_0,
                __hash_table<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                    pair<T, U>,
                >,
            > {
                this_: this,
                _of: PhantomData,
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const T>,
                  __args2_3: *mut tuple_0|
                  -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = Self::__construct_node_tuple_tuple_3(this, __args2, __args2_2, __args2_3)
                );
                let r = Self::__node_insert_unique_hash_node(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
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
    pub unsafe fn __emplace_unique_pair(
        this: *mut Self,
        __args: *mut pair<T, U>,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: hashing::Call<T, ()> + hashing::Call<pair<T, U>, ()>,
        equal_to<T>: small_map::Call<T, T>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>: small_map::Call<pair<T, U>, pair<T, U>>,
    {
        __try_key_extraction_pair_3::<T, U, V>(HashTableEmplaceUniqueClosure::<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>, __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>, allocator<pair<T, U>>, pair<T, U>, __hash_table<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>, __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>, pair<T, U>>> { this_: this, _of: PhantomData }, move |__args2: pair<T, U>| -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool> {
            rt::scoped!(unique_ptr_2<__hash_node<__hash_value_type<T, U>, pair<T, U>>, __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>, h = Self::__construct_node_pair(this, __args2));
            let r = Self::__node_insert_unique_hash_node(this, unique_ptr_2::get(&raw const h));
            if r.second {
                unique_ptr_2::release(&raw mut h);
            }
            r
        }, __args)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_pair_2(
        this: *mut Self,
        __args: *mut pair<T, U>,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: hashing::Call<T, ()> + hashing::Call<pair<T, U>, ()>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>:
            small_map::Call<pair<T, U>, T> + small_map::Call<pair<T, U>, pair<T, U>>,
        Self: ConstructNodeHash<*mut pair<T, U>, __hash_value_type<T, U>, pair<T, U>, pair<T, U>>,
        *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>: ConstructAt<
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                *mut pair<T, U>,
                *mut allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                pair<T, U>,
            >,
    {
        __try_key_extraction_pair_4::<T, U, V>(HashTableEmplaceUniqueClosure::<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>, __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>, allocator<pair<T, U>>, pair<T, U>, __hash_table<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>, __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>, pair<T, U>>> { this_: this, _of: PhantomData }, move |__args2: *mut pair<T, U>| -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool> {
            rt::scoped!(unique_ptr_2<__hash_node<__hash_value_type<T, U>, pair<T, U>>, __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>, h = Self::__construct_node::<pair<T, U>, *mut pair<T, U>>(this, __args2));
            let r = Self::__node_insert_unique_hash_node(this, unique_ptr_2::get(&raw const h));
            if r.second {
                unique_ptr_2::release(&raw mut h);
            }
            r
        }, __args)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_tuple_tuple_4<_Args1: Copy>(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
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
            _Args1,
            tuple_0,
            Self,
        >: TryKeyExtractionPiecewiseConstructTJsDispatchHandle<_Args1, tuple_0, T, U>,
        *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                _Args1,
                tuple_0,
                (),
            >,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: hashing::Call<*const pair<T, U>, ()>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>: small_map::Call<pair<T, U>, pair<T, U>>,
    {
        <HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            allocator<pair<T, U>>,
            _Args1,
            tuple_0,
            Self,
        > as TryKeyExtractionPiecewiseConstructTJsDispatchHandle<_Args1, tuple_0, T, U>>::__try_key_extraction(
            HashTableEmplaceUniqueClosureTuple::<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                allocator<pair<T, U>>,
                _Args1,
                tuple_0,
                __hash_table<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                    pair<T, U>,
                >,
            > {
                this_: this,
                _of: PhantomData,
            },
            move |__args2: piecewise_construct_t,
                  __args2_2: _Args1,
                  __args2_3: tuple_0|
                  -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = Self::__construct_node_tuple_tuple::<_Args1>(this, __args2, __args2_2, __args2_3)
                );
                let r = Self::__node_insert_unique_hash_value_type(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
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
    pub unsafe fn __emplace_unique_move<_Args0: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: _Args0,
        __args_2: *mut _Args1,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __priority_tag_0: TryKeyExtractionImplEmplaceUniqueClosureWithWithoutKeyWasmCode<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                T,
                U,
                _Args0,
                _Args1,
                _Args0,
                *mut _Args1,
                T,
                pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>,
                HashTableEmplaceUniqueClosure_2<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                    allocator<pair<T, U>>,
                    _Args0,
                    _Args1,
                    Self,
                >,
            >,
        Self: ConstructNodeWasmCode<_Args0, _Args1, T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: hashing::Call<*const pair<T, U>, ()>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>: small_map::Call<*const pair<T, U>, *const pair<T, U>>,
    {
        __try_key_extraction_3::<
            T,
            _Args0,
            _Args1,
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            T,
            U,
            _Args0,
            *mut _Args1,
        >(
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
                this_: this,
                _of: PhantomData,
            },
            move |__args2: _Args0,
                  __args2_2: *mut _Args1|
                  -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = <Self as ConstructNodeWasmCode<_Args0, _Args1, T, U>>::__construct_node(
                        this, __args2, __args2_2
                    )
                );
                let r = Self::__node_insert_unique(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __deallocate_node_hash_value_type_2(
        this: *mut Self,
        __nd: *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>,
    ) where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        let alloc_ = Self::__node_alloc_mut(this);
        allocator_traits::destroy_pair_2(*alloc_, __hash_node::__get_value(__nd));
        __destroy_at::<__hash_node<__hash_value_type<T, U>, pair<T, U>>, (), (), 0>(__nd);
        allocator_traits::deallocate(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_hash_value_type_3(
        this: *mut Self,
        __nd: *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>,
    ) where
        U: Dtor<(), (), (), 0, 0, 0>,
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        let alloc_ = Self::__node_alloc_mut(this);
        allocator_traits::destroy_pair(*alloc_, __hash_node::__get_value(__nd));
        __destroy_at::<__hash_node<__hash_value_type<T, U>, pair<T, U>>, (), (), 0>(__nd);
        allocator_traits::deallocate(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_hash_value_type(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>,
    ) where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_hash_value_type_2(this, __hash_node_base::__upcast(__np));
            __np = next;
        }
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_hash_value_type_2(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>,
    ) where
        U: Dtor<(), (), (), 0, 0, 0>,
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_hash_value_type_3(this, __hash_node_base::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn destroy_6(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__deallocate_node_list_hash_value_type(this, (*this).__first_node.__next);
        UniquePtrArray::destroy_2(&raw mut (*this).__bucket_list);
    }

    pub unsafe fn destroy_7(this: *mut Self)
    where
        U: Dtor<(), (), (), 0, 0, 0>,
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__deallocate_node_list_hash_value_type_2(this, (*this).__first_node.__next);
        UniquePtrArray::destroy_2(&raw mut (*this).__bucket_list);
    }

    pub unsafe fn __move_assign(this: *mut Self, __u: *mut Self, p2: false_type)
    where
        Self: Clear,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: AssignMove,
    {
        <Self as Clear>::clear(this);
        UniquePtrArray::<
            __bucket_list_deallocator<
                allocator<*mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
            >,
            *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>,
        >::reset_with_ptr(
            &raw mut (*this).__bucket_list, UniquePtrArray::release(&raw mut (*__u).__bucket_list)
        );
        *__bucket_list_deallocator::size_mut(UniquePtrArray::get_deleter_mut(&raw mut (*this).__bucket_list)) =
            *__bucket_list_deallocator::size_mut(UniquePtrArray::get_deleter_mut(&raw mut (*__u).__bucket_list));
        *__bucket_list_deallocator::size_mut(UniquePtrArray::get_deleter_mut(&raw mut (*__u).__bucket_list)) = 0;
        Self::__move_assign_alloc(this, __u);
        *Self::size_mut(this) = *Self::size_mut(__u);
        <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as AssignMove>::assign_move(
            Self::hash_function_mut(this),
            Self::hash_function_mut(__u),
        );
        *Self::max_load_factor_mut(this) = *Self::max_load_factor_mut(__u);
        __unordered_map_equal::assign_move(Self::key_eq_mut(this), Self::key_eq_mut(__u));
        (*this).__first_node.__next = (*__u).__first_node.__next;
        if *Self::size_mut(this) > 0 {
            *UniquePtrArray::index(
                &raw const (*this).__bucket_list,
                __constrain_hash_2(__hash_node_base::__hash((*this).__first_node.__next), Self::bucket_count(this)),
            ) = __hash_node_base::__ptr(&raw mut (*this).__first_node);
            (*__u).__first_node.__next = ptr::null_mut();
            *Self::size_mut(__u) = 0;
        }
    }

    pub unsafe fn clear_3(this: *mut Self)
    where
        U: Dtor<(), (), (), 0, 0, 0>,
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        if *Self::size_mut(this) > 0 {
            Self::__deallocate_node_list_hash_value_type_2(this, (*this).__first_node.__next);
            (*this).__first_node.__next = ptr::null_mut();
            let bc = Self::bucket_count(this);
            for __i in 0..bc {
                *UniquePtrArray::index(&raw const (*this).__bucket_list, __i) = ptr::null_mut();
            }
            *Self::size_mut(this) = 0;
        }
    }

    pub unsafe fn __node_insert_unique_hash_value_type(
        this: *mut Self,
        __nd: *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: hashing::Call<*const pair<T, U>, ()>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>: small_map::Call<pair<T, U>, pair<T, U>>,
    {
        (*__nd).__hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as hashing::Call<
            *const pair<T, U>,
            (),
        >>::call(*Self::hash_function_mut(this), __hash_node::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::__hash(
                __nd as *const __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            ),
            __hash_node::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::__ptr(
                __nd as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_tuple<_Args1: Copy, _Args2: Copy, W: Copy>(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut _Args2,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                _Args1,
                _Args2,
                W,
            >,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: hashing::Call<*const pair<T, U>, ()>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, U>, pair<T, U>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<
            _Args1,
            T,
            U,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            _Args2,
            W,
        >(unique_ptr_2::deref(&raw const h), /* hash = */ 0, *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as hashing::Call<*const pair<T, U>, ()>>::call(
                *Self::hash_function_mut(this),
                __hash_node::__get_value(unique_ptr_2::arrow(&raw const h)),
            );
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_tuple_tuple_3(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const T>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                tuple_1<*const T>,
                tuple_0,
                (),
            >,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: hashing::Call<pair<T, U>, ()>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, U>, pair<T, U>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<
            tuple_1<*const T>,
            T,
            U,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            tuple_0,
            (),
        >(unique_ptr_2::deref(&raw const h), /* hash = */ 0, *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as hashing::Call<pair<T, U>, ()>>::call(
                *Self::hash_function_mut(this),
                *__hash_node::__get_value(unique_ptr_2::arrow(&raw const h)),
            );
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_ref<_Args1: Copy, W: Copy>(
        this: *mut Self,
        __args: *mut W,
        __args_2: *mut _Args1,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        *mut pair<T, U>: memory::ConstructAt<W, *mut _Args1, *mut W, _Args1>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: hashing::Call<*const pair<T, U>, ()>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, U>, pair<T, U>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<
            *mut W,
            _Args1,
            __hash_value_type<T, U>,
            T,
            U,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            W,
            *mut _Args1,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
        >(unique_ptr_2::deref(&raw const h), /* hash = */ 0, *na, *__args, __args_2);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as hashing::Call<*const pair<T, U>, ()>>::call(
                *Self::hash_function_mut(this),
                __hash_node::__get_value(unique_ptr_2::arrow(&raw const h)),
            );
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_pair(
        this: *mut Self,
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
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: hashing::Call<pair<T, U>, ()>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, U>, pair<T, U>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_value_type::<_, _, _, _, allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ 0,
            *na,
            __args,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as hashing::Call<pair<T, U>, ()>>::call(
                *Self::hash_function_mut(this),
                *__hash_node::__get_value(unique_ptr_2::arrow(&raw const h)),
            );
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_3<_Args0: Copy, _Args1: Copy, W: Copy, X: Copy>(
        this: *mut Self,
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
        *mut pair<T, U>: memory::ConstructAt<W, X, _Args0, _Args1>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: hashing::Call<*const pair<T, U>, ()>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, U>, pair<T, U>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<
            _Args0,
            _Args1,
            __hash_value_type<T, U>,
            T,
            U,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            W,
            X,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
        >(unique_ptr_2::deref(&raw const h), /* hash = */ 0, *na, __args, __args_2);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as hashing::Call<*const pair<T, U>, ()>>::call(
                *Self::hash_function_mut(this),
                __hash_node::__get_value(unique_ptr_2::arrow(&raw const h)),
            );
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_hash_2<_Args1: Copy, _Args2: Copy, W: Copy>(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut _Args2,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                _Args1,
                _Args2,
                W,
            >,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, U>, pair<T, U>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_with_5_args::<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            usize,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            piecewise_construct_t,
            _Args1,
            _Args2,
            W,
        >(unique_ptr_2::deref(&raw const h), /* hash = */ __hash, *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_hash_pair<W: Copy>(
        this: *mut Self,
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
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, U>, pair<T, U>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_hash_value_type::<_, _, _, _, allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            __args,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_hash_pair_2(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair<T, U>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        U: NewWithZone<*mut U, (), false, (), (), false>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, U>, pair<T, U>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_allocator(unique_ptr_2::deref(&raw const h), /* hash = */ __hash, *na, __args);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn __construct_node_hash_tuple_tuple_2<_Args1: Copy>(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __hash_node<__hash_value_type<T, U>, pair<T, U>>:
            ConstructWithHashExpression<_Args1, allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    {
        let na: *mut allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>> = Self::__node_alloc_mut(this);
        let mut h: unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        > = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate_allocator(na, 1), __hash_node_destructor::new(na, false)
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref::<__hash_node<__hash_value_type<T, U>, pair<T, U>>, _, _, _, _, _, _, _, _>(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy>
    __hash_table<
        __hash_value_type<*const T, U>,
        __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>,
        __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, HashPtr<*const T>>,
        pair<*const T, U>,
    >
{
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __emplace_unique_ptr(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const *const T>,
        __args_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>>,
        >: rt::Destroy,
        equal_to<*const T>: small_map::Call<*const T, *const T>,
        __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>: ConstructWithHashExpression<
                tuple_1<*const *const T>,
                allocator<__hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>,
            >,
    {
        __try_key_extraction_emplace_unique_closure_ptr::<T, U>(
            HashTableEmplaceUniqueClosureTuple::<
                __hash_value_type<*const T, U>,
                __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>,
                __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, HashPtr<*const T>>,
                allocator<pair<*const T, U>>,
                tuple_1<*const *const T>,
                tuple_0,
                __hash_table<
                    __hash_value_type<*const T, U>,
                    __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>,
                    __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, HashPtr<*const T>>,
                    pair<*const T, U>,
                >,
            > {
                this_: this,
                _of: PhantomData,
            },
            HashTableEmplaceUniqueClosureTupleTuple::<
                __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>,
                __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, HashPtr<*const T>>,
                tuple_1<*const *const T>,
                *const T,
                U,
            > {
                this_: this,
                _of: PhantomData,
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn __construct_node_hash_tuple_tuple_3<_Args1: Copy>(
        this: *mut Self,
        __hash: usize,
        __args: piecewise_construct_t,
        __args_2: _Args1,
        __args_3: tuple_0,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>>,
        >: rt::Destroy,
        __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>: ConstructWithHashExpression<
                _Args1,
                allocator<__hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>,
            >,
    {
        let na: *mut allocator<__hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>> =
            Self::__node_alloc_mut(this);
        let mut h: unique_ptr_2<
            __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>>,
        > = <unique_ptr_2<
            __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate_allocator(na, 1), __hash_node_destructor::new(na, false)
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref::<__hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>, _, _, _, _, _, _, _, _>(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            __args,
            __args_2,
            __args_3,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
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
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut _Args1,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, _Args1>, U, equal_to<T>>:
            hashing::Call<T, ()> + hashing::Call<*const pair<T, _Args1>, ()>,
        equal_to<T>: small_map::Call<T, T>,
        Self: ConstructNodeHashWasmCode<T, _Args1, _Args1, *mut T, _Args1>,
        *mut pair<T, _Args1>: memory::ConstructAt<T, *mut _Args1, *mut T, _Args1>,
        __unordered_map_equal<T, pair<T, _Args1>, equal_to<T>, U>:
            small_map::Call<*const pair<T, _Args1>, *const pair<T, _Args1>>,
    {
        __try_key_extraction_2::<T, *mut T, _Args1, _Args1, U, equal_to<T>, allocator<pair<T, _Args1>>, __hash_table<__hash_value_type<T, _Args1>, __unordered_map_hasher<T, pair<T, _Args1>, U, equal_to<T>>, __unordered_map_equal<T, pair<T, _Args1>, equal_to<T>, U>, pair<T, _Args1>>, *mut T, *mut _Args1, *mut T, *mut _Args1>(HashTableEmplaceUniqueClosure_2::<__hash_value_type<T, _Args1>, __unordered_map_hasher<T, pair<T, _Args1>, U, equal_to<T>>, __unordered_map_equal<T, pair<T, _Args1>, equal_to<T>, U>, allocator<pair<T, _Args1>>, *mut T, _Args1, __hash_table<__hash_value_type<T, _Args1>, __unordered_map_hasher<T, pair<T, _Args1>, U, equal_to<T>>, __unordered_map_equal<T, pair<T, _Args1>, equal_to<T>, U>, pair<T, _Args1>>> { this_: this, _of: PhantomData }, move |__args2: *mut T, __args2_2: *mut _Args1| -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>, bool> {
            rt::scoped!(unique_ptr_2<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>, __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>>>, h = Self::__construct_node_ref::<_Args1, T>(this, __args2, __args2_2));
            let r = Self::__node_insert_unique(this, unique_ptr_2::get(&raw const h));
            if r.second {
                unique_ptr_2::release(&raw mut h);
            }
            r
        }, __args, __args_2)
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_hash_usize_move<V: Copy>(
        this: *mut Self,
        __hash: usize,
        __args: *mut T,
        __args_2: *mut _Args1,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>>,
        >: rt::Destroy,
        *mut pair<T, _Args1>: memory::ConstructAt<T, *mut _Args1, *mut V, _Args1>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_usize::<
            *mut V,
            _Args1,
            T,
            _Args1,
            allocator<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>,
            T,
            *mut _Args1,
            allocator<__hash_node<__hash_value_type<T, _Args1>, pair<T, _Args1>>>,
        >(unique_ptr_2::deref(&raw const h), /* hash = */ __hash, *na, *__args, __args_2);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl<T: Copy, U: Copy, V: Copy>
    __hash_table<
        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
        __unordered_map_hasher<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, V, equal_to<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, equal_to<*mut T>, V>,
        pair<*mut T, unique_ptr<U, default_delete<U>>>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_unique_ptr<W: Copy>(
        this: *mut Self,
        __args: *mut *mut T,
        __args_2: *mut unique_ptr<U, default_delete<U>>,
    ) -> pair<
        __hash_iterator<
            *mut __hash_node<
                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
            >,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __hash_node<
                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                        pair<*mut T, unique_ptr<U, default_delete<U>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
        __unordered_map_hasher<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, V, equal_to<*mut T>>:
            hashing::Call<*mut T, ()> + hashing::Call<pair<*mut T, unique_ptr<U, default_delete<U>>>, ()>,
    {
        __try_key_extraction_unique_ptr::<T, U, V, W>(
            HashTableEmplaceUniqueClosure_2::<
                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                __unordered_map_hasher<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, V, equal_to<*mut T>>,
                __unordered_map_equal<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, equal_to<*mut T>, V>,
                allocator<pair<*mut T, unique_ptr<U, default_delete<U>>>>,
                *mut W,
                unique_ptr<U, default_delete<U>>,
                __hash_table<
                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                    __unordered_map_hasher<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, V, equal_to<*mut T>>,
                    __unordered_map_equal<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, equal_to<*mut T>, V>,
                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                >,
            > {
                this_: this,
                _of: PhantomData,
            },
            move |__args2: *mut *mut T,
                  __args2_2: *mut unique_ptr<U, default_delete<U>>|
                  -> pair<
                __hash_iterator<
                    *mut __hash_node<
                        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                        pair<*mut T, unique_ptr<U, default_delete<U>>>,
                    >,
                >,
                bool,
            > {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<
                            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                        >,
                        __hash_node_destructor<
                            allocator<
                                __hash_node<
                                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                >,
                            >,
                        >,
                    >,
                    h = Self::__construct_node_unique_ptr::<T, W>(this, __args2, __args2_2)
                );
                let r = Self::__node_insert_unique_hash_node(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
            __args_2,
        )
    }
}

#[cfg(feature = "v8")]
impl HashTableI32Map {
    #[inline]
    pub unsafe fn __emplace_unique_tuple_tuple_3<_Args1: Copy, T: Copy>(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut HashNodeI32Map>, bool>
    where
        __priority_tag_1: TryKeyExtractionImplEmplaceUniqueClosureClosureWithPc<
                i32,
                MapV8InspectorSessionImpl,
                functional::hash<i32>,
                equal_to<i32>,
                allocator<pair<i32, MapV8InspectorSessionImpl>>,
                _Args1,
                tuple_0,
                Self,
                *const piecewise_construct_t,
                *mut _Args1,
                *mut tuple_0,
                pair<__hash_iterator<*mut HashNodeI32Map>, bool>,
                HashTableEmplaceUniqueClosureTuple<
                    __hash_value_type<i32, MapV8InspectorSessionImpl>,
                    UnorderedMapHasherI32Map,
                    UnorderedMapEqualI32Map,
                    allocator<pair<i32, MapV8InspectorSessionImpl>>,
                    _Args1,
                    tuple_0,
                    Self,
                >,
                T,
            >,
        pair<i32, MapV8InspectorSessionImpl>: ConstructWithPiecewiseConstructT<_Args1, T>,
    {
        __try_key_extraction_piecewise_construct_t_tuple::<
            i32,
            _Args1,
            tuple_0,
            MapV8InspectorSessionImpl,
            functional::hash<i32>,
            equal_to<i32>,
            allocator<pair<i32, MapV8InspectorSessionImpl>>,
            HashTableI32Map,
            *const piecewise_construct_t,
            *mut _Args1,
            *mut tuple_0,
            T,
        >(
            HashTableEmplaceUniqueClosureTuple::<
                __hash_value_type<i32, MapV8InspectorSessionImpl>,
                UnorderedMapHasherI32Map,
                UnorderedMapEqualI32Map,
                allocator<pair<i32, MapV8InspectorSessionImpl>>,
                _Args1,
                tuple_0,
                Self,
            > {
                this_: this,
                _of: PhantomData,
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut _Args1,
                  __args2_3: *mut tuple_0|
                  -> pair<__hash_iterator<*mut HashNodeI32Map>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeI32Map, __hash_node_destructor<allocator<HashNodeI32Map>>>, h = Self::__construct_node_tuple_tuple_4::<_, T>(this, __args2, __args2_2, __args2_3));
                let r = Self::__node_insert_unique(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    pub unsafe fn __construct_node_tuple_tuple_4<_Args1: Copy, T: Copy>(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodeI32Map, __hash_node_destructor<allocator<HashNodeI32Map>>>
    where
        pair<i32, MapV8InspectorSessionImpl>: ConstructWithPiecewiseConstructT<_Args1, T>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeI32Map, __hash_node_destructor<allocator<HashNodeI32Map>>>>::with_ptr_move(
            allocator_traits::allocate::<HashNodeI32Map>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_hash_value_type::<_, T>(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ 0,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call(HashNodeI32Map::__get_value(unique_ptr_2::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_tuple_tuple_3<_Args1: Copy, T: Copy>(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodeI32Map, __hash_node_destructor<allocator<HashNodeI32Map>>>
    where
        pair<i32, MapV8InspectorSessionImpl>: ConstructWithPiecewiseConstructT<_Args1, T>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<HashNodeI32Map, __hash_node_destructor<allocator<HashNodeI32Map>>>>::with_ptr_move(
            allocator_traits::allocate::<HashNodeI32Map>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_i32::<_, T>(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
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
    pub unsafe fn __emplace_unique_shared_ptr_ref(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut shared_ptr<U>,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, weak_ptr<U>>, V, W>:
            hashing::Call<T, ()> + hashing::Call<*const pair<T, weak_ptr<U>>, ()>,
        __unordered_map_equal<T, pair<T, weak_ptr<U>>, W, V>:
            CallWithValue<T, weak_ptr<U>> + small_map::Call<*const pair<T, weak_ptr<U>>, *const pair<T, weak_ptr<U>>>,
    {
        __try_key_extraction_2::<
            T,
            *mut T,
            *mut shared_ptr<U>,
            weak_ptr<U>,
            V,
            W,
            allocator<pair<T, weak_ptr<U>>>,
            __hash_table<
                __hash_value_type<T, weak_ptr<U>>,
                __unordered_map_hasher<T, pair<T, weak_ptr<U>>, V, W>,
                __unordered_map_equal<T, pair<T, weak_ptr<U>>, W, V>,
                pair<T, weak_ptr<U>>,
            >,
            *mut T,
            *mut shared_ptr<U>,
            *mut T,
            *mut shared_ptr<U>,
        >(
            HashTableEmplaceUniqueClosure_2::<
                __hash_value_type<T, weak_ptr<U>>,
                __unordered_map_hasher<T, pair<T, weak_ptr<U>>, V, W>,
                __unordered_map_equal<T, pair<T, weak_ptr<U>>, W, V>,
                allocator<pair<T, weak_ptr<U>>>,
                *mut T,
                *mut shared_ptr<U>,
                __hash_table<
                    __hash_value_type<T, weak_ptr<U>>,
                    __unordered_map_hasher<T, pair<T, weak_ptr<U>>, V, W>,
                    __unordered_map_equal<T, pair<T, weak_ptr<U>>, W, V>,
                    pair<T, weak_ptr<U>>,
                >,
            > {
                this_: this,
                _of: PhantomData,
            },
            move |__args2: *mut T,
                  __args2_2: *mut shared_ptr<U>|
                  -> pair<
                __hash_iterator<*mut __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>,
                bool,
            > {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
                        __hash_node_destructor<
                            allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>,
                        >,
                    >,
                    h = Self::__construct_node_shared_ptr_ref(this, __args2, __args2_2)
                );
                let r = Self::__node_insert_unique(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
            __args_2,
        )
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_shared_ptr_ref(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut shared_ptr<U>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, weak_ptr<U>>, V, W>: hashing::Call<*const pair<T, weak_ptr<U>>, ()>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<
            *mut T,
            *mut shared_ptr<U>,
            __hash_value_type<T, weak_ptr<U>>,
            T,
            weak_ptr<U>,
            allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>,
            T,
            shared_ptr<U>,
            allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>,
        >(unique_ptr_2::deref(&raw const h), /* hash = */ 0, *na, *__args, *__args_2);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash = <__unordered_map_hasher<T, pair<T, weak_ptr<U>>, V, W> as hashing::Call<*const pair<T, weak_ptr<U>>, ()>>::call(*Self::hash_function_mut(this), __hash_node::__get_value(unique_ptr_2::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_hash_usize_shared_ptr(
        this: *mut Self,
        __hash: usize,
        __args: *mut T,
        __args_2: *mut shared_ptr<U>,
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
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_usize::<
            *mut T,
            *mut shared_ptr<U>,
            T,
            weak_ptr<U>,
            allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>,
            T,
            shared_ptr<U>,
            allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>,
        >(unique_ptr_2::deref(&raw const h), /* hash = */ __hash, *na, *__args, *__args_2);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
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
        this: *mut Self,
        __args: *mut pair<T, U>,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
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
        >: TryKeyExtractionBlock<T, U>,
        U: Ctor<*mut U, 0, (), (), (), (), (), (), (), (), (), ()>,
        __unordered_map_hasher<T, pair<T, U>, V, W>: hashing::Call<*const pair<T, U>, ()>,
        __unordered_map_equal<T, pair<T, U>, W, V>: small_map::Call<*const pair<T, U>, *const pair<T, U>>,
    {
        <HashTableEmplaceUniqueClosure<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, W>, __unordered_map_equal<T, pair<T, U>, W, V>, ZoneAllocator<pair<T, U>>, pair<T, U>, Self> as TryKeyExtractionBlock<T, U>>::__try_key_extraction(HashTableEmplaceUniqueClosure::<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, W>, __unordered_map_equal<T, pair<T, U>, W, V>, ZoneAllocator<pair<T, U>>, pair<T, U>, HashTableZoneAllocator<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, W>, __unordered_map_equal<T, pair<T, U>, W, V>, pair<T, U>>> { this_: this, _of: PhantomData }, move |__args2: *mut pair<T, U>| -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool> {
            rt::scoped!(unique_ptr_2<__hash_node<__hash_value_type<T, U>, pair<T, U>>, __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>, h = Self::__construct_node_pair_3(this, __args2));
            let r = Self::__node_insert_unique(this, unique_ptr_2::get(&raw const h));
            if r.second {
                unique_ptr_2::release(&raw mut h);
            }
            r
        }, __args)
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair<X: Copy>(
        this: *mut Self,
        __args: *mut pair<T, X>,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, W>: hashing::Call<T, ()> + hashing::Call<pair<T, U>, ()>,
        __unordered_map_equal<T, pair<T, U>, W, V>:
            small_map::Call<pair<T, U>, T> + small_map::Call<pair<T, U>, pair<T, U>>,
        Self: ConstructNodeHashCompilationDependency<*mut pair<T, X>, __hash_value_type<T, U>, pair<T, U>, pair<T, X>>,
        *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>: ConstructAt<
                *mut ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                pair<T, X>,
                *mut ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                pair<T, X>,
            >,
    {
        __try_key_extraction_emplace_unique_closure::<T, _, _, _, _, _, _, *mut pair<T, X>, _, _>(HashTableEmplaceUniqueClosure::<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, W>, __unordered_map_equal<T, pair<T, U>, W, V>, ZoneAllocator<pair<T, U>>, pair<T, X>, HashTableZoneAllocator<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, W>, __unordered_map_equal<T, pair<T, U>, W, V>, pair<T, U>>> { this_: this, _of: PhantomData }, move |__args2: *mut pair<T, X>| -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool> {
            rt::scoped!(unique_ptr_2<__hash_node<__hash_value_type<T, U>, pair<T, U>>, __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>, h = Self::__construct_node_pair_2::<X>(this, __args2));
            let r = Self::__node_insert_unique_hash_node(this, unique_ptr_2::get(&raw const h));
            if r.second {
                unique_ptr_2::release(&raw mut h);
            }
            r
        }, __args)
    }

    #[inline]
    pub unsafe fn __emplace_unique_pair_3(
        this: *mut Self,
        __args: *mut pair<T, U>,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, W>: hashing::Call<*const T, ()> + hashing::Call<*const pair<T, U>, ()>,
        __unordered_map_equal<T, pair<T, U>, W, V>:
            CallWithValue<T, U> + small_map::Call<*const pair<T, U>, *const pair<T, U>>,
    {
        __try_key_extraction_pair_5::<T, U, V, W>(HashTableEmplaceUniqueClosure::<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, W>, __unordered_map_equal<T, pair<T, U>, W, V>, ZoneAllocator<pair<T, U>>, pair<T, U>, HashTableZoneAllocator<__hash_value_type<T, U>, __unordered_map_hasher<T, pair<T, U>, V, W>, __unordered_map_equal<T, pair<T, U>, W, V>, pair<T, U>>> { this_: this, _of: PhantomData }, move |__args2: *mut pair<T, U>| -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool> {
            rt::scoped!(unique_ptr_2<__hash_node<__hash_value_type<T, U>, pair<T, U>>, __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>>, h = Self::__construct_node_pair(this, __args2));
            let r = Self::__node_insert_unique(this, unique_ptr_2::get(&raw const h));
            if r.second {
                unique_ptr_2::release(&raw mut h);
            }
            r
        }, __args)
    }

    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>) {
        __destroy_at::<_, (), (), 0>(__nd);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node(this, __hash_node_base::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn destroy_2(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node.__next);
        UniquePtrArray::destroy_2(&raw mut (*this).__bucket_list);
    }

    pub unsafe fn __node_insert_unique_prepare_pair(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<T, U>,
    ) -> *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>
    where
        __unordered_map_equal<T, pair<T, U>, W, V>: small_map::Call<*const pair<T, U>, *const pair<T, U>>,
    {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::__hash(ndptr), bc) == chash)
                {
                    if __hash_node_base::__hash(ndptr) == __hash
                        && <__unordered_map_equal<T, pair<T, U>, W, V> as small_map::Call<
                            *const pair<T, U>,
                            *const pair<T, U>,
                        >>::call(
                            *Self::key_eq_mut(this),
                            __hash_node::__get_value(__hash_node_base::__upcast(ndptr)),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        ptr::null_mut()
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        __unordered_map_hasher<T, pair<T, U>, V, W>: hashing::Call<*const pair<T, U>, ()>,
        __unordered_map_equal<T, pair<T, U>, W, V>: small_map::Call<*const pair<T, U>, *const pair<T, U>>,
    {
        (*__nd).__hash = <__unordered_map_hasher<T, pair<T, U>, V, W> as hashing::Call<*const pair<T, U>, ()>>::call(
            *Self::hash_function_mut(this),
            __hash_node::__get_value(__nd),
        );
        let mut existing_node = Self::__node_insert_unique_prepare_pair(
            this,
            __hash_node_base::__hash(
                __nd as *const __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            ),
            __hash_node::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::__ptr(
                __nd as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn __construct_node_pair(
        this: *mut Self,
        __args: *mut pair<T, U>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, W>: hashing::Call<*const pair<T, U>, ()>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, U>, pair<T, U>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node::<_, _, _, ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ 0,
            na,
            __args,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            <__unordered_map_hasher<T, pair<T, U>, V, W> as hashing::Call<*const pair<T, U>, ()>>::call(
                *Self::hash_function_mut(this),
                __hash_node::__get_value(unique_ptr_2::arrow(&raw const h)),
            );
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_pair_3(
        this: *mut Self,
        __args: *mut pair<T, U>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        U: Ctor<*mut U, 0, (), (), (), (), (), (), (), (), (), ()>,
        __unordered_map_hasher<T, pair<T, U>, V, W>: hashing::Call<*const pair<T, U>, ()>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, U>, pair<T, U>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_zone_allocator(unique_ptr_2::deref(&raw const h), /* hash = */ 0, na, __args);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            <__unordered_map_hasher<T, pair<T, U>, V, W> as hashing::Call<*const pair<T, U>, ()>>::call(
                *Self::hash_function_mut(this),
                __hash_node::__get_value(unique_ptr_2::arrow(&raw const h)),
            );
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_pair_2<X: Copy>(
        this: *mut Self,
        __args: *mut pair<T, X>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>: ConstructAt<
                *mut ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                pair<T, X>,
                *mut ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                pair<T, X>,
            >,
        __unordered_map_hasher<T, pair<T, U>, V, W>: hashing::Call<pair<T, U>, ()>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, U>, pair<T, U>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        <*mut __hash_node<__hash_value_type<T, U>, pair<T, U>> as ConstructAt<
            *mut ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            pair<T, X>,
            *mut ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            pair<T, X>,
        >>::__construct_at(unique_ptr_2::deref(&raw const h), /* hash = */ 0, na, *__args);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            <__unordered_map_hasher<T, pair<T, U>, V, W> as hashing::Call<pair<T, U>, ()>>::call(
                *Self::hash_function_mut(this),
                *__hash_node::__get_value(unique_ptr_2::arrow(&raw const h)),
            );
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair<T, U>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, U>, pair<T, U>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_hash_node_2::<_, _, _, ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ __hash,
            na,
            __args,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_pair(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair<T, U>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        U: Ctor<*mut U, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, U>, pair<T, U>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_zone_allocator(unique_ptr_2::deref(&raw const h), /* hash = */ __hash, na, __args);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    HashTableZoneAllocator<
        __hash_value_type<T, *mut U>,
        __unordered_map_hasher<T, pair<T, *mut U>, hash<T>, equal_to<T>>,
        __unordered_map_equal<T, pair<T, *mut U>, equal_to<T>, hash<T>>,
        pair<T, *mut U>,
    >
{
    #[inline]
    pub unsafe fn __emplace_unique_tuple_2(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const T>,
        __args_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>>>>,
        >: rt::Destroy,
        HashTableEmplaceUniqueClosureTuple<
            __hash_value_type<T, *mut U>,
            __unordered_map_hasher<T, pair<T, *mut U>, hash<T>, equal_to<T>>,
            __unordered_map_equal<T, pair<T, *mut U>, equal_to<T>, hash<T>>,
            ZoneAllocator<pair<T, *mut U>>,
            tuple_1<*const T>,
            tuple_0,
            Self,
        >: TryKeyExtractionPiecewiseConstructTIsize<T, U>,
        *mut __hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                *mut ZoneAllocator<__hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>>>,
                piecewise_construct_t,
                tuple_1<*const T>,
                tuple_0,
                (),
            >,
        hash<T>: hashing::Call<*const T, ()>,
        __unordered_map_hasher<T, pair<T, *mut U>, hash<T>, equal_to<T>>: hashing::Call<*const pair<T, *mut U>, ()>,
        __unordered_map_equal<T, pair<T, *mut U>, equal_to<T>, hash<T>>:
            small_map::Call<*const pair<T, *mut U>, *const pair<T, *mut U>>,
    {
        <HashTableEmplaceUniqueClosureTuple<__hash_value_type<T, *mut U>, __unordered_map_hasher<T, pair<T, *mut U>, hash<T>, equal_to<T>>, __unordered_map_equal<T, pair<T, *mut U>, equal_to<T>, hash<T>>, ZoneAllocator<pair<T, *mut U>>, tuple_1<*const T>, tuple_0, Self> as TryKeyExtractionPiecewiseConstructTIsize<T, U>>::__try_key_extraction(HashTableEmplaceUniqueClosureTuple::<__hash_value_type<T, *mut U>, __unordered_map_hasher<T, pair<T, *mut U>, hash<T>, equal_to<T>>, __unordered_map_equal<T, pair<T, *mut U>, equal_to<T>, hash<T>>, ZoneAllocator<pair<T, *mut U>>, tuple_1<*const T>, tuple_0, HashTableZoneAllocator<__hash_value_type<T, *mut U>, __unordered_map_hasher<T, pair<T, *mut U>, hash<T>, equal_to<T>>, __unordered_map_equal<T, pair<T, *mut U>, equal_to<T>, hash<T>>, pair<T, *mut U>>> { this_: this, _of: PhantomData }, move |__args2: *const piecewise_construct_t, __args2_2: *mut tuple_1<*const T>, __args2_3: *mut tuple_0| -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>>>, bool> {
            rt::scoped!(unique_ptr_2<__hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>>, __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>>>>>, h = Self::__construct_node_tuple(this, __args2, __args2_2, __args2_3));
            let r = Self::__node_insert_unique(this, unique_ptr_2::get(&raw const h));
            if r.second {
                unique_ptr_2::release(&raw mut h);
            }
            r
        }, __args, __args_2, __args_3)
    }

    pub unsafe fn __construct_node_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const T>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>>>>,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>>>>,
        >: rt::Destroy,
        *mut __hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                *mut ZoneAllocator<__hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>>>,
                piecewise_construct_t,
                tuple_1<*const T>,
                tuple_0,
                (),
            >,
        hash<T>: hashing::Call<*const T, ()>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ptr_ref::<
            tuple_1<*const T>,
            T,
            *mut U,
            *mut ZoneAllocator<__hash_node<__hash_value_type<T, *mut U>, pair<T, *mut U>>>,
            tuple_0,
            (),
        >(unique_ptr_2::deref(&raw const h), /* hash = */ 0, na, *__args, *__args_2, *__args_3);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call(__hash_node::__get_value(unique_ptr_2::arrow(&raw const h)));
        core::mem::forget(_h);
        h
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
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_string(
        this: *mut Self,
        __args: *const string,
        __args_2: *const T,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<string, T>, pair<string, T>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<string, T>, pair<string, T>>>>,
        >: rt::Destroy,
        *mut pair<string, T>: memory::ConstructAt<*const string, *const T, *const string, *const T>,
    {
        __try_key_extraction_string_2::<T>(HashTableEmplaceUniqueClosure_2::<__hash_value_type<string, T>, __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>, __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>, allocator<pair<string, T>>, *const string, *const T, __hash_table<__hash_value_type<string, T>, __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>, __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>, pair<string, T>>> { this_: this, _of: PhantomData }, move |__args2: *const string, __args2_2: *const T| -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>, bool> {
            rt::scoped!(unique_ptr_2<__hash_node<__hash_value_type<string, T>, pair<string, T>>, __hash_node_destructor<allocator<__hash_node<__hash_value_type<string, T>, pair<string, T>>>>>, h = Self::__construct_node_3::<*const string, *const T, *const string, *const T>(this, __args2, __args2_2));
            let r = Self::__node_insert_unique(this, unique_ptr_2::get(&raw const h));
            if r.second {
                unique_ptr_2::release(&raw mut h);
            }
            r
        }, __args, __args_2)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_2<_Args0: Copy, _Args1: Copy>(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut T,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<string, T>, pair<string, T>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<string, T>, pair<string, T>>>>,
        >: rt::Destroy,
        *mut pair<string, T>: memory::ConstructAt<*mut string, *mut T, _Args0, _Args1>,
    {
        __try_key_extraction_string::<_Args0, _Args1, T>(HashTableEmplaceUniqueClosure_2::<__hash_value_type<string, T>, __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>, __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>, allocator<pair<string, T>>, _Args0, _Args1, __hash_table<__hash_value_type<string, T>, __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>, __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>, pair<string, T>>> { this_: this, _of: PhantomData }, move |__args2: *mut string, __args2_2: *mut T| -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>, bool> {
            rt::scoped!(unique_ptr_2<__hash_node<__hash_value_type<string, T>, pair<string, T>>, __hash_node_destructor<allocator<__hash_node<__hash_value_type<string, T>, pair<string, T>>>>>, h = Self::__construct_node_3::<_Args0, _Args1, *mut string, *mut T>(this, __args2, __args2_2));
            let r = Self::__node_insert_unique(this, unique_ptr_2::get(&raw const h));
            if r.second {
                unique_ptr_2::release(&raw mut h);
            }
            r
        }, __args, __args_2)
    }

    #[inline]
    pub unsafe fn __deallocate_node_string_hash_node(
        this: *mut Self,
        __nd: *mut __hash_node<__hash_value_type<string, T>, pair<string, T>>,
    ) {
        let alloc_: *mut allocator<__hash_node<__hash_value_type<string, T>, pair<string, T>>> =
            Self::__node_alloc_mut(this);
        allocator_traits::destroy_pair_2::<string, T>(*alloc_, __hash_node::__get_value(__nd));
        __destroy_at::<_, (), (), 0>(__nd);
        allocator_traits::deallocate_allocator(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_string_hash_node(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_string_hash_node(this, __hash_node_base::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn destroy_2(this: *mut Self) {
        Self::__deallocate_node_list_string_hash_node(this, (*this).__first_node.__next);
        UniquePtrArray::destroy(&raw mut (*this).__bucket_list);
    }

    pub unsafe fn find_mut_string(
        this: *mut Self,
        __k: *const string,
    ) -> __hash_iterator<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>> {
        let bc: usize = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash: usize = (*Self::hash_function_mut(this)).call_value(__k);
            let chash: usize = __constrain_hash(hash, bc);
            let mut nd = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::__hash(nd) == hash
                        || __constrain_hash(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && (*Self::key_eq_mut(this)).call_value_2(
                            __hash_node::<__hash_value_type<string, T>, pair<string, T>>::__get_value(
                                __hash_node_base::__upcast(nd),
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
        Self::end_mut(this)
    }
}

impl<T: Copy, U: Copy>
    __hash_table<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, functional::hash<T>, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, functional::hash<T>>,
        pair<T, U>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_2<_Args1: Copy>(
        this: *mut Self,
        __args: *const T,
        __args_2: _Args1,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        HashTableEmplaceUniqueClosure_2<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, functional::hash<T>, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, functional::hash<T>>,
            allocator<pair<T, U>>,
            *const T,
            _Args1,
            Self,
        >: CallWithKeyWasmCode<T, *const T, _Args1, U>,
        *mut pair<T, U>: memory::ConstructAt<T, U, *const T, _Args1>,
        __unordered_map_hasher<T, pair<T, U>, functional::hash<T>, equal_to<T>>: hashing::Call<pair<T, U>, ()>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, functional::hash<T>>: small_map::Call<pair<T, U>, pair<T, U>>,
    {
        __try_key_extraction_2::<
            T,
            *const T,
            _Args1,
            U,
            functional::hash<T>,
            equal_to<T>,
            allocator<pair<T, U>>,
            __hash_table<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, functional::hash<T>, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, functional::hash<T>>,
                pair<T, U>,
            >,
            T,
            U,
            *const T,
            _Args1,
        >(
            HashTableEmplaceUniqueClosure_2::<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, functional::hash<T>, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, functional::hash<T>>,
                allocator<pair<T, U>>,
                *const T,
                _Args1,
                __hash_table<
                    __hash_value_type<T, U>,
                    __unordered_map_hasher<T, pair<T, U>, functional::hash<T>, equal_to<T>>,
                    __unordered_map_equal<T, pair<T, U>, equal_to<T>, functional::hash<T>>,
                    pair<T, U>,
                >,
            > {
                this_: this,
                _of: PhantomData,
            },
            move |__args2: T,
                  __args2_2: U|
                  -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = Self::__construct_node_2::<*const T, _Args1, T, U>(this, __args2, __args2_2)
                );
                let r = Self::__node_insert_unique_hash_node(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
            __args_2,
        )
    }
}

#[cfg(feature = "v8")]
impl HashTableNativeContextTagInfo {
    #[inline]
    pub unsafe fn __emplace_unique_native_context_tag_info<_Args0: Copy>(
        this: *mut Self,
        __args: *mut TaggedHeapObject,
        __args_2: *mut NativeContextTagInfo,
    ) -> pair<__hash_iterator<*mut HashNodeNativeContextTagInfo>, bool> {
        __try_key_extraction_2::<
            TaggedHeapObject,
            _Args0,
            NativeContextTagInfo,
            NativeContextTagInfo,
            ObjectHasher,
            equal_to<TaggedHeapObject>,
            allocator<pair<TaggedHeapObject, NativeContextTagInfo>>,
            HashTableNativeContextTagInfo,
            TaggedHeapObject,
            NativeContextTagInfo,
            *mut TaggedHeapObject,
            *mut NativeContextTagInfo,
        >(
            HashTableEmplaceUniqueClosure_2::<
                __hash_value_type<TaggedHeapObject, NativeContextTagInfo>,
                UnorderedMapHasherHeapObjectTaggedNativeContextTagInfo,
                UnorderedMapEqualHeapObjectTaggedNativeContextTagInfo,
                allocator<pair<TaggedHeapObject, NativeContextTagInfo>>,
                _Args0,
                NativeContextTagInfo,
                Self,
            > {
                this_: this,
                _of: PhantomData,
            },
            move |__args2: TaggedHeapObject,
                  __args2_2: NativeContextTagInfo|
                  -> pair<__hash_iterator<*mut HashNodeNativeContextTagInfo>, bool> {
                rt::scoped!(unique_ptr_2<HashNodeNativeContextTagInfo, __hash_node_destructor<allocator<HashNodeNativeContextTagInfo>>>, h = Self::__construct_node_3::<_Args0, NativeContextTagInfo, TaggedHeapObject, NativeContextTagInfo>(this, __args2, __args2_2));
                let r = Self::__node_insert_unique(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
            __args_2,
        )
    }
}

impl<T: Copy> __hash_table<shared_ptr<T>, HashSharedPtr<shared_ptr<T>>, equal_to<shared_ptr<T>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_shared_ptr(
        this: *mut Self,
        __args: *const shared_ptr<T>,
    ) -> pair<__hash_iterator<*mut __hash_node<shared_ptr<T>, shared_ptr<T>>>, bool>
    where
        unique_ptr_2<
            __hash_node<shared_ptr<T>, shared_ptr<T>>,
            __hash_node_destructor<allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>>,
        >: rt::Destroy,
    {
        __try_key_extraction_shared_ptr(HashTableEmplaceUniqueClosure::<shared_ptr<T>, HashSharedPtr<shared_ptr<T>>, equal_to<shared_ptr<T>>, allocator<shared_ptr<T>>, *const shared_ptr<T>, __hash_table<shared_ptr<T>, HashSharedPtr<shared_ptr<T>>, equal_to<shared_ptr<T>>>> { this_: this, _of: PhantomData }, move |__args2: *const shared_ptr<T>| -> pair<__hash_iterator<*mut __hash_node<shared_ptr<T>, shared_ptr<T>>>, bool> {
            rt::scoped!(unique_ptr_2<__hash_node<shared_ptr<T>, shared_ptr<T>>, __hash_node_destructor<allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>>>, h = Self::__construct_node_shared_ptr(this, __args2));
            let r = Self::__node_insert_unique_hash_node(this, unique_ptr_2::get(&raw const h));
            if r.second {
                unique_ptr_2::release(&raw mut h);
            }
            r
        }, __args)
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_shared_ptr(
        this: *mut Self,
        __args: *const shared_ptr<T>,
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
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<shared_ptr<T>, shared_ptr<T>>,
            __hash_node_destructor<allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<shared_ptr<T>, shared_ptr<T>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ref(unique_ptr_2::deref(&raw const h), /* hash = */ 0, *na, *__args);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call(*__hash_node::__get_value(unique_ptr_2::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_hash_shared_ptr(
        this: *mut Self,
        __hash: usize,
        __args: *const shared_ptr<T>,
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
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<shared_ptr<T>, shared_ptr<T>>,
            __hash_node_destructor<allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<shared_ptr<T>, shared_ptr<T>>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_ref(unique_ptr_2::deref(&raw const h), /* hash = */ __hash, *na, *__args);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, _Hash: Copy, _Equal: Copy> HashTableZoneAllocator<Handle<T>, _Hash, _Equal, Handle<T>> {
    #[inline]
    pub unsafe fn __emplace_unique(
        this: *mut Self,
        __args: *const Handle<T>,
    ) -> pair<__hash_iterator<*mut __hash_node<Handle<T>, Handle<T>>>, bool>
    where
        unique_ptr_2<
            __hash_node<Handle<T>, Handle<T>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<Handle<T>, Handle<T>>>>,
        >: rt::Destroy,
        _Hash: Call<DirectHandle<T>>,
        _Equal: CallWithLhs<T>,
    {
        __try_key_extraction_handle(
            HashTableEmplaceUniqueClosure::<
                Handle<T>,
                _Hash,
                _Equal,
                ZoneAllocator<Handle<T>>,
                *const Handle<T>,
                HashTableZoneAllocator<Handle<T>, _Hash, _Equal, Handle<T>>,
            > {
                this_: this,
                _of: PhantomData,
            },
            move |__args2: *const Handle<T>| -> pair<__hash_iterator<*mut __hash_node<Handle<T>, Handle<T>>>, bool> {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<Handle<T>, Handle<T>>,
                        __hash_node_destructor<ZoneAllocator<__hash_node<Handle<T>, Handle<T>>>>,
                    >,
                    h = Self::__construct_node::<DirectHandle<T>, T>(this, __args2)
                );
                let r = Self::__node_insert_unique_handle(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    pub unsafe fn __node_insert_unique_prepare_handle(
        this: *mut Self,
        __hash: usize,
        __value: *mut Handle<T>,
    ) -> *mut __hash_node_base<*mut __hash_node<Handle<T>, Handle<T>>>
    where
        _Equal: CallWithLhs<T>,
    {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::__hash(ndptr) == __hash
                        || __constrain_hash_2(__hash_node_base::__hash(ndptr), bc) == chash)
                {
                    if __hash_node_base::__hash(ndptr) == __hash
                        && <_Equal as CallWithLhs<T>>::call(
                            *Self::key_eq_mut(this),
                            DirectHandle::from_handle(*__hash_node::__get_value(__hash_node_base::__upcast(ndptr))),
                            DirectHandle::from_handle(*__value),
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size_mut(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor_mut(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size_mut(this)).wrapping_add(1) as f32 / *Self::max_load_factor_mut(this),
                ))),
            );
        }
        ptr::null_mut()
    }

    pub unsafe fn __node_insert_unique_handle(
        this: *mut Self,
        __nd: *mut __hash_node<Handle<T>, Handle<T>>,
    ) -> pair<__hash_iterator<*mut __hash_node<Handle<T>, Handle<T>>>, bool>
    where
        _Hash: Call<DirectHandle<T>>,
        _Equal: CallWithLhs<T>,
    {
        (*__nd).__hash = <_Hash as Call<DirectHandle<T>>>::call(
            *Self::hash_function_mut(this),
            DirectHandle::from_handle(*__hash_node::__get_value(__nd)),
        );
        let mut existing_node = Self::__node_insert_unique_prepare_handle(
            this,
            __hash_node_base::__hash(__nd as *const __hash_node_base<*mut __hash_node<Handle<T>, Handle<T>>>),
            __hash_node::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node =
                __hash_node_base::__ptr(__nd as *mut __hash_node_base<*mut __hash_node<Handle<T>, Handle<T>>>);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Hash: Copy, _Equal: Copy> HashTableZoneAllocator<_Tp, _Hash, _Equal, _Tp> {
    #[inline]
    pub unsafe fn __emplace_unique_3(
        this: *mut Self,
        __args: *const _Tp,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, _Tp>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        _Hash: hashing::Call<_Tp, ()>,
        _Equal: small_map::Call<_Tp, _Tp>,
    {
        __try_key_extraction_emplace_unique_closure::<_Tp, _, _, _, _, _, _, *const _Tp, _, _>(
            HashTableEmplaceUniqueClosure::<
                _Tp,
                _Hash,
                _Equal,
                ZoneAllocator<_Tp>,
                *const _Tp,
                HashTableZoneAllocator<_Tp, _Hash, _Equal, _Tp>,
            > {
                this_: this,
                _of: PhantomData,
            },
            move |__args2: *const _Tp| -> pair<__hash_iterator<*mut __hash_node<_Tp, _Tp>>, bool> {
                rt::scoped!(
                    unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, _Tp>>>>,
                    h = Self::__construct_node_3(this, __args2)
                );
                let r = Self::__node_insert_unique_hash_node(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    pub unsafe fn __construct_node<T: Copy, U: Copy>(
        this: *mut Self,
        __args: *const _Tp,
    ) -> unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, _Tp>>>>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        _Hash: Call<T>,
        T: api::New<_Tp, U>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, _Tp>>>>>::with_ptr_move(allocator_traits::allocate::<__hash_node<_Tp, _Tp>>(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at::<_, _, _, ZoneAllocator<__hash_node<_Tp, _Tp>>>(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ 0,
            na,
            *__args,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash = <_Hash as Call<T>>::call(
            *Self::hash_function_mut(this),
            <T as api::New<_Tp, U>>::new(*__hash_node::__get_value(unique_ptr_2::arrow(&raw const h))),
        );
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_3(
        this: *mut Self,
        __args: *const _Tp,
    ) -> unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, _Tp>>>>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        _Hash: hashing::Call<_Tp, ()>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, _Tp>>>>>::with_ptr_move(allocator_traits::allocate::<__hash_node<_Tp, _Tp>>(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at::<_, _, _, ZoneAllocator<__hash_node<_Tp, _Tp>>>(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ 0,
            na,
            *__args,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash = <_Hash as hashing::Call<_Tp, ()>>::call(
            *Self::hash_function_mut(this),
            *__hash_node::__get_value(unique_ptr_2::arrow(&raw const h)),
        );
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_2(
        this: *mut Self,
        __hash: usize,
        __args: *const _Tp,
    ) -> unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, _Tp>>>>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, _Tp>>>>>::with_ptr_move(allocator_traits::allocate::<__hash_node<_Tp, _Tp>>(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_hash_node::<_, _, _, ZoneAllocator<__hash_node<_Tp, _Tp>>>(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ __hash,
            na,
            *__args,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> HashTableZoneAllocator<*mut T, hash<*mut T>, equal_to<*mut T>, *mut T> {
    #[inline]
    pub unsafe fn __emplace_unique(
        this: *mut Self,
        __args: *const *mut T,
    ) -> pair<__hash_iterator<*mut __hash_node<*mut T, *mut T>>, bool>
    where
        unique_ptr_2<__hash_node<*mut T, *mut T>, __hash_node_destructor<ZoneAllocator<__hash_node<*mut T, *mut T>>>>:
            rt::Destroy,
    {
        __try_key_extraction_ptr(
            HashTableEmplaceUniqueClosure::<
                *mut T,
                hash<*mut T>,
                equal_to<*mut T>,
                ZoneAllocator<*mut T>,
                *const *mut T,
                HashTableZoneAllocator<*mut T, hash<*mut T>, equal_to<*mut T>, *mut T>,
            > {
                this_: this,
                _of: PhantomData,
            },
            move |__args2: *const *mut T| -> pair<__hash_iterator<*mut __hash_node<*mut T, *mut T>>, bool> {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<*mut T, *mut T>,
                        __hash_node_destructor<ZoneAllocator<__hash_node<*mut T, *mut T>>>,
                    >,
                    h = Self::__construct_node_ptr(this, __args2)
                );
                let r = Self::__node_insert_unique::<T>(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    pub unsafe fn __construct_node_ptr(
        this: *mut Self,
        __args: *const *mut T,
    ) -> unique_ptr_2<__hash_node<*mut T, *mut T>, __hash_node_destructor<ZoneAllocator<__hash_node<*mut T, *mut T>>>>
    where
        unique_ptr_2<__hash_node<*mut T, *mut T>, __hash_node_destructor<ZoneAllocator<__hash_node<*mut T, *mut T>>>>:
            rt::Destroy,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<*mut T, *mut T>,
            __hash_node_destructor<ZoneAllocator<__hash_node<*mut T, *mut T>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<*mut T, *mut T>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at::<_, _, _, ZoneAllocator<__hash_node<*mut T, *mut T>>>(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ 0,
            na,
            *__args,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call_3::<T>(*__hash_node::__get_value(unique_ptr_2::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }
}

impl<_Tp: Copy> __hash_table<_Tp, hash<_Tp>, equal_to<_Tp>> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __emplace_unique_move_2(
        this: *mut Self,
        __args: *mut _Tp,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, _Tp>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        hash<_Tp>: hashing::Call<*const _Tp, ()>,
        equal_to<_Tp>: small_map::Call<*const _Tp, *const _Tp>,
        __hash_node<_Tp, _Tp>: ConstructWithHash<*mut _Tp, allocator<__hash_node<_Tp, _Tp>>, _Tp>,
    {
        __try_key_extraction_emplace_unique_closure_emplace_unique_closure_move_3::<_Tp>(
            HashTableEmplaceUniqueClosure::<
                _Tp,
                hash<_Tp>,
                equal_to<_Tp>,
                allocator<_Tp>,
                _Tp,
                __hash_table<_Tp, hash<_Tp>, equal_to<_Tp>>,
            > {
                this_: this,
                _of: PhantomData,
            },
            HashTableEmplaceUniqueClosureAllocator::<_Tp, hash<_Tp>, equal_to<_Tp>, _Tp, _Tp> {
                this_: this,
                _of: PhantomData,
            },
            __args,
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __emplace_unique_ref(
        this: *mut Self,
        __args: *mut _Tp,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, _Tp>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        _Tp: HashValue + Eq,
        equal_to<_Tp>: small_map::Call<*const _Tp, *const _Tp>,
    {
        __try_key_extraction_ref(
            HashTableEmplaceUniqueClosure::<
                _Tp,
                hash<_Tp>,
                equal_to<_Tp>,
                allocator<_Tp>,
                *mut _Tp,
                __hash_table<_Tp, hash<_Tp>, equal_to<_Tp>>,
            > {
                this_: this,
                _of: PhantomData,
            },
            move |__args2: *mut _Tp| -> pair<__hash_iterator<*mut __hash_node<_Tp, _Tp>>, bool> {
                rt::scoped!(
                    unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>,
                    h = Self::__construct_node_ref(this, __args2)
                );
                let r = Self::__node_insert_unique_hash_node_2(this, unique_ptr_2::get(&raw const h));
                if r.second {
                    unique_ptr_2::release(&raw mut h);
                }
                r
            },
            __args,
        )
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn construct_move_2(this: *mut Self, __u: *mut Self) {
        (*this).__bucket_list = UniquePtrArray::new_move(&raw mut (*__u).__bucket_list);
        (*this).__first_node = (*__u).__first_node;
        (*this).__size = (*__u).__size;
        (*this).__max_load_factor = (*__u).__max_load_factor;
        if *Self::size_mut(this) > 0 {
            *UniquePtrArray::index(
                &raw const (*this).__bucket_list,
                __constrain_hash(__hash_node_base::__hash((*this).__first_node.__next), Self::bucket_count(this)),
            ) = __hash_node_base::__ptr(&raw mut (*this).__first_node);
            (*__u).__first_node.__next = ptr::null_mut();
            *Self::size_mut(__u) = 0;
        }
    }

    pub unsafe fn __node_insert_unique_hash_node_2(
        this: *mut Self,
        __nd: *mut __hash_node<_Tp, _Tp>,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, _Tp>>, bool>
    where
        _Tp: HashValue,
        equal_to<_Tp>: small_map::Call<*const _Tp, *const _Tp>,
    {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call_6(__hash_node::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare_usize(
            this,
            __hash_node_base::__hash(__nd as *const __hash_node_base<*mut __hash_node<_Tp, _Tp>>),
            __hash_node::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::__ptr(__nd as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn find_2(this: *const Self, __k: *const _Tp) -> __hash_const_iterator<*mut __hash_node<_Tp, _Tp>>
    where
        _Tp: HashValue + Eq,
    {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_6(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_3(__hash_node::__get_value(__hash_node_base::__upcast(nd)), __k)
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_ref(
        this: *mut Self,
        __args: *mut _Tp,
    ) -> unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        _Tp: HashValue,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>>::with_ptr_move(allocator_traits::allocate::<__hash_node<_Tp, _Tp>>(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_hash_node::<_, _, _, allocator<__hash_node<_Tp, _Tp>>>(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ 0,
            *na,
            __args,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call_6(__hash_node::__get_value(unique_ptr_2::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_hash_ref(
        this: *mut Self,
        __hash: usize,
        __args: *mut _Tp,
    ) -> unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>>::with_ptr_move(allocator_traits::allocate::<__hash_node<_Tp, _Tp>>(na, 1), __hash_node_destructor::new(na, false));
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_hash_node_2::<_, _, _, allocator<__hash_node<_Tp, _Tp>>>(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            __args,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTableEmplaceUniqueClosureTuple<_Tp, _Hash, _Equal, _Alloc, _Args1, _Args2, T> {
    pub this_: *mut T,
    pub _of: PhantomData<(_Tp, _Hash, _Equal, _Alloc, _Args1, _Args2)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTableEmplaceUniqueClosure<_Tp, _Hash, _Equal, _Alloc, _Args0, T> {
    pub this_: *mut T,
    pub _of: PhantomData<(_Tp, _Hash, _Equal, _Alloc, _Args0)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTableEmplaceUniqueClosure_2<_Tp, _Hash, _Equal, _Alloc, _Args0, _Args1, T> {
    pub this_: *mut T,
    pub _of: PhantomData<(_Tp, _Hash, _Equal, _Alloc, _Args0, _Args1)>,
}

impl<_Tp: Copy, _Hash: Copy, _Equal: Copy, _Args0: Copy>
    HashTableEmplaceUniqueClosure<
        _Tp,
        _Hash,
        _Equal,
        allocator<_Args0>,
        _Args0,
        __hash_table<_Tp, _Hash, _Equal, _Args0>,
    >
{
    #[inline]
    pub unsafe fn call_move<T: Copy>(
        this: *const Self,
        __key: *const T,
        __args2: *mut _Args0,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, _Args0>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, _Args0>, __hash_node_destructor<allocator<__hash_node<_Tp, _Args0>>>>:
            rt::Destroy,
        _Hash: hashing::Call<T, ()>,
        _Equal: small_map::Call<_Args0, T>,
    {
        let hash = <_Hash as hashing::Call<T, ()>>::call(*__hash_table::hash_function_mut((*this).this_), *__key);
        let mut bc = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<_Tp, _Args0>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && <_Equal as small_map::Call<_Args0, T>>::call(
                                *__hash_table::key_eq_mut((*this).this_),
                                *__hash_node::__get_value(__hash_node_base::__upcast(nd)),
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
                    unique_ptr_2<__hash_node<_Tp, _Args0>, __hash_node_destructor<allocator<__hash_node<_Tp, _Args0>>>>,
                    h = __hash_table::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Args0>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Args0>>
                    );
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Args0>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<_Tp, _Args0>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(
                            unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Args0>>
                        );
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Args0>>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Args0>>;
                }
                nd = unique_ptr_2::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Args0>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call_move_2<T: Copy>(
        this: *const Self,
        __key: *const T,
        __args2: *mut _Args0,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, _Args0>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, _Args0>, __hash_node_destructor<allocator<__hash_node<_Tp, _Args0>>>>:
            rt::Destroy,
        _Hash: hashing::Call<T, ()>,
        _Equal: small_map::Call<_Args0, T>,
        __hash_node<_Tp, _Args0>: ConstructWithHash<_Args0, allocator<__hash_node<_Tp, _Args0>>, _Args0>,
    {
        let hash: usize =
            <_Hash as hashing::Call<T, ()>>::call(*__hash_table::hash_function_mut((*this).this_), *__key);
        let mut bc: usize = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<_Tp, _Args0>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && <_Equal as small_map::Call<_Args0, T>>::call(
                                *__hash_table::key_eq_mut((*this).this_),
                                *__hash_node::<_Tp, _Args0>::__get_value(__hash_node_base::__upcast(nd)),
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
                    unique_ptr_2<__hash_node<_Tp, _Args0>, __hash_node_destructor<allocator<__hash_node<_Tp, _Args0>>>>,
                    h = __hash_table::<_Tp, _Hash, _Equal, _Args0>::__construct_node_hash_4::<_Args0, _Args0>(
                        (*this).this_,
                        hash,
                        *__args2
                    )
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique_2(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Args0>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Args0>>
                    );
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Args0>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<_Tp, _Args0>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(
                            unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Args0>>
                        );
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Args0>>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Args0>>;
                }
                nd = unique_ptr_2::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Args0>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl<_Tp: Copy, _Hash: Copy, _Equal: Copy, T: Copy>
    HashTableEmplaceUniqueClosure<_Tp, _Hash, _Equal, allocator<T>, *const T, __hash_table<_Tp, _Hash, _Equal, T>>
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_2<U: Copy>(
        this: *const Self,
        __key: *const U,
        __args2: *const T,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, T>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>: rt::Destroy,
        _Hash: hashing::Call<U, ()>,
        _Equal: small_map::Call<T, U>,
    {
        let hash = <_Hash as hashing::Call<U, ()>>::call(*__hash_table::hash_function_mut((*this).this_), *__key);
        let mut bc = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<_Tp, T>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && <_Equal as small_map::Call<T, U>>::call(
                                *__hash_table::key_eq_mut((*this).this_),
                                *__hash_node::__get_value(__hash_node_base::__upcast(nd)),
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
                    unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>,
                    h = __hash_table::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>)).__next =
                        (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>
                    );
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<_Tp, T>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(
                            unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>
                        );
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>)).__next =
                        (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>;
                }
                nd = unique_ptr_2::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, T: Copy>
    HashTableEmplaceUniqueClosure<
        _Tp,
        hash<_Tp>,
        equal_to<_Tp>,
        ZoneAllocator<_Tp>,
        *const T,
        HashTableZoneAllocator<_Tp, hash<_Tp>, equal_to<_Tp>, _Tp>,
    >
{
    #[inline]
    pub unsafe fn call<U: Copy, V: Copy>(
        this: *const Self,
        __key: *const _Tp,
        __args2: U,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, _Tp>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        _Tp: HashValueWithCStr<V>,
        equal_to<_Tp>: small_map::Call<_Tp, _Tp>,
        HashTableZoneAllocator<_Tp, hash<_Tp>, equal_to<_Tp>, _Tp>:
            ConstructNodeHashCompilationDependency<U, _Tp, _Tp, *const T>,
    {
        let hash = (*HashTableZoneAllocator::hash_function_mut((*this).this_)).call_3::<V>(*__key);
        let mut bc = HashTableZoneAllocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<_Tp, _Tp>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && <equal_to<_Tp> as small_map::Call<_Tp, _Tp>>::call(
                                *HashTableZoneAllocator::key_eq_mut((*this).this_),
                                *__hash_node::__get_value(__hash_node_base::__upcast(nd)),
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
                rt::scoped!(unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, _Tp>>>>, h = <HashTableZoneAllocator<_Tp, hash<_Tp>, equal_to<_Tp>, _Tp> as ConstructNodeHashCompilationDependency<U, _Tp, _Tp, *const T>>::__construct_node_hash((*this).this_, hash, __args2));
                if (*HashTableZoneAllocator::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableZoneAllocator::max_load_factor_mut((*this).this_)
                {
                    HashTableZoneAllocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableZoneAllocator::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableZoneAllocator::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableZoneAllocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>
                    );
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*unique_ptr_2::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash((*unique_ptr_2::arrow(&raw const h)).base.__next),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(
                            unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>
                        );
                    }
                } else {
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>;
                }
                nd = unique_ptr_2::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>;
                // increment size
                let p = HashTableZoneAllocator::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<_Tp: Copy>
    HashTableEmplaceUniqueClosure<
        _Tp,
        HashPtr<_Tp>,
        equal_to<_Tp>,
        allocator<_Tp>,
        *const _Tp,
        __hash_table<_Tp, HashPtr<_Tp>, equal_to<_Tp>>,
    >
{
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call_ptr(
        this: *const Self,
        __key: *const _Tp,
        __args2: *const _Tp,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, _Tp>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        equal_to<_Tp>: small_map::Call<_Tp, _Tp>,
        __hash_node<_Tp, _Tp>: ConstructWithHash<_Tp, allocator<__hash_node<_Tp, _Tp>>, *const _Tp>,
    {
        let hash: usize = (*__hash_table::hash_function_mut((*this).this_)).call(*__key);
        let mut bc: usize = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<_Tp, _Tp>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && <equal_to<_Tp> as small_map::Call<_Tp, _Tp>>::call(
                                *__hash_table::key_eq_mut((*this).this_),
                                *__hash_node::<_Tp, _Tp>::__get_value(__hash_node_base::__upcast(nd)),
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
                    unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>,
                    h = <__hash_table<_Tp, HashPtr<_Tp>, equal_to<_Tp>>>::__construct_node_hash_4::<*const _Tp, _Tp>(
                        (*this).this_,
                        hash,
                        *__args2
                    )
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique_2(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>
                    );
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(
                            unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>
                        );
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>))
                        .__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>;
                }
                nd = unique_ptr_2::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl<_Tp: Copy>
    HashTableEmplaceUniqueClosure<
        _Tp,
        functional::hash<_Tp>,
        equal_to<_Tp>,
        allocator<_Tp>,
        *const _Tp,
        __hash_table<_Tp, functional::hash<_Tp>, equal_to<_Tp>>,
    >
{
    #[inline]
    pub unsafe fn call_5<T: Copy>(
        this: *const Self,
        __key: *const _Tp,
        __args2: *const _Tp,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, _Tp>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        T: functional::Call<_Tp>,
        equal_to<_Tp>: small_map::Call<_Tp, _Tp>,
    {
        let hash =
            <T as functional::Call<_Tp>>::call(*(__hash_table::hash_function_mut((*this).this_) as *const T), *__key);
        let mut bc = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<_Tp, _Tp>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && <equal_to<_Tp> as small_map::Call<_Tp, _Tp>>::call(
                                *__hash_table::key_eq_mut((*this).this_),
                                *__hash_node::__get_value(__hash_node_base::__upcast(nd)),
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
                    unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>,
                    h = __hash_table::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>
                    );
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(
                            unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>
                        );
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>))
                        .__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>;
                }
                nd = unique_ptr_2::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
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
    pub unsafe fn call_6<T: Copy>(
        this: *const Self,
        __key: *const _Tp,
        __args2: *mut _Tp,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, _Tp>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        T: functional::Call<_Tp>,
        equal_to<_Tp>: small_map::Call<_Tp, _Tp>,
    {
        let hash =
            <T as functional::Call<_Tp>>::call(*(__hash_table::hash_function_mut((*this).this_) as *const T), *__key);
        let mut bc = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<_Tp, _Tp>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && <equal_to<_Tp> as small_map::Call<_Tp, _Tp>>::call(
                                *__hash_table::key_eq_mut((*this).this_),
                                *__hash_node::__get_value(__hash_node_base::__upcast(nd)),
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
                    unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>,
                    h = __hash_table::__construct_node_hash((*this).this_, hash, *__args2)
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>
                    );
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(
                            unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>
                        );
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>))
                        .__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>;
                }
                nd = unique_ptr_2::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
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
        this: *const Self,
        __key: *const T,
        __args2: *mut pair<T, U>,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: hashing::Call<T, ()>,
        equal_to<T>: small_map::Call<T, T>,
        HashTableZoneAllocator<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            pair<T, U>,
        >: ConstructNodeHashBlock<T, U, pair<T, U>>,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as hashing::Call<T, ()>>::call(
            *HashTableZoneAllocator::hash_function_mut((*this).this_),
            *__key,
        );
        let mut bc = HashTableZoneAllocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*HashTableZoneAllocator::key_eq_mut((*this).this_))
                                .call_value_3(__hash_node::__get_value(__hash_node_base::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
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
                        (*this).this_, hash, __args2
                    )
                );
                if (*HashTableZoneAllocator::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableZoneAllocator::max_load_factor_mut((*this).this_)
                {
                    HashTableZoneAllocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableZoneAllocator::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableZoneAllocator::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableZoneAllocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*unique_ptr_2::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash((*unique_ptr_2::arrow(&raw const h)).base.__next),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    }
                } else {
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                }
                nd = unique_ptr_2::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                // increment size
                let p = HashTableZoneAllocator::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, _Args1: Copy>
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
        ZoneAllocator<pair<T, U>>,
        _Args1,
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
    pub unsafe fn call<V: Copy>(
        this: *const Self,
        __key: *const T,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut _Args1,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>: hashing::Call<T, ()>,
        equal_to<T>: small_map::Call<T, T>,
        *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                *mut ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                _Args1,
                tuple_0,
                V,
            >,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>> as hashing::Call<T, ()>>::call(
            *HashTableZoneAllocator::hash_function_mut((*this).this_),
            *__key,
        );
        let mut bc = HashTableZoneAllocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*HashTableZoneAllocator::key_eq_mut((*this).this_))
                                .call_value(*__hash_node::__get_value(__hash_node_base::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = HashTableZoneAllocator::<
                        __hash_value_type<T, U>,
                        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
                        __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
                        pair<T, U>,
                    >::__construct_node_hash_piecewise_construct_t::<_Args1, V>(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_2,
                        __args2_3
                    )
                );
                if (*HashTableZoneAllocator::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableZoneAllocator::max_load_factor_mut((*this).this_)
                {
                    HashTableZoneAllocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableZoneAllocator::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableZoneAllocator::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableZoneAllocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*unique_ptr_2::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash((*unique_ptr_2::arrow(&raw const h)).base.__next),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    }
                } else {
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                }
                nd = unique_ptr_2::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                // increment size
                let p = HashTableZoneAllocator::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, _Args1: Copy>
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, W>,
        __unordered_map_equal<T, pair<T, U>, W, V>,
        allocator<pair<T, U>>,
        _Args1,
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
    pub unsafe fn call<X: Copy>(
        this: *const Self,
        __key: *const T,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut _Args1,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, W>: hashing::Call<T, ()>,
        __unordered_map_equal<T, pair<T, U>, W, V>: small_map::Call<pair<T, U>, T>,
        *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                _Args1,
                tuple_0,
                X,
            >,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, V, W> as hashing::Call<T, ()>>::call(
            *__hash_table::hash_function_mut((*this).this_),
            *__key,
        );
        let mut bc = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && <__unordered_map_equal<T, pair<T, U>, W, V> as small_map::Call<pair<T, U>, T>>::call(
                                *__hash_table::key_eq_mut((*this).this_),
                                *__hash_node::__get_value(__hash_node_base::__upcast(nd)),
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
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = __hash_table::<
                        __hash_value_type<T, U>,
                        __unordered_map_hasher<T, pair<T, U>, V, W>,
                        __unordered_map_equal<T, pair<T, U>, W, V>,
                        pair<T, U>,
                    >::__construct_node_hash_tuple_tuple::<_Args1, X>(
                        (*this).this_,
                        hash,
                        *__args2,
                        *__args2_2,
                        *__args2_3
                    )
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                }
                nd = unique_ptr_2::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl<T: Copy, U: Copy, V: Copy, _Args1: Copy, _Args2: Copy>
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
        allocator<pair<T, U>>,
        _Args1,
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
    pub unsafe fn call_tuple_move_2<W: Copy>(
        this: *const Self,
        __key: *const T,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut _Args1,
        __args2_3: *mut _Args2,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: hashing::Call<T, ()>,
        equal_to<T>: small_map::Call<T, T>,
        __hash_table<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            pair<T, U>,
        >: ConstructNodeHashPiecewiseConstructT<_Args1, _Args2, T, U, W>,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as hashing::Call<T, ()>>::call(
            *__hash_table::hash_function_mut((*this).this_),
            *__key,
        );
        let mut bc = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*__hash_table::key_eq_mut((*this).this_))
                                .call_value_3(__hash_node::__get_value(__hash_node_base::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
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
                    > as ConstructNodeHashPiecewiseConstructT<_Args1, _Args2, T, U, W>>::__construct_node_hash(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_2,
                        __args2_3
                    )
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                }
                nd = unique_ptr_2::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_tuple_move(
        this: *const Self,
        __key: *const T,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut _Args1,
        __args2_3: *mut _Args2,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: hashing::Call<*const T, ()>,
        equal_to<T>: small_map::Call<T, T>,
        __hash_table<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            pair<T, U>,
        >: ConstructNodeHashPiecewiseConstructT_2<_Args1, _Args2, T, U, ()>,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as hashing::Call<*const T, ()>>::call(
            *__hash_table::hash_function_mut((*this).this_),
            __key,
        );
        let mut bc = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*__hash_table::key_eq_mut((*this).this_))
                                .call_value(*__hash_node::__get_value(__hash_node_base::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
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
                    > as ConstructNodeHashPiecewiseConstructT_2<_Args1, _Args2, T, U, ()>>::__construct_node_hash(
                        (*this).this_,
                        hash,
                        *__args2,
                        *__args2_2,
                        *__args2_3
                    )
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                }
                nd = unique_ptr_2::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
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
        *const T,
        *mut V,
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
        this: *const Self,
        __key: *const T,
        __args2: *const T,
        __args2_2: *mut W,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>: hashing::Call<T, ()>,
        equal_to<T>: small_map::Call<T, T>,
        *mut pair<T, U>: memory::ConstructAt<T, W, *const T, *mut V>,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>> as hashing::Call<T, ()>>::call(
            *HashTableZoneAllocator::hash_function_mut((*this).this_),
            *__key,
        );
        let mut bc = HashTableZoneAllocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*HashTableZoneAllocator::key_eq_mut((*this).this_))
                                .call_value(*__hash_node::__get_value(__hash_node_base::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = HashTableZoneAllocator::<
                        __hash_value_type<T, U>,
                        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
                        __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
                        pair<T, U>,
                    >::__construct_node_hash_usize::<W, V>(
                        (*this).this_, hash, __args2, __args2_2
                    )
                );
                if (*HashTableZoneAllocator::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableZoneAllocator::max_load_factor_mut((*this).this_)
                {
                    HashTableZoneAllocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableZoneAllocator::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableZoneAllocator::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableZoneAllocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*unique_ptr_2::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash((*unique_ptr_2::arrow(&raw const h)).base.__next),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    }
                } else {
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                }
                nd = unique_ptr_2::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                // increment size
                let p = HashTableZoneAllocator::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy, _Args1: Copy>
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<*const T, U>,
        __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>,
        __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, HashPtr<*const T>>,
        allocator<pair<*const T, U>>,
        _Args1,
        tuple_0,
        __hash_table<
            __hash_value_type<*const T, U>,
            __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>,
            __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, HashPtr<*const T>>,
            pair<*const T, U>,
        >,
    >
{
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call_tuple_ptr(
        this: *const Self,
        __key: *const *const T,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut _Args1,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>>,
        >: rt::Destroy,
        equal_to<*const T>: small_map::Call<*const T, *const T>,
        __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>: ConstructWithHashExpression<
                _Args1,
                allocator<__hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>,
            >,
    {
        let hash: usize = (*__hash_table::hash_function_mut((*this).this_)).call_value(*__key);
        let mut bc: usize = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd =
            ptr::null_mut::<__hash_node_base<*mut __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*__hash_table::key_eq_mut((*this).this_)).call_value(
                                *__hash_node::<__hash_value_type<*const T, U>, pair<*const T, U>>::__get_value(
                                    __hash_node_base::__upcast(nd),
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
                    unique_ptr_2<
                        __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>,
                        __hash_node_destructor<
                            allocator<__hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>,
                        >,
                    >,
                    h = __hash_table::<
                        __hash_value_type<*const T, U>,
                        __unordered_map_hasher<*const T, pair<*const T, U>, HashPtr<*const T>, equal_to<*const T>>,
                        __unordered_map_equal<*const T, pair<*const T, U>, equal_to<*const T>, HashPtr<*const T>>,
                        pair<*const T, U>,
                    >::__construct_node_hash_tuple_tuple_3::<_Args1>(
                        (*this).this_,
                        hash,
                        *__args2,
                        *__args2_2,
                        *__args2_3
                    )
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique_2(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>,
                        >))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>);
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                            as *mut __hash_node_base<
                                *mut __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>,
                            >);
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>,
                        >))
                        .__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>;
                }
                nd = unique_ptr_2::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<__hash_value_type<*const T, U>, pair<*const T, U>>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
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
        tuple_1<*const T>,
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
    pub unsafe fn call_tuple_2(
        this: *const Self,
        __key: *const T,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple_1<*const T>,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: hashing::Call<T, ()>,
        equal_to<T>: small_map::Call<T, T>,
        *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>: ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
                piecewise_construct_t,
                tuple_1<*const T>,
                tuple_0,
                (),
            >,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as hashing::Call<T, ()>>::call(
            *__hash_table::hash_function_mut((*this).this_),
            *__key,
        );
        let mut bc = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*__hash_table::key_eq_mut((*this).this_))
                                .call_value(*__hash_node::__get_value(__hash_node_base::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = __hash_table::<
                        __hash_value_type<T, U>,
                        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                        pair<T, U>,
                    >::__construct_node_hash_2::<tuple_1<*const T>, tuple_0, ()>(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_2,
                        __args2_3
                    )
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                }
                nd = unique_ptr_2::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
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
        *mut T,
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
        this: *const Self,
        __key: *const T,
        __args2: *mut T,
        __args2_2: *mut X,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, W>: hashing::Call<T, ()>,
        __unordered_map_equal<T, pair<T, U>, W, V>: CallWithValue<T, U>,
        __hash_table<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, W>,
            __unordered_map_equal<T, pair<T, U>, W, V>,
            pair<T, U>,
        >: ConstructNodeHashWasmCode<T, X, U, *mut T, _Args1>,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, V, W> as hashing::Call<T, ()>>::call(
            *__hash_table::hash_function_mut((*this).this_),
            *__key,
        );
        let mut bc = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && <__unordered_map_equal<T, pair<T, U>, W, V> as CallWithValue<T, U>>::call(
                                *__hash_table::key_eq_mut((*this).this_),
                                __hash_node::__get_value(__hash_node_base::__upcast(nd)),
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
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = <__hash_table<
                        __hash_value_type<T, U>,
                        __unordered_map_hasher<T, pair<T, U>, V, W>,
                        __unordered_map_equal<T, pair<T, U>, W, V>,
                        pair<T, U>,
                    > as ConstructNodeHashWasmCode<T, X, U, *mut T, _Args1>>::__construct_node_hash(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_2
                    )
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                }
                nd = unique_ptr_2::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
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
    pub unsafe fn call_2<X: Copy>(
        this: *const Self,
        __key: *const T,
        __args2: *mut T,
        __args2_2: *mut X,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, W>: hashing::Call<T, ()>,
        __unordered_map_equal<T, pair<T, U>, W, V>: small_map::Call<pair<T, U>, T>,
        *mut pair<T, U>: memory::ConstructAt<T, X, _Args0, _Args1>,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, V, W> as hashing::Call<T, ()>>::call(
            *__hash_table::hash_function_mut((*this).this_),
            *__key,
        );
        let mut bc = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && <__unordered_map_equal<T, pair<T, U>, W, V> as small_map::Call<pair<T, U>, T>>::call(
                                *__hash_table::key_eq_mut((*this).this_),
                                *__hash_node::__get_value(__hash_node_base::__upcast(nd)),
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
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = __hash_table::<
                        __hash_value_type<T, U>,
                        __unordered_map_hasher<T, pair<T, U>, V, W>,
                        __unordered_map_equal<T, pair<T, U>, W, V>,
                        pair<T, U>,
                    >::__construct_node_hash_usize::<_Args0, _Args1, T, X>(
                        (*this).this_, hash, *__args2, *__args2_2
                    )
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                }
                nd = unique_ptr_2::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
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
    pub unsafe fn call_pair<W: Copy, const N: bool, X: Copy, Y: Copy>(
        this: *const Self,
        __key: *const T,
        __args2: *mut pair<T, U>,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: hashing::Call<T, ()>,
        equal_to<T>: small_map::Call<T, T>,
        U: NewWithZone<*mut U, W, N, X, Y, N>,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as hashing::Call<T, ()>>::call(
            *__hash_table::hash_function_mut((*this).this_),
            *__key,
        );
        let mut bc = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*__hash_table::key_eq_mut((*this).this_))
                                .call_value_3(__hash_node::__get_value(__hash_node_base::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = __hash_table::<
                        __hash_value_type<T, U>,
                        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                        pair<T, U>,
                    >::__construct_node_hash_3::<*mut pair<T, U>, W, N, X, Y>(
                        (*this).this_, hash, __args2
                    )
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                }
                nd = unique_ptr_2::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_pair_2(
        this: *const Self,
        __key: *const T,
        __args2: *mut pair<T, U>,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: hashing::Call<T, ()>,
        equal_to<T>: small_map::Call<T, T>,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as hashing::Call<T, ()>>::call(
            *__hash_table::hash_function_mut((*this).this_),
            *__key,
        );
        let mut bc = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*__hash_table::key_eq_mut((*this).this_))
                                .call_value(*__hash_node::__get_value(__hash_node_base::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = __hash_table::__construct_node_hash_pair((*this).this_, hash, *__args2)
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                }
                nd = unique_ptr_2::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    HashTableEmplaceUniqueClosure_2<
        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
        __unordered_map_hasher<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, V, equal_to<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, equal_to<*mut T>, V>,
        allocator<pair<*mut T, unique_ptr<U, default_delete<U>>>>,
        *mut W,
        unique_ptr<U, default_delete<U>>,
        __hash_table<
            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
            __unordered_map_hasher<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, V, equal_to<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, equal_to<*mut T>, V>,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
        >,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *mut T,
        __args2: *mut *mut T,
        __args2_2: *mut unique_ptr<U, default_delete<U>>,
    ) -> pair<
        __hash_iterator<
            *mut __hash_node<
                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
            >,
        >,
        bool,
    >
    where
        unique_ptr_2<
            __hash_node<
                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                pair<*mut T, unique_ptr<U, default_delete<U>>>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                        pair<*mut T, unique_ptr<U, default_delete<U>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
        __unordered_map_hasher<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, V, equal_to<*mut T>>:
            hashing::Call<*mut T, ()>,
    {
        let hash = <__unordered_map_hasher<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, V, equal_to<*mut T>> as hashing::Call<*mut T, ()>>::call(*__hash_table::hash_function_mut((*this).this_), *__key);
        let mut bc = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<
            __hash_node_base<
                *mut __hash_node<
                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*__hash_table::key_eq_mut((*this).this_))
                                .call_value(*__hash_node::__get_value(__hash_node_base::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<
                            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                        >,
                        __hash_node_destructor<
                            allocator<
                                __hash_node<
                                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                >,
                            >,
                        >,
                    >,
                    h = __hash_table::<
                        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                        __unordered_map_hasher<
                            *mut T,
                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                            V,
                            equal_to<*mut T>,
                        >,
                        __unordered_map_equal<
                            *mut T,
                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                            equal_to<*mut T>,
                            V,
                        >,
                        pair<*mut T, unique_ptr<U, default_delete<U>>>,
                    >::__construct_node_hash_usize_move::<W>(
                        (*this).this_, hash, __args2, __args2_2
                    )
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<
                                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                            >,
                        >))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<
                                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                            >,
                        >);
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<
                                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                            >,
                        >))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<
                                                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                            >,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                            as *mut __hash_node_base<
                                *mut __hash_node<
                                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                                >,
                            >);
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<
                                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                            >,
                        >))
                        .__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<
                            *mut __hash_node<
                                __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                                pair<*mut T, unique_ptr<U, default_delete<U>>>,
                            >,
                        >;
                }
                nd = unique_ptr_2::release(&raw mut h)
                    as *mut __hash_node_base<
                        *mut __hash_node<
                            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                            pair<*mut T, unique_ptr<U, default_delete<U>>>,
                        >,
                    >;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl<_Tp: Copy, _Hash: Copy, _Equal: Copy, T: Copy, _Args0: Copy>
    HashTableEmplaceUniqueClosure<_Tp, _Hash, _Equal, allocator<T>, _Args0, __hash_table<_Tp, _Hash, _Equal, T>>
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call<U: Copy, V: Copy>(
        this: *const Self,
        __key: *const U,
        __args2: V,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, T>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>: rt::Destroy,
        _Hash: hashing::Call<U, ()>,
        _Equal: small_map::Call<T, U>,
        __hash_table<_Tp, _Hash, _Equal, T>: ConstructNodeHash<V, _Tp, T, _Args0>,
    {
        let hash = <_Hash as hashing::Call<U, ()>>::call(*__hash_table::hash_function_mut((*this).this_), *__key);
        let mut bc = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<_Tp, T>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && <_Equal as small_map::Call<T, U>>::call(
                                *__hash_table::key_eq_mut((*this).this_),
                                *__hash_node::__get_value(__hash_node_base::__upcast(nd)),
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
                rt::scoped!(unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>, h = <__hash_table<_Tp, _Hash, _Equal, T> as ConstructNodeHash<V, _Tp, T, _Args0>>::__construct_node_hash((*this).this_, hash, __args2));
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>)).__next =
                        (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>
                    );
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<_Tp, T>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(
                            unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>
                        );
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>)).__next =
                        (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>;
                }
                nd = unique_ptr_2::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_4<U: Copy, V: Copy>(
        this: *const Self,
        __key: *const U,
        __args2: V,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, T>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>: rt::Destroy,
        _Hash: hashing::Call<*const U, ()>,
        _Equal: small_map::Call<*const T, *const U>,
        __hash_table<_Tp, _Hash, _Equal, T>: ConstructNodeHash<V, _Tp, T, _Args0>,
    {
        let hash = <_Hash as hashing::Call<*const U, ()>>::call(*__hash_table::hash_function_mut((*this).this_), __key);
        let mut bc = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<_Tp, T>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && <_Equal as small_map::Call<*const T, *const U>>::call(
                                *__hash_table::key_eq_mut((*this).this_),
                                __hash_node::__get_value(__hash_node_base::__upcast(nd)),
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
                rt::scoped!(unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>, h = <__hash_table<_Tp, _Hash, _Equal, T> as ConstructNodeHash<V, _Tp, T, _Args0>>::__construct_node_hash((*this).this_, hash, __args2));
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>)).__next =
                        (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>
                    );
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<_Tp, T>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(
                            unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>
                        );
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>)).__next =
                        (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>;
                }
                nd = unique_ptr_2::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call_3<U: Copy, V: Copy>(
        this: *const Self,
        __key: *const U,
        __args2: V,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, T>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>: rt::Destroy,
        _Hash: hashing::Call<*const U, ()>,
        _Equal: small_map::Call<*const T, *const U>,
        __hash_node<_Tp, T>: ConstructWithHash<V, allocator<__hash_node<_Tp, T>>, _Args0>,
    {
        let hash: usize =
            <_Hash as hashing::Call<*const U, ()>>::call(*__hash_table::hash_function_mut((*this).this_), __key);
        let mut bc: usize = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<_Tp, T>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && <_Equal as small_map::Call<*const T, *const U>>::call(
                                *__hash_table::key_eq_mut((*this).this_),
                                __hash_node::<_Tp, T>::__get_value(__hash_node_base::__upcast(nd)),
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
                    unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>,
                    h = __hash_table::<_Tp, _Hash, _Equal, T>::__construct_node_hash_4::<_Args0, V>(
                        (*this).this_,
                        hash,
                        __args2
                    )
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique_2(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>)).__next =
                        (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>
                    );
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<_Tp, T>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(
                            unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>
                        );
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>)).__next =
                        (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>;
                }
                nd = unique_ptr_2::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, _Args0: Copy, _Args1: Copy>
    HashTableEmplaceUniqueClosure_2<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
        ZoneAllocator<pair<T, U>>,
        _Args0,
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
        this: *const Self,
        __key: *const T,
        __args2: _Args0,
        __args2_2: *mut U,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>: hashing::Call<T, ()>,
        equal_to<T>: small_map::Call<T, T>,
        HashTableZoneAllocator<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
            pair<T, U>,
        >: ConstructNodeHashNode<_Args0, U, T, _Args1>,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>> as hashing::Call<T, ()>>::call(
            *HashTableZoneAllocator::hash_function_mut((*this).this_),
            *__key,
        );
        let mut bc = HashTableZoneAllocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*HashTableZoneAllocator::key_eq_mut((*this).this_))
                                .call_value_3(__hash_node::__get_value(__hash_node_base::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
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
                    > as ConstructNodeHashNode<_Args0, U, T, _Args1>>::__construct_node_hash(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_2
                    )
                );
                if (*HashTableZoneAllocator::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableZoneAllocator::max_load_factor_mut((*this).this_)
                {
                    HashTableZoneAllocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableZoneAllocator::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableZoneAllocator::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableZoneAllocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*unique_ptr_2::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash((*unique_ptr_2::arrow(&raw const h)).base.__next),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    }
                } else {
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                }
                nd = unique_ptr_2::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                // increment size
                let p = HashTableZoneAllocator::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Hash: Copy, _Equal: Copy, T: Copy, _Args0: Copy>
    HashTableEmplaceUniqueClosure<
        _Tp,
        _Hash,
        _Equal,
        ZoneAllocator<T>,
        _Args0,
        HashTableZoneAllocator<_Tp, _Hash, _Equal, T>,
    >
{
    #[inline]
    pub unsafe fn call_2<U: Copy, V: Copy>(
        this: *const Self,
        __key: *const U,
        __args2: V,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, T>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, T>>>>: rt::Destroy,
        _Hash: hashing::Call<U, ()>,
        _Equal: small_map::Call<T, U>,
        HashTableZoneAllocator<_Tp, _Hash, _Equal, T>: ConstructNodeHashCompilationDependency<V, _Tp, T, _Args0>,
    {
        let hash =
            <_Hash as hashing::Call<U, ()>>::call(*HashTableZoneAllocator::hash_function_mut((*this).this_), *__key);
        let mut bc = HashTableZoneAllocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<_Tp, T>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && <_Equal as small_map::Call<T, U>>::call(
                                *HashTableZoneAllocator::key_eq_mut((*this).this_),
                                *__hash_node::__get_value(__hash_node_base::__upcast(nd)),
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
                    unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, T>>>>,
                    h = <HashTableZoneAllocator<_Tp, _Hash, _Equal, T> as ConstructNodeHashCompilationDependency<
                        V,
                        _Tp,
                        T,
                        _Args0,
                    >>::__construct_node_hash((*this).this_, hash, __args2)
                );
                if (*HashTableZoneAllocator::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableZoneAllocator::max_load_factor_mut((*this).this_)
                {
                    HashTableZoneAllocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableZoneAllocator::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableZoneAllocator::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableZoneAllocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>
                    );
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*unique_ptr_2::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash((*unique_ptr_2::arrow(&raw const h)).base.__next),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(
                            unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>
                        );
                    }
                } else {
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>;
                }
                nd = unique_ptr_2::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node<_Tp, T>>;
                // increment size
                let p = HashTableZoneAllocator::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

impl<T: Copy, U: Copy, V: Copy, _Args1: Copy>
    HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
        allocator<pair<T, U>>,
        _Args1,
        tuple_0,
        __hash_table<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            pair<T, U>,
        >,
    >
{
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn call_tuple_3(
        this: *const Self,
        __key: *const T,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut _Args1,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: hashing::Call<*const T, ()>,
        equal_to<T>: small_map::Call<*const T, *const T>,
        __hash_table<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            pair<T, U>,
        >: ConstructNodeHashPiecewiseConstructTString<_Args1, T, U>,
    {
        let hash: usize = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as hashing::Call<*const T, ()>>::call(
            *__hash_table::hash_function_mut((*this).this_),
            __key,
        );
        let mut bc: usize = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*__hash_table::key_eq_mut((*this).this_)).call_value_2(
                                __hash_node::<__hash_value_type<T, U>, pair<T, U>>::__get_value(
                                    __hash_node_base::__upcast(nd),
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
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = <__hash_table<
                        __hash_value_type<T, U>,
                        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                        pair<T, U>,
                    > as ConstructNodeHashPiecewiseConstructTString<_Args1, T, U>>::__construct_node_hash(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_2,
                        __args2_3
                    )
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique_2(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2(bc) as usize).max(rt::f32_to_usize(
                            ceil(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                }
                nd = unique_ptr_2::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_tuple<W: Copy>(
        this: *const Self,
        __key: *const T,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut _Args1,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: hashing::Call<*const T, ()>,
        equal_to<T>: small_map::Call<*const T, *const T>,
        __hash_table<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            pair<T, U>,
        >: ConstructNodeHashPiecewiseConstructT<_Args1, tuple_0, T, U, W>,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, V, equal_to<T>> as hashing::Call<*const T, ()>>::call(
            *__hash_table::hash_function_mut((*this).this_),
            __key,
        );
        let mut bc = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*__hash_table::key_eq_mut((*this).this_))
                                .call_value_2(__hash_node::__get_value(__hash_node_base::__upcast(nd)), __key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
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
                    > as ConstructNodeHashPiecewiseConstructT<_Args1, tuple_0, T, U, W>>::__construct_node_hash(
                        (*this).this_,
                        hash,
                        __args2,
                        __args2_2,
                        __args2_3
                    )
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                }
                nd = unique_ptr_2::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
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
    pub unsafe fn call<U: Copy, V: Copy>(
        this: *const Self,
        __key: *const string,
        __args2: U,
        __args2_2: V,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<string, T>, pair<string, T>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<string, T>, pair<string, T>>>>,
        >: rt::Destroy,
        *mut pair<string, T>: memory::ConstructAt<U, V, _Args0, _Args1>,
    {
        let hash = (*__hash_table::hash_function_mut((*this).this_)).call_value(__key);
        let mut bc = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd =
            ptr::null_mut::<__hash_node_base<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*__hash_table::key_eq_mut((*this).this_))
                                .call_value_2(__hash_node::__get_value(__hash_node_base::__upcast(nd)), __key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    unique_ptr_2<
                        __hash_node<__hash_value_type<string, T>, pair<string, T>>,
                        __hash_node_destructor<allocator<__hash_node<__hash_value_type<string, T>, pair<string, T>>>>,
                    >,
                    h = __hash_table::<
                        __hash_value_type<string, T>,
                        __unordered_map_hasher<string, pair<string, T>, HashBasicString, equal_to<string>>,
                        __unordered_map_equal<string, pair<string, T>, equal_to<string>, HashBasicString>,
                        pair<string, T>,
                    >::__construct_node_hash_usize::<_Args0, _Args1, U, V>(
                        (*this).this_, hash, __args2, __args2_2
                    )
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>);
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<
                                            *mut __hash_node<__hash_value_type<string, T>, pair<string, T>>,
                                        >))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>);
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>))
                        .__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>;
                }
                nd = unique_ptr_2::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<__hash_value_type<string, T>, pair<string, T>>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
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
    pub unsafe fn call(
        this: *const Self,
        __key: *const TaggedHeapObject,
        __args2: *mut TaggedHeapObject,
        __args2_2: *mut NativeContextTagInfo,
    ) -> pair<__hash_iterator<*mut HashNodeNativeContextTagInfo>, bool> {
        let hash = (*HashTableNativeContextTagInfo::hash_function_mut((*this).this_)).call_value(*__key);
        let mut bc = HashTableNativeContextTagInfo::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut HashNodeNativeContextTagInfo>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayHeapObjectTagged_4::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*HashTableNativeContextTagInfo::key_eq_mut((*this).this_)).call_value_3(
                                HashNodeNativeContextTagInfo::__get_value(__hash_node_base::__upcast(nd)),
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
                rt::scoped!(unique_ptr_2<HashNodeNativeContextTagInfo, __hash_node_destructor<allocator<HashNodeNativeContextTagInfo>>>, h = HashTableNativeContextTagInfo::__construct_node_hash_usize::<_Args0, NativeContextTagInfo, TaggedHeapObject, NativeContextTagInfo>((*this).this_, hash, *__args2, *__args2_2));
                if (*HashTableNativeContextTagInfo::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableNativeContextTagInfo::max_load_factor_mut((*this).this_)
                {
                    HashTableNativeContextTagInfo::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableNativeContextTagInfo::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableNativeContextTagInfo::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableNativeContextTagInfo::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayHeapObjectTagged_4::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeNativeContextTagInfo>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeNativeContextTagInfo>
                    );
                    // fix up __bucket_list_
                    *UniquePtrArrayHeapObjectTagged_4::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeNativeContextTagInfo>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayHeapObjectTagged_4::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeNativeContextTagInfo>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) =
                            __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                                as *mut __hash_node_base<*mut HashNodeNativeContextTagInfo>);
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeNativeContextTagInfo>))
                        .__next = (*pn).__next;
                    (*pn).__next =
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut HashNodeNativeContextTagInfo>;
                }
                nd = unique_ptr_2::release(&raw mut h) as *mut __hash_node_base<*mut HashNodeNativeContextTagInfo>;
                // increment size
                let p = HashTableNativeContextTagInfo::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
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
    pub unsafe fn call_pair(
        this: *const Self,
        __key: *const T,
        __args2: *mut pair<T, U>,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool>
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, U>, pair<T, U>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, U>, V, W>: hashing::Call<*const T, ()>,
        __unordered_map_equal<T, pair<T, U>, W, V>: CallWithValue<T, U>,
    {
        let hash = <__unordered_map_hasher<T, pair<T, U>, V, W> as hashing::Call<*const T, ()>>::call(
            *HashTableZoneAllocator::hash_function_mut((*this).this_),
            __key,
        );
        let mut bc = HashTableZoneAllocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && <__unordered_map_equal<T, pair<T, U>, W, V> as CallWithValue<T, U>>::call(
                                *HashTableZoneAllocator::key_eq_mut((*this).this_),
                                __hash_node::__get_value(__hash_node_base::__upcast(nd)),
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
                    unique_ptr_2<
                        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
                        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
                    >,
                    h = HashTableZoneAllocator::__construct_node_hash((*this).this_, hash, __args2)
                );
                if (*HashTableZoneAllocator::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableZoneAllocator::max_load_factor_mut((*this).this_)
                {
                    HashTableZoneAllocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableZoneAllocator::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableZoneAllocator::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableZoneAllocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*unique_ptr_2::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash((*unique_ptr_2::arrow(&raw const h)).base.__next),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>);
                    }
                } else {
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                }
                nd = unique_ptr_2::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>;
                // increment size
                let p = HashTableZoneAllocator::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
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
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_string<T: Copy>(
        this: *const Self,
        __key: *const string,
        __args2: T,
    ) -> PairStringHashNodeHashIterator
    where
        string: NewWithZone<T, (), false, (), (), false>,
    {
        let hash = (*(__hash_table::hash_function_mut((*this).this_) as *const __string_hash)).call(__key);
        let mut bc = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<string, string>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayStringHashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*__hash_table::key_eq_mut((*this).this_))
                                .call_string(__hash_node::__get_value(__hash_node_base::__upcast(nd)), __key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    UniquePtrStringHashNode,
                    h = <__hash_table<string, HashBasicString, equal_to<string>>>::__construct_node_hash_3::<
                        T,
                        (),
                        false,
                        (),
                        (),
                    >((*this).this_, hash, __args2)
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayStringHashNode::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(UniquePtrStringHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<string, string>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(UniquePtrStringHashNode::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<string, string>>);
                    // fix up __bucket_list_
                    *UniquePtrArrayStringHashNode::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(UniquePtrStringHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<string, string>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayStringHashNode::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(UniquePtrStringHashNode::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<string, string>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(UniquePtrStringHashNode::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<string, string>>);
                    }
                } else {
                    (*(UniquePtrStringHashNode::arrow(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<string, string>>))
                        .__next = (*pn).__next;
                    (*pn).__next = UniquePtrStringHashNode::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<string, string>>;
                }
                nd = UniquePtrStringHashNode::release(&raw mut h)
                    as *mut __hash_node_base<*mut __hash_node<string, string>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        PairStringHashNodeHashIterator::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, _Hash: Copy, _Equal: Copy, _Args0: Copy>
    HashTableEmplaceUniqueClosure<
        Handle<T>,
        _Hash,
        _Equal,
        ZoneAllocator<Handle<T>>,
        _Args0,
        HashTableZoneAllocator<Handle<T>, _Hash, _Equal, Handle<T>>,
    >
{
    #[inline]
    pub unsafe fn call_handle<U: Copy>(
        this: *const Self,
        __key: *const Handle<T>,
        __args2: U,
    ) -> pair<__hash_iterator<*mut __hash_node<Handle<T>, Handle<T>>>, bool>
    where
        unique_ptr_2<
            __hash_node<Handle<T>, Handle<T>>,
            __hash_node_destructor<ZoneAllocator<__hash_node<Handle<T>, Handle<T>>>>,
        >: rt::Destroy,
        _Hash: Call<DirectHandle<T>>,
        _Equal: CallWithLhs<T>,
        HashTableZoneAllocator<Handle<T>, _Hash, _Equal, Handle<T>>:
            ConstructNodeHashCompilationDependency<U, Handle<T>, Handle<T>, _Args0>,
    {
        let hash = <_Hash as Call<DirectHandle<T>>>::call(
            *HashTableZoneAllocator::hash_function_mut((*this).this_),
            DirectHandle::from_handle(*__key),
        );
        let mut bc = HashTableZoneAllocator::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<Handle<T>, Handle<T>>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && <_Equal as CallWithLhs<T>>::call(
                                *HashTableZoneAllocator::key_eq_mut((*this).this_),
                                DirectHandle::from_handle(*__hash_node::__get_value(__hash_node_base::__upcast(nd))),
                                DirectHandle::from_handle(*__key),
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<__hash_node<Handle<T>, Handle<T>>, __hash_node_destructor<ZoneAllocator<__hash_node<Handle<T>, Handle<T>>>>>, h = <HashTableZoneAllocator<Handle<T>, _Hash, _Equal, Handle<T>> as ConstructNodeHashCompilationDependency<U, Handle<T>, Handle<T>, _Args0>>::__construct_node_hash((*this).this_, hash, __args2));
                if (*HashTableZoneAllocator::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableZoneAllocator::max_load_factor_mut((*this).this_)
                {
                    HashTableZoneAllocator::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableZoneAllocator::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableZoneAllocator::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableZoneAllocator::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<Handle<T>, Handle<T>>>);
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*unique_ptr_2::arrow(&raw const h)).base.__next.is_null() {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash((*unique_ptr_2::arrow(&raw const h)).base.__next),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(unique_ptr_2::get(&raw const h)
                            as *mut __hash_node_base<*mut __hash_node<Handle<T>, Handle<T>>>);
                    }
                } else {
                    (*unique_ptr_2::arrow(&raw const h)).base.__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h)
                        as *mut __hash_node_base<*mut __hash_node<Handle<T>, Handle<T>>>;
                }
                nd = unique_ptr_2::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node<Handle<T>, Handle<T>>>;
                // increment size
                let p = HashTableZoneAllocator::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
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
        *mut _Tp,
        __hash_table<_Tp, hash<_Tp>, equal_to<_Tp>>,
    >
{
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_ref(
        this: *const Self,
        __key: *const _Tp,
        __args2: *mut _Tp,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, _Tp>>, bool>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        _Tp: HashValue + Eq,
    {
        let hash = (*__hash_table::hash_function_mut((*this).this_)).call_6(__key);
        let mut bc = __hash_table::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = ptr::null_mut::<__hash_node_base<*mut __hash_node<_Tp, _Tp>>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::__hash(nd) == hash
                            || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base::__hash(nd) == hash
                            && (*__hash_table::key_eq_mut((*this).this_))
                                .call_3(__hash_node::__get_value(__hash_node_base::__upcast(nd)), __key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(
                    unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>,
                    h = __hash_table::__construct_node_hash_ref((*this).this_, hash, __args2)
                );
                if (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table::max_load_factor_mut((*this).this_)
                {
                    __hash_table::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*__hash_table::size_mut((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table::max_load_factor_mut((*this).this_),
                            ),
                        )),
                    );
                    bc = __hash_table::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::__ptr(&raw mut (*(*this).this_).__first_node);
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::__ptr(
                        unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>
                    );
                    // fix up __bucket_list_
                    *UniquePtrArray::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArray::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::__hash(
                                    (*(unique_ptr_2::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::__ptr(
                            unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>
                        );
                    }
                } else {
                    (*(unique_ptr_2::arrow(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>))
                        .__next = (*pn).__next;
                    (*pn).__next = unique_ptr_2::get(&raw const h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>;
                }
                nd = unique_ptr_2::release(&raw mut h) as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>;
                // increment size
                let p = __hash_table::size_mut((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::with_node(nd), inserted)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTableEmplaceUniqueClosureAllocator<_Tp, _Hash, _Equal, _Args0, T = _Tp> {
    pub this_: *mut __hash_table<_Tp, _Hash, _Equal, T>,
    pub _of: PhantomData<(_Tp, _Hash, _Equal, _Args0, T)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTableEmplaceUniqueClosureTupleTuple<_Hash, _Equal, _Args1, T, U> {
    pub this_: *mut __hash_table<__hash_value_type<T, U>, _Hash, _Equal, pair<T, U>>,
    pub _of: PhantomData<(_Hash, _Equal, _Args1, T, U)>,
}

impl<T: Copy, U: Copy, V: Copy>
    __hash_table<
        __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
        __unordered_map_hasher<T, pair<T, unique_ptr<U, default_delete<U>>>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, unique_ptr<U, default_delete<U>>>, equal_to<T>, V>,
        pair<T, unique_ptr<U, default_delete<U>>>,
    >
{
    #[inline]
    pub unsafe fn __deallocate_node_hash_value_type(
        this: *mut Self,
        __nd: *mut __hash_node<
            __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
            pair<T, unique_ptr<U, default_delete<U>>>,
        >,
    ) where
        U: Dtor<(), (), (), 0, 0, 0>,
    {
        let alloc_ = Self::__node_alloc_mut(this);
        allocator_traits::destroy_pair_3(*alloc_, __hash_node::__get_value(__nd));
        __destroy_at::<
            __hash_node<
                __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
                pair<T, unique_ptr<U, default_delete<U>>>,
            >,
            (),
            (),
            0,
        >(__nd);
        allocator_traits::deallocate(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_hash_value_type_4(
        this: *mut Self,
        __nd: *mut __hash_node<
            __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
            pair<T, unique_ptr<U, default_delete<U>>>,
        >,
    ) where
        U: Dtor<(), (), (), 0, 0, 0>,
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        let alloc_ = Self::__node_alloc_mut(this);
        allocator_traits::destroy_pair_5(*alloc_, __hash_node::__get_value(__nd));
        __destroy_at::<
            __hash_node<
                __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
                pair<T, unique_ptr<U, default_delete<U>>>,
            >,
            (),
            (),
            0,
        >(__nd);
        allocator_traits::deallocate(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_hash_value_type_4(
        this: *mut Self,
        mut __np: *mut __hash_node_base<
            *mut __hash_node<
                __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
                pair<T, unique_ptr<U, default_delete<U>>>,
            >,
        >,
    ) where
        U: Dtor<(), (), (), 0, 0, 0>,
    {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_hash_value_type(this, __hash_node_base::__upcast(__np));
            __np = next;
        }
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_hash_value_type_3(
        this: *mut Self,
        mut __np: *mut __hash_node_base<
            *mut __hash_node<
                __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
                pair<T, unique_ptr<U, default_delete<U>>>,
            >,
        >,
    ) where
        U: Dtor<(), (), (), 0, 0, 0>,
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_hash_value_type_4(this, __hash_node_base::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn destroy_5(this: *mut Self)
    where
        U: Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__deallocate_node_list_hash_value_type_4(this, (*this).__first_node.__next);
        UniquePtrArray::destroy_2(&raw mut (*this).__bucket_list);
    }

    pub unsafe fn destroy_8(this: *mut Self)
    where
        U: Dtor<(), (), (), 0, 0, 0>,
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        Self::__deallocate_node_list_hash_value_type_3(this, (*this).__first_node.__next);
        UniquePtrArray::destroy_2(&raw mut (*this).__bucket_list);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn __construct_node_unique_ptr<W: Copy, X: Copy>(
        this: *mut Self,
        __args: *mut *mut W,
        __args_2: *mut unique_ptr<U, default_delete<U>>,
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
    >
    where
        unique_ptr_2<
            __hash_node<
                __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
                pair<T, unique_ptr<U, default_delete<U>>>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
                        pair<T, unique_ptr<U, default_delete<U>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
        *mut pair<T, unique_ptr<U, default_delete<U>>>: memory::ConstructAt<*mut W, *mut unique_ptr<U, default_delete<U>>, *mut X, unique_ptr<U, default_delete<U>>>,
        __unordered_map_hasher<T, pair<T, unique_ptr<U, default_delete<U>>>, V, equal_to<T>>:
            hashing::Call<pair<T, unique_ptr<U, default_delete<U>>>, ()>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<
                __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
                pair<T, unique_ptr<U, default_delete<U>>>,
            >,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
                        pair<T, unique_ptr<U, default_delete<U>>>,
                    >,
                >,
            >,
        >>::with_ptr_move(
            allocator_traits::allocate::<
                __hash_node<
                    __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
            >(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<
            *mut X,
            unique_ptr<U, default_delete<U>>,
            __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
            T,
            unique_ptr<U, default_delete<U>>,
            allocator<
                __hash_node<
                    __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
            >,
            *mut W,
            *mut unique_ptr<U, default_delete<U>>,
            allocator<
                __hash_node<
                    __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
                    pair<T, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >(unique_ptr_2::deref(&raw const h), /* hash = */ 0, *na, *__args, __args_2);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            <__unordered_map_hasher<T, pair<T, unique_ptr<U, default_delete<U>>>, V, equal_to<T>> as hashing::Call<
                pair<T, unique_ptr<U, default_delete<U>>>,
                (),
            >>::call(
                *Self::hash_function_mut(this), *__hash_node::__get_value(unique_ptr_2::arrow(&raw const h))
            );
        core::mem::forget(_h);
        h
    }
}

impl HashTableStringBasicStringString {
    #[inline]
    pub unsafe fn __deallocate_node_string(this: *mut Self, __nd: *mut HashNodeStringBasicStringString) {
        let alloc_: *mut allocator<HashNodeStringBasicStringString> = Self::__node_alloc_mut(this);
        allocator_traits::destroy_pair::<string, string>(*alloc_, HashNodeStringBasicStringString::__get_value(__nd));
        __destroy_at::<_, (), (), 0>(__nd);
        allocator_traits::deallocate_allocator(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_string(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut HashNodeStringBasicStringString>,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_string(this, __hash_node_base::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn destroy_string(this: *mut Self) {
        Self::__deallocate_node_list_string(this, (*this).__first_node.__next);
        UniquePtrArrayStringHashValueType_8::destroy(&raw mut (*this).__bucket_list);
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy>
    __hash_table<
        __hash_value_type<TypeVector, T>,
        __unordered_map_hasher<TypeVector, pair<TypeVector, T>, hash<TypeVector>, equal_to<TypeVector>>,
        __unordered_map_equal<TypeVector, pair<TypeVector, T>, equal_to<TypeVector>, hash<TypeVector>>,
        pair<TypeVector, T>,
    >
{
    #[inline]
    pub unsafe fn __deallocate_node_type_vector(
        this: *mut Self,
        __nd: *mut __hash_node<__hash_value_type<TypeVector, T>, pair<TypeVector, T>>,
    ) {
        let alloc_: *mut allocator<__hash_node<__hash_value_type<TypeVector, T>, pair<TypeVector, T>>> =
            Self::__node_alloc_mut(this);
        allocator_traits::destroy_type_vector(*alloc_, __hash_node::__get_value(__nd));
        __destroy_at::<_, (), (), 0>(__nd);
        allocator_traits::deallocate_allocator(alloc_, __nd, 1);
    }

    #[inline]
    pub unsafe fn __deallocate_node_list_type_vector(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut __hash_node<__hash_value_type<TypeVector, T>, pair<TypeVector, T>>>,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node_type_vector(this, __hash_node_base::__upcast(__np));
            __np = next;
        }
    }

    pub unsafe fn destroy_2(this: *mut Self) {
        Self::__deallocate_node_list_type_vector(this, (*this).__first_node.__next);
        UniquePtrArray::destroy(&raw mut (*this).__bucket_list);
    }
}

pub type CopyConstructClosureI32 = CopyConstructClosure<
    __hash_value_type<i32, i32>,
    UnorderedMapHasherI32I32,
    UnorderedMapEqualI32I32,
    allocator<pair<i32, i32>>,
    HashTableI32I32Allocator,
>;

#[cfg(feature = "v8")]
pub type CopyConstructClosureBuiltin =
    CopyConstructClosure<Builtin, functional::hash<i32>, equal_to<i32>, allocator<i32>>;

#[cfg(feature = "v8")]
pub type CopyConstructClosureValueNode = CopyConstructClosure<
    __hash_value_type<TupleValueNode, *mut maglev_ir::Node>,
    UnorderedMapHasherI32ValueNode,
    UnorderedMapEqualI32ValueNode,
    ZoneAllocator<pair<TupleValueNode, *mut maglev_ir::Node>>,
    HashTableNodeValueNode,
>;

pub type CopyConstructClosureTraceStateObserver = CopyConstructClosure<
    *mut TraceStateObserver,
    HashPtr<*mut TraceStateObserver>,
    equal_to<*mut TraceStateObserver>,
    allocator<*mut TraceStateObserver>,
>;

impl<_Tp: Copy, _Hash: Copy, _Equal: Copy, T: Copy> Size for __hash_table<_Tp, _Hash, _Equal, T> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { __hash_table::<_Tp, _Hash, _Equal, T>::size(this) }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Hash: Copy, _Equal: Copy, T: Copy> Size for HashTableZoneAllocator<_Tp, _Hash, _Equal, T> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { HashTableZoneAllocator::<_Tp, _Hash, _Equal, T>::size(this) }
}

pub trait ConstructNodeWasmCode<_Args0, _Args1, T, U>: Sized {
    unsafe fn __construct_node(
        this: *mut Self,
        __args: _Args0,
        __args_2: *mut _Args1,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >;
}

#[cfg(feature = "v8")]
pub trait ConstructNode<_Args0, T, U, _Args1>: Sized {
    unsafe fn __construct_node(
        this: *mut Self,
        __args: _Args0,
        __args_2: *mut T,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<U, T>, pair<U, T>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<U, T>, pair<U, T>>>>,
    >;
}

pub trait TryKeyExtractionBlock<_KeyT, T>: Sized {
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: impl Fn(
            *mut pair<_KeyT, T>,
        )
            -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
        + Copy,
        __args: *mut pair<_KeyT, T>,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>;
}

pub trait TryKeyExtractionPiecewiseConstructT<T, U, V, _KeyT, W, _Args1, _Args2, X>: Sized {
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: impl Fn(
            T,
            U,
            V,
        )
            -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, W>, pair<_KeyT, W>>>, bool>
        + Copy,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut _Args2,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, W>, pair<_KeyT, W>>>, bool>;
}

pub trait TryKeyExtraction<T, U, V, _KeyT>: Sized {
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: impl Fn(T) -> pair<__hash_iterator<*mut __hash_node<U, V>>, bool> + Copy,
        __args: T,
    ) -> pair<__hash_iterator<*mut __hash_node<U, V>>, bool>;
}

pub trait TryKeyExtractionPiecewiseConstructTJsDispatchHandle<_Args1, _Args2, _KeyT, T>: Sized {
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: impl Fn(
            piecewise_construct_t,
            _Args1,
            _Args2,
        )
            -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>
        + Copy,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut _Args2,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, T>, pair<_KeyT, T>>>, bool>;
}

pub trait TryKeyExtractionPiecewiseConstructTIsize<_KeyT, T>: Sized {
    unsafe fn __try_key_extraction(
        __with_key: Self,
        __without_key: impl Fn(
            *const piecewise_construct_t,
            *mut tuple_1<*const _KeyT>,
            *mut tuple_0,
        ) -> pair<
            __hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, *mut T>, pair<_KeyT, *mut T>>>,
            bool,
        > + Copy,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const _KeyT>,
        __args_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<_KeyT, *mut T>, pair<_KeyT, *mut T>>>, bool>;
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Hash: Copy> EmplaceUnique<_Tp> for __hash_table<_Tp, _Hash, equal_to<_Tp>>
where
    unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
    _Hash: hashing::Call<_Tp, ()>,
    equal_to<_Tp>: small_map::Call<_Tp, _Tp>,
    *mut __hash_node<_Tp, _Tp>:
        ConstructAt<allocator<__hash_node<_Tp, _Tp>>, _Tp, *mut allocator<__hash_node<_Tp, _Tp>>, _Tp>,
{
    #[inline(always)]
    unsafe fn __emplace_unique(
        this: *mut Self,
        __args: *mut _Tp,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, _Tp>>, bool> {
        <__hash_table<_Tp, _Hash, equal_to<_Tp>>>::__emplace_unique_move(this, __args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableOperation as EmplaceUnique<*const Operation>: __emplace_unique(this: *mut Self, __args: *mut *const Operation) -> PairOperationHashIterator = Self::__emplace_unique);

#[cfg(feature = "v8")]
impl<_Args1: Copy, _Args2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    unordered_map::EmplaceUnique<_Args1, _Args2, T, U, W, X>
    for __hash_table<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
        pair<T, U>,
    >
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
        _Args1,
        _Args2,
        Self,
    >: TryKeyExtractionPiecewiseConstructT<
            *const piecewise_construct_t,
            *mut _Args1,
            *mut _Args2,
            T,
            U,
            _Args1,
            _Args2,
            W,
        >,
    *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            piecewise_construct_t,
            _Args1,
            _Args2,
            X,
        >,
    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: hashing::Call<*const pair<T, U>, ()>,
    __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>: small_map::Call<*const pair<T, U>, *const pair<T, U>>,
{
    #[inline(always)]
    unsafe fn __emplace_unique(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut _Args2,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool> {
        __hash_table::<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            pair<T, U>,
        >::__emplace_unique_tuple::<_Args1, _Args2, W, X>(this, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableProfileNode as unordered_map::EmplaceUnique<tuple_1_2<*mut CodeEntryAndPosition>, tuple_0, CodeEntryAndPosition, *mut ProfileNode, (), ()>: __emplace_unique(this: *mut Self, __args: *const piecewise_construct_t, __args_2: *mut tuple_1_2<*mut CodeEntryAndPosition>, __args_3: *mut tuple_0) -> pair<__hash_iterator<*mut HashNodeProfileNode>, bool> = Self::__emplace_unique_code_entry_and_position);
#[cfg(feature = "v8")]
rt::forward!(HashTableModule as EmplaceUnique<Handle<Module>>: __emplace_unique(this: *mut Self, __args: *mut Handle<Module>) -> pair<HashIteratorModule, bool> = Self::__emplace_unique_module);

pub trait Call<T>: Sized {
    unsafe fn call(this: Self, module: T) -> usize;
}

#[cfg(feature = "v8")]
pub trait CallWithLhs<T>: Sized {
    unsafe fn call(this: Self, lhs: DirectHandle<T>, rhs: DirectHandle<T>) -> bool;
}

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureIsizePair = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<pair<isize, i8>, *mut Node>,
    UnorderedMapHasherI8Isize,
    UnorderedMapEqualI8Isize,
    ZoneAllocatorIsize,
    tuple_1<*const pair<isize, i8>>,
    tuple_0,
    HashTableNodeIsizePair,
>;

pub type HashTableEmplaceUniqueClosureU32TupleI32 = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<u32, i32>,
    UnorderedMapHasherI32U32,
    UnorderedMapEqualI32U32,
    allocator<pair<u32, i32>>,
    tuple_1<*const u32>,
    tuple_0,
    HashTableI32U32Allocator,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureStringMoveInstanceType = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<string, InstanceType>,
    UnorderedMapHasherI8CharTraitsInstanceType,
    UnorderedMapEqualI8CharTraitsInstanceType,
    allocator<pair<string, InstanceType>>,
    tuple_1_2<*mut string>,
    tuple_0,
    HashTableInstanceType,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureStringHandleHash = HashTableEmplaceUniqueClosure<
    Handle<String>,
    HandleHash<String>,
    HandleEqualTo<String>,
    ZoneAllocator<Handle<String>>,
    *const Handle<String>,
    HashTableStringHandleHash,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureMutablePageTuple = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeTypedSlots,
    UnorderedMapHasherTypedSlots,
    UnorderedMapEqualTypedSlots,
    allocator<PairMutablePage>,
    tuple_1<*const *mut MutablePage>,
    tuple_0,
    __hash_table<HashValueTypeTypedSlots, UnorderedMapHasherTypedSlots, UnorderedMapEqualTypedSlots, PairMutablePage>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureBlockBlock = HashTableEmplaceUniqueClosure<
    *mut cfg::Block,
    HashPtr<*mut cfg::Block>,
    equal_to<*mut cfg::Block>,
    allocator<*mut cfg::Block>,
    *const *mut cfg::Block,
    HashTableBlockBlock,
>;

pub type HashTableEmplaceUniqueClosureVoidVoid = HashTableEmplaceUniqueClosure<
    *mut rt::c_void,
    HashPtr<*mut rt::c_void>,
    equal_to<*mut rt::c_void>,
    allocator<*mut rt::c_void>,
    *const *mut rt::c_void,
    HashTableVoidVoid,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureHeapObjectHandle = HashTableEmplaceUniqueClosure<
    Handle<HeapObject>,
    HandleHash<HeapObject>,
    HandleEqualTo<HeapObject>,
    allocator<Handle<HeapObject>>,
    *const Handle<HeapObject>,
    HashTableHeapObjectHandle,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureDeoptFrame = HashTableEmplaceUniqueClosure<
    *const DeoptFrame,
    HashPtr<*const DeoptFrame>,
    equal_to<*const DeoptFrame>,
    allocator<*const DeoptFrame>,
    *const *const DeoptFrame,
    HashTableDeoptFrame,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureVirtualObject = HashTableEmplaceUniqueClosure<
    *const VirtualObject,
    HashPtr<*const VirtualObject>,
    equal_to<*const VirtualObject>,
    allocator<*const VirtualObject>,
    *const *const VirtualObject,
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
    tuple_1_2<*mut i32>,
    tuple_0,
    HashTableVariable,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureShufflePackNodeRef = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<OpIndex, ZoneVector<*mut ShufflePackNode>>,
    UnorderedMapHasherShufflePackNode,
    UnorderedMapEqualShufflePackNode,
    ZoneAllocator<pair<OpIndex, ZoneVector<*mut ShufflePackNode>>>,
    *mut OpIndex,
    ZoneVector<*mut ShufflePackNode>,
    HashTableShufflePackNode,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureShufflePackNode = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<OpIndex, ZoneVector<*mut ShufflePackNode>>,
    UnorderedMapHasherShufflePackNode,
    UnorderedMapEqualShufflePackNode,
    ZoneAllocator<pair<OpIndex, ZoneVector<*mut ShufflePackNode>>>,
    *const OpIndex,
    ZoneVector<*mut ShufflePackNode>,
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
    tuple_1<*const i32>,
    tuple_0,
    HashTableI32I32Allocator,
>;

pub type HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair = HashTableEmplaceUniqueClosure<
    __hash_value_type<i32, i32>,
    UnorderedMapHasherI32I32,
    UnorderedMapEqualI32I32,
    allocator<pair<i32, i32>>,
    *const pair<i32, i32>,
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
    *mut Tagged<EphemeronHashTable>,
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

pub type HashTableEmplaceUniqueClosureNodeType =
    HashTableEmplaceUniqueClosure<u32, functional::hash<u32>, equal_to<u32>, allocator<u32>, *const u32, HashTableU32>;

pub type HashTableEmplaceUniqueClosureU32TupleU32 = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<u32, u32>,
    UnorderedMapHasherU32U32,
    UnorderedMapEqualU32U32,
    allocator<pair<u32, u32>>,
    tuple_1<*const u32>,
    tuple_0,
    HashTableU32U32,
>;

pub type HashTableEmplaceUniqueClosureU32RefU32 = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<u32, u32>,
    UnorderedMapHasherU32U32,
    UnorderedMapEqualU32U32,
    allocator<pair<u32, u32>>,
    *mut u32,
    *mut u32,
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

pub type HashTableEmplaceUniqueClosureU32MoveU32 = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<u32, u32>,
    UnorderedMapHasherU32U32,
    UnorderedMapEqualU32U32,
    allocator<pair<u32, u32>>,
    tuple_1_2<*mut u32>,
    tuple_0,
    HashTableU32U32,
>;

#[cfg(feature = "unittests")]
pub type HashTableEmplaceUniqueClosureU32MoveBranchHintMap = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<u32, BranchHintMap>,
    UnorderedMapHasherBranchHintMap,
    UnorderedMapEqualBranchHintMap,
    allocator<pair<u32, BranchHintMap>>,
    tuple_1_2<*mut u32>,
    tuple_0,
    HashTableBranchHintMap,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureBranchHintMap = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<u32, BranchHintMap>,
    UnorderedMapHasherBranchHintMap,
    UnorderedMapEqualBranchHintMap,
    allocator<pair<u32, BranchHintMap>>,
    *mut u32,
    BranchHintMap,
    HashTableBranchHintMap,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureOpIndexZoneAllocator = HashTableEmplaceUniqueClosure<
    OpIndex,
    hash<OpIndex>,
    equal_to<OpIndex>,
    ZoneAllocator<OpIndex>,
    *const OpIndex,
    HashTableOpIndexOpIndexZoneAllocator,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNativeModule = HashTableEmplaceUniqueClosure<
    *mut NativeModule,
    HashPtr<*mut NativeModule>,
    equal_to<*mut NativeModule>,
    allocator<*mut NativeModule>,
    *const *mut NativeModule,
    HashTableNativeModule,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32TupleValue = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, Global<v8_value::Value>>,
    UnorderedMapHasherValueGlobal,
    UnorderedMapEqualValueGlobal,
    allocator<pair<i32, Global<v8_value::Value>>>,
    tuple_1<*const i32>,
    tuple_0,
    HashTableValue,
>;

pub type HashTableEmplaceUniqueClosureUsizeUsize = HashTableEmplaceUniqueClosure<
    usize,
    functional::hash<usize>,
    equal_to<usize>,
    allocator<usize>,
    *const usize,
    HashTableUsizeUsize,
>;

pub type HashTableEmplaceUniqueClosureUsizeUsizeRef = HashTableEmplaceUniqueClosure<
    usize,
    functional::hash<usize>,
    equal_to<usize>,
    allocator<usize>,
    *mut usize,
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
    tuple_1<*const *mut AsyncCompileJob>,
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
    tuple_1<*const String16>,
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
    tuple_1_2<*mut string>,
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
    tuple_1<*const StackEntryWrapperCacheKey>,
    tuple_0,
    HashTableWasmWrapperHandleWeakPtrStackEntryWrapperCacheKey,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNodeNodeZoneAllocator = HashTableEmplaceUniqueClosure<
    *mut Node,
    hash<*mut Node>,
    equal_to<*mut Node>,
    ZoneAllocator<*mut Node>,
    *const *mut Node,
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
    __hash_value_type<Handle<String>, Handle<Object>>,
    UnorderedMapHasherString,
    UnorderedMapEqualString,
    ZoneAllocatorStringPair,
    pair<Handle<String>, Handle<Cell>>,
    HashTableObjectString,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureV8RuntimeAgentImpl = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<*mut V8RuntimeAgentImpl, i32>,
    UnorderedMapHasherI32V8RuntimeAgentImpl,
    UnorderedMapEqualI32V8RuntimeAgentImpl,
    allocator<pair<*mut V8RuntimeAgentImpl, i32>>,
    tuple_1<*const *mut V8RuntimeAgentImpl>,
    tuple_0,
    HashTableI32V8RuntimeAgentImpl,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureCluster = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<Builtin, *mut Cluster>,
    UnorderedMapHasherCluster,
    UnorderedMapEqualCluster,
    allocator<pair<Builtin, *mut Cluster>>,
    *mut Builtin,
    *mut Cluster,
    HashTableCluster,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureBuiltinTupleCluster = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Builtin, *mut Cluster>,
    UnorderedMapHasherCluster,
    UnorderedMapEqualCluster,
    allocator<pair<Builtin, *mut Cluster>>,
    tuple_1<*const i32>,
    tuple_0,
    HashTableCluster,
>;

#[cfg(feature = "redline")]
pub type HashTableEmplaceUniqueClosureStatementVector = HashTableEmplaceUniqueClosure<
    *mut vector<*mut Statement, allocator<*mut Statement>>,
    HashPtr<*mut vector<*mut Statement, allocator<*mut Statement>>>,
    equal_to<*mut vector<*mut Statement, allocator<*mut Statement>>>,
    allocator<*mut vector<*mut Statement, allocator<*mut Statement>>>,
    *const *mut vector<*mut Statement, allocator<*mut Statement>>,
    HashTableStatementVector,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureString16TupleI32UnorderedSet = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<String16, UnorderedSetI32EqualTo>,
    UnorderedMapHasherI32UnorderedSet,
    UnorderedMapEqualI32UnorderedSet,
    allocator<pair<String16, UnorderedSetI32EqualTo>>,
    tuple_1<*const String16>,
    tuple_0,
    HashTableI32UnorderedSet,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNodeNodeHashCode = HashTableEmplaceUniqueClosure<
    *mut Node,
    NodeHashCode,
    NodeEquals,
    ZoneAllocator<*mut Node>,
    *const *mut Node,
    HashTableZoneAllocator<*mut Node, NodeHashCode, NodeEquals, *mut Node>,
>;

#[cfg(feature = "redline")]
pub type HashTableEmplaceUniqueClosureStringView = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<string_view, BindingInfo>,
    UnorderedMapHasherI8CharTraitsStringView,
    UnorderedMapEqualI8CharTraitsStringView,
    allocator<pair<string_view, BindingInfo>>,
    tuple_1_2<*mut string_view>,
    tuple_1_2<*mut BindingInfo>,
    HashTableBindingInfo,
>;

pub type HashTableEmplaceUniqueClosureStringTupleUsize = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<string, usize>,
    UnorderedMapHasherI8CharTraitsUsize,
    UnorderedMapEqualI8CharTraitsUsize,
    allocator<pair<string, usize>>,
    tuple_1<*const string>,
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
    *const string,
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
    __hash_value_type<*mut MutablePage, isize>,
    UnorderedMapHasherIsize,
    UnorderedMapEqualIsize,
    allocator<pair<*mut MutablePage, isize>>,
    tuple_1_2<*mut *mut MutablePage>,
    tuple_0,
    HashTableIsizeMutablePage,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureFeedbackSource = HashTableEmplaceUniqueClosure<
    __hash_value_type<FeedbackSource, *const ProcessedFeedback>,
    UnorderedMapHasherProcessedFeedback,
    UnorderedMapEqualProcessedFeedback,
    ZoneAllocator<pair<FeedbackSource, *const ProcessedFeedback>>,
    pair<FeedbackSource, *const ProcessedFeedback>,
    HashTableProcessedFeedback,
>;

pub type HashTableEmplaceUniqueClosureI32TupleI32Vector = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeI32VectorI32,
    UnorderedMapHasherI32VectorI32,
    UnorderedMapEqualI32VectorI32,
    allocator<PairI32ConstI32Vector>,
    tuple_1<*const i32>,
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
    tuple_1<*const Bytecode>,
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
    tuple_1<*const usize>,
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
    *mut i32,
    *mut Constant,
    HashTableConstant,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureStringTupleLocalLabel = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<string, optional<*mut Binding<LocalLabel>>>,
    UnorderedMapHasherI8CharTraitsLocalLabel,
    UnorderedMapEqualI8CharTraitsLocalLabel,
    AllocatorStringPairLocalLabel,
    tuple_1<*const string>,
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
    tuple_1<*const usize>,
    tuple_0,
    HashTableUsizeUsizeHashValueType,
>;

pub type HashTableEmplaceUniqueClosureUsizeRef = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<usize, usize>,
    UnorderedMapHasherUsizeUsize,
    UnorderedMapEqualUsizeUsize,
    allocator<pair<usize, usize>>,
    *mut usize,
    *mut usize,
    HashTableUsizeUsizeHashValueType,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureString16TupleI32Pair = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<String16, VectorI32PairI32>,
    UnorderedMapHasherI32Pair,
    UnorderedMapEqualI32Pair,
    allocator<pair<String16, VectorI32PairI32>>,
    tuple_1<*const String16>,
    tuple_0,
    HashTableI32Pair,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32PairTuple = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<pair<i32, i8>, *mut Node>,
    UnorderedMapHasherI8I32,
    UnorderedMapEqualI8I32,
    ZoneAllocatorI32Pair,
    tuple_1<*const pair<i32, i8>>,
    tuple_0,
    HashTableNodeI32Pair,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureStringStringHandleHash = HashTableEmplaceUniqueClosure<
    Handle<String>,
    StringHandleHash,
    StringHandleEqual,
    ZoneAllocator<Handle<String>>,
    *const Handle<String>,
    HashTableStringStringHandleHash,
>;

pub type HashTableEmplaceUniqueClosureVoidPtr = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<*const rt::c_void, *mut *const rt::c_void>,
    UnorderedMapHasherVoidPtr,
    UnorderedMapEqualVoidPtr,
    allocator<pair<*const rt::c_void, *mut *const rt::c_void>>,
    *mut *const rt::c_void,
    *mut *mut *const rt::c_void,
    HashTableVoidPtr,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureTypeVectorType = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<TypeVector, *const Type>,
    UnorderedMapHasherTypeType,
    UnorderedMapEqualTypeType,
    allocator<pair<TypeVector, *const Type>>,
    tuple_1<*const TypeVector>,
    tuple_0,
    HashTableType,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureExpressionMove = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<*const Expression, *const Identifier>,
    UnorderedMapHasherIdentifier,
    UnorderedMapEqualIdentifier,
    allocator<pair<*const Expression, *const Identifier>>,
    tuple_1_2<*mut *const Expression>,
    tuple_0,
    HashTableIdentifierExpression,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureExpressionTuple = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<*const Expression, *const Identifier>,
    UnorderedMapHasherIdentifier,
    UnorderedMapEqualIdentifier,
    allocator<pair<*const Expression, *const Identifier>>,
    tuple_1<*const *const Expression>,
    tuple_0,
    HashTableIdentifierExpression,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureAllocationObserver = HashTableEmplaceUniqueClosure<
    *mut AllocationObserver,
    HashPtr<*mut AllocationObserver>,
    equal_to<*mut AllocationObserver>,
    allocator<*mut AllocationObserver>,
    *const *mut AllocationObserver,
    HashTableAllocationObserver,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureWasmCode = HashTableEmplaceUniqueClosure<
    *mut WasmCode,
    HashPtr<*mut WasmCode>,
    equal_to<*mut WasmCode>,
    allocator<*mut WasmCode>,
    *mut WasmCode,
    HashTableWasmCode,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureWasmCode_2 = HashTableEmplaceUniqueClosure<
    *mut WasmCode,
    HashPtr<*mut WasmCode>,
    equal_to<*mut WasmCode>,
    allocator<*mut WasmCode>,
    *const *mut WasmCode,
    HashTableWasmCode,
>;

#[cfg(feature = "unittests")]
pub type HashTableEmplaceUniqueClosureMutrtcvoid = HashTableEmplaceUniqueClosure_2<
    HashValueTypeCrashKeyStoreEntry,
    UnorderedMapHasherI8CharTraitsCrashKeyStoreEntry,
    UnorderedMapEqualI8CharTraitsCrashKeyStoreEntry,
    allocator<PairStringBasicStringCrashKeyStoreEntry>,
    *mut *const i8,
    *mut rt::c_void,
    __hash_table<
        HashValueTypeCrashKeyStoreEntry,
        UnorderedMapHasherI8CharTraitsCrashKeyStoreEntry,
        UnorderedMapEqualI8CharTraitsCrashKeyStoreEntry,
        PairStringBasicStringCrashKeyStoreEntry,
    >,
>;

pub type HashTableEmplaceUniqueClosureI32Ptr = HashTableEmplaceUniqueClosure<
    *mut i32,
    HashPtr<*mut i32>,
    equal_to<*mut i32>,
    allocator<*mut i32>,
    *const *mut i32,
    HashTableI32Ptr,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureDeclarable = HashTableEmplaceUniqueClosure<
    __hash_value_type<*const Declarable, usize>,
    UnorderedMapHasherUsizeDeclarable,
    UnorderedMapEqualUsizeDeclarable,
    allocator<pair<*const Declarable, usize>>,
    pair<*const Declarable, usize>,
    HashTableUsizeDeclarable,
>;

pub type HashTableEmplaceUniqueClosureVoidUsize = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<usize, *mut rt::c_void>,
    UnorderedMapHasherVoidUsize,
    UnorderedMapEqualVoidUsize,
    allocator<pair<usize, *mut rt::c_void>>,
    *const usize,
    *const *mut rt::c_void,
    HashTableVoidUsize,
>;

#[cfg(feature = "shell")]
pub type HashTableEmplaceUniqueClosureDynamicImportData = HashTableEmplaceUniqueClosure<
    *mut DynamicImportData,
    HashPtr<*mut DynamicImportData>,
    equal_to<*mut DynamicImportData>,
    allocator<*mut DynamicImportData>,
    *const *mut DynamicImportData,
    HashTableDynamicImportData,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureDeoptFrameMove = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<*const DeoptFrame, i32>,
    UnorderedMapHasherI32DeoptFrame,
    UnorderedMapEqualI32DeoptFrame,
    allocator<pair<*const DeoptFrame, i32>>,
    tuple_1_2<*mut *const DeoptFrame>,
    tuple_0,
    HashTableI32DeoptFrame,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureDeoptFrameTuple = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<*const DeoptFrame, i32>,
    UnorderedMapHasherI32DeoptFrame,
    UnorderedMapEqualI32DeoptFrame,
    allocator<pair<*const DeoptFrame, i32>>,
    tuple_1<*const *const DeoptFrame>,
    tuple_0,
    HashTableI32DeoptFrame,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureOpIndexMove = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<OpIndex, ValueType>,
    UnorderedMapHasherValueType,
    UnorderedMapEqualValueType,
    ZoneAllocator<pair<OpIndex, ValueType>>,
    tuple_1_2<*mut OpIndex>,
    tuple_0,
    HashTableValueType,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureStringTupleDeclarable = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeDeclarable,
    UnorderedMapHasherI8CharTraitsDeclarable,
    UnorderedMapEqualI8CharTraitsDeclarable,
    allocator<PairStringBasicStringDeclarable>,
    tuple_1<*const string>,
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
    __hash_value_type<*mut Isolate, *mut WasmGCForegroundTask>,
    UnorderedMapHasherWasmGCForegroundTask,
    UnorderedMapEqualWasmGCForegroundTask,
    allocator<pair<*mut Isolate, *mut WasmGCForegroundTask>>,
    tuple_1<*const *mut Isolate>,
    tuple_0,
    HashTableWasmGCForegroundTask,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32MoveObject = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, Handle<Object>>,
    UnorderedMapHasherObject,
    UnorderedMapEqualObject,
    allocator<pair<i32, Handle<Object>>>,
    tuple_1_2<*mut i32>,
    tuple_0,
    HashTableObjectI32,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureString16TupleI32Vector = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeI32VectorString16,
    UnorderedMapHasherI32VectorString16,
    UnorderedMapEqualI32VectorString16,
    allocator<PairString16ConstI32>,
    tuple_1<*const String16>,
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
    tuple_1_2<*mut ScriptType>,
    tuple_0,
    HashTableI32ScriptType,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureSourceTextModule = HashTableEmplaceUniqueClosure<
    Tagged<SourceTextModule>,
    ModuleHash,
    equal_to<Tagged<SourceTextModule>>,
    ZoneAllocator<Tagged<SourceTextModule>>,
    *const Tagged<SourceTextModule>,
    HashTableSourceTextModule,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32UnorderedMap = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<Builtin, UnorderedMapBuiltin>,
    UnorderedMapHasherI32UnorderedMap,
    UnorderedMapEqualI32UnorderedMap,
    allocator<pair<Builtin, UnorderedMapBuiltin>>,
    *mut Builtin,
    UnorderedMapBuiltin,
    HashTableI32UnorderedMap,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureCallProbabilities = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<Builtin, CallProbabilities>,
    UnorderedMapHasherCallProbabilities,
    UnorderedMapEqualCallProbabilities,
    allocator<pair<Builtin, CallProbabilities>>,
    *mut Builtin,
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
    *const i8,
    HashPtr<*const i8>,
    equal_to<*const i8>,
    allocator<*const i8>,
    *const i8,
    HashTableStrStr,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureCanonicalSingletonGroup = HashTableEmplaceUniqueClosure<
    CanonicalSingletonGroup,
    hash<CanonicalSingletonGroup>,
    equal_to<CanonicalSingletonGroup>,
    allocator<CanonicalSingletonGroup>,
    *mut CanonicalSingletonGroup,
    HashTableCanonicalSingletonGroup,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32TupleString16 = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, String16>,
    UnorderedMapHasherString16,
    UnorderedMapEqualString16,
    allocator<pair<i32, String16>>,
    tuple_1<*const i32>,
    tuple_0,
    HashTableString16,
>;

#[cfg(feature = "unittests")]
pub type HashTableEmplaceUniqueClosureI32MoveString16 = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, String16>,
    UnorderedMapHasherString16,
    UnorderedMapEqualString16,
    allocator<pair<i32, String16>>,
    tuple_1_2<*mut i32>,
    tuple_0,
    HashTableString16,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureLoadOp = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<*const LoadOp, *const Simd128ReplaceLaneOp>,
    UnorderedMapHasherSimd128ReplaceLaneOp,
    UnorderedMapEqualSimd128ReplaceLaneOp,
    ZoneAllocator<pair<*const LoadOp, *const Simd128ReplaceLaneOp>>,
    tuple_1<*const *const LoadOp>,
    tuple_0,
    HashTableSimd128ReplaceLaneOp,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureBasicBlockTupleNodeBase = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeNodeBase,
    UnorderedMapHasherNodeBase,
    UnorderedMapEqualNodeBase,
    allocator<PairBasicBlockConstNodeBase>,
    tuple_1<*const *const BasicBlock>,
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
    __hash_value_type<*const rt::c_void, weak_ptr<BackingStore>>,
    UnorderedMapHasherBackingStore,
    UnorderedMapEqualBackingStore,
    allocator<pair<*const rt::c_void, weak_ptr<BackingStore>>>,
    pair<*const rt::c_void, weak_ptr<BackingStore>>,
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
    __hash_value_type<i32, SnapshotTableKey<*const ValueNode, NoKeyData>>,
    UnorderedMapHasherValueNode,
    UnorderedMapEqualValueNode,
    ZoneAllocatorI32ValueNode,
    pair<i32, SnapshotTableKey<*const ValueNode, NoKeyData>>,
    HashTableValueNode,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureOperation = HashTableEmplaceUniqueClosure<
    *const Operation,
    hash<*const Operation>,
    equal_to<*const Operation>,
    ZoneAllocator<*const Operation>,
    *const Operation,
    HashTableOperation,
>;

#[cfg(feature = "redline")]
pub type HashTableEmplaceUniqueClosureStringTupleAction = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<string, Action>,
    UnorderedMapHasherI8CharTraitsAction,
    UnorderedMapEqualI8CharTraitsAction,
    allocator<pair<string, Action>>,
    tuple_1<*const string>,
    tuple_0,
    HashTableAction,
>;

pub type HashTableEmplaceUniqueClosureStringMoveBool = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<string, bool>,
    UnorderedMapHasherI8CharTraitsBool,
    UnorderedMapEqualI8CharTraitsBool,
    allocator<pair<string, bool>>,
    tuple_1_2<*mut string>,
    tuple_0,
    HashTableBoolString,
>;

pub type HashTableEmplaceUniqueClosureStringHashValueTypeI8 = HashTableEmplaceUniqueClosure<
    __hash_value_type<string, bool>,
    UnorderedMapHasherI8CharTraitsBool,
    UnorderedMapEqualI8CharTraitsBool,
    allocator<pair<string, bool>>,
    pair<*mut i8, bool>,
    HashTableBoolString,
>;

pub type HashTableEmplaceUniqueClosureVoidHashValueTypeUsize = HashTableEmplaceUniqueClosure<
    __hash_value_type<*mut rt::c_void, usize>,
    UnorderedMapHasherUsizeVoid_2,
    UnorderedMapEqualUsizeVoid_2,
    allocator<pair<*mut rt::c_void, usize>>,
    pair<*mut rt::c_void, usize>,
    HashTableUsizeVoid_2,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureOpIndexTuple = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<OpIndex, *mut PackNode>,
    UnorderedMapHasherPackNode,
    UnorderedMapEqualPackNode,
    ZoneAllocator<pair<OpIndex, *mut PackNode>>,
    tuple_1<*const OpIndex>,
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
    *const TaggedHeapObject,
    __hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureHeapObjectTaggedRef = HashTableEmplaceUniqueClosure<
    TaggedHeapObject,
    ObjectHasher,
    KeyEqualSafe,
    allocator<TaggedHeapObject>,
    *mut TaggedHeapObject,
    __hash_table<TaggedHeapObject, ObjectHasher, KeyEqualSafe>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureClassType = HashTableEmplaceUniqueClosure<
    *const ClassType,
    HashPtr<*const ClassType>,
    equal_to<*const ClassType>,
    allocator<*const ClassType>,
    *const ClassType,
    HashTableClassType,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureModule = HashTableEmplaceUniqueClosure<
    Handle<Module>,
    ModuleHandleHash,
    ModuleHandleEqual,
    ZoneAllocator<Handle<Module>>,
    Handle<Module>,
    HashTableModule,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureModuleHandle_2 = HashTableEmplaceUniqueClosure<
    Handle<Module>,
    ModuleHandleHash,
    ModuleHandleEqual,
    ZoneAllocator<Handle<Module>>,
    *const Handle<Module>,
    HashTableModule,
>;

pub type HashTableEmplaceUniqueClosureBuiltinRef =
    HashTableEmplaceUniqueClosure<i32, functional::hash<i32>, equal_to<i32>, allocator<i32>, *mut i32, HashTableI32I32>;

pub type HashTableEmplaceUniqueClosureBuiltin = HashTableEmplaceUniqueClosure<
    i32,
    functional::hash<i32>,
    equal_to<i32>,
    allocator<i32>,
    *const i32,
    HashTableI32I32,
>;

pub type HashTableEmplaceUniqueClosureUsizeHashValueTypeStr = HashTableEmplaceUniqueClosure<
    __hash_value_type<usize, *const u8>,
    UnorderedMapHasherStr,
    UnorderedMapEqualStr,
    allocator<pair<usize, *const u8>>,
    pair<usize, *const u8>,
    HashTableStrUsize,
>;

pub type HashTableEmplaceUniqueClosureVoidHashValueTypeUsize_2 = HashTableEmplaceUniqueClosure<
    __hash_value_type<*const rt::c_void, usize>,
    UnorderedMapHasherUsizeVoid,
    UnorderedMapEqualUsizeVoid,
    allocator<pair<*const rt::c_void, usize>>,
    pair<*const rt::c_void, usize>,
    HashTableUsizeVoid,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureInstanceTypeTuple = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<InstanceType, UnorderedMapI32String>,
    UnorderedMapHasherStringUnorderedMap,
    UnorderedMapEqualStringUnorderedMap,
    allocator<pair<InstanceType, UnorderedMapI32String>>,
    tuple_1<*const InstanceType>,
    tuple_0,
    HashTableStringUnorderedMap,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureInstanceTypeMove = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<InstanceType, UnorderedMapI32String>,
    UnorderedMapHasherStringUnorderedMap,
    UnorderedMapEqualStringUnorderedMap,
    allocator<pair<InstanceType, UnorderedMapI32String>>,
    tuple_1_2<*mut InstanceType>,
    tuple_0,
    HashTableStringUnorderedMap,
>;

pub type HashTableEmplaceUniqueClosureU32I32 =
    HashTableEmplaceUniqueClosure<u32, functional::hash<u32>, equal_to<u32>, allocator<u32>, *mut i32, HashTableU32>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNodeVector = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<*mut Node, NodeVector>,
    UnorderedMapHasherNodeVector,
    UnorderedMapEqualNodeVector,
    ZoneAllocator<pair<*mut Node, NodeVector>>,
    *mut *mut Node,
    NodeVector,
    HashTableNodeVector,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureModuleTypeIndex = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<FunctionSig, ModuleTypeIndex>,
    UnorderedMapHasherFunctionSig,
    UnorderedMapEqualFunctionSig,
    ZoneAllocator<pair<FunctionSig, ModuleTypeIndex>>,
    *const FunctionSig,
    *mut ModuleTypeIndex,
    HashTableModuleTypeIndex,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureZone = HashTableEmplaceUniqueClosure<
    *const Zone,
    HashPtr<*const Zone>,
    equal_to<*const Zone>,
    allocator<*const Zone>,
    *const *const Zone,
    HashTableZone,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureMemoryChunk = HashTableEmplaceUniqueClosure<
    *const MemoryChunk,
    HashMemoryChunk,
    equal_to<*const MemoryChunk>,
    allocator<*const MemoryChunk>,
    *const MemoryChunk,
    __hash_table<*const MemoryChunk, HashMemoryChunk, equal_to<*const MemoryChunk>>,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32TupleNode = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, *mut Node>,
    UnorderedMapHasherNodeI32,
    UnorderedMapEqualNodeI32,
    ZoneAllocator<pair<i32, *mut Node>>,
    tuple_1<*const i32>,
    tuple_0,
    HashTableNodeI32ZoneAllocator,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureProfileStackTrace = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<i32, ProfileStackTrace>,
    UnorderedMapHasherProfileStackTrace,
    UnorderedMapEqualProfileStackTrace,
    allocator<pair<i32, ProfileStackTrace>>,
    *mut i32,
    ProfileStackTrace,
    HashTableProfileStackTrace,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureString16Move = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<String16, *mut PropertyPreview>,
    UnorderedMapHasherPropertyPreview,
    UnorderedMapEqualPropertyPreview,
    allocator<pair<String16, *mut PropertyPreview>>,
    tuple_1_2<*mut String16>,
    tuple_0,
    HashTablePropertyPreview,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureString16TuplePropertyPreview = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<String16, *mut PropertyPreview>,
    UnorderedMapHasherPropertyPreview,
    UnorderedMapEqualPropertyPreview,
    allocator<pair<String16, *mut PropertyPreview>>,
    tuple_1<*const String16>,
    tuple_0,
    HashTablePropertyPreview,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNodeTupleBool = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<*mut Node, bool>,
    UnorderedMapHasherBool,
    UnorderedMapEqualBool,
    ZoneAllocator<pair<*mut Node, bool>>,
    tuple_1<*const *mut Node>,
    tuple_0,
    HashTableBoolNode,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNodeNodeAllocator = HashTableEmplaceUniqueClosure<
    *mut Node,
    HashPtr<*mut Node>,
    equal_to<*mut Node>,
    allocator<*mut Node>,
    *mut Node,
    HashTableNodeNodeAllocator,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNodeNodeAllocator_2 = HashTableEmplaceUniqueClosure<
    *mut Node,
    HashPtr<*mut Node>,
    equal_to<*mut Node>,
    allocator<*mut Node>,
    *const *mut Node,
    HashTableNodeNodeAllocator,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNativeContextTagInfoHeapObjectRef = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<TaggedHeapObject, NativeContextTagInfo>,
    UnorderedMapHasherHeapObjectTaggedNativeContextTagInfo,
    UnorderedMapEqualHeapObjectTaggedNativeContextTagInfo,
    allocator<pair<TaggedHeapObject, NativeContextTagInfo>>,
    *mut TaggedHeapObject,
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
    *mut PageMemoryRegion,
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
    __hash_value_type<*const Block, IterationCount>,
    UnorderedMapHasherIterationCount,
    UnorderedMapEqualIterationCount,
    ZoneAllocator<pair<*const Block, IterationCount>>,
    pair<*const Block, IterationCount>,
    HashTableIterationCount,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureSimd128ReplaceLaneOp = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<*const Simd128ReplaceLaneOp, OpIndex>,
    UnorderedMapHasherOpIndexSimd128ReplaceLaneOp,
    UnorderedMapEqualOpIndexSimd128ReplaceLaneOp,
    ZoneAllocator<pair<*const Simd128ReplaceLaneOp, OpIndex>>,
    tuple_1<*const *const Simd128ReplaceLaneOp>,
    tuple_0,
    HashTableOpIndexSimd128ReplaceLaneOp,
>;

pub type HashTableEmplaceUniqueClosureU32RefUsize = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<usize, u32>,
    UnorderedMapHasherU32Usize,
    UnorderedMapEqualU32Usize,
    allocator<pair<usize, u32>>,
    usize,
    *mut u32,
    HashTableU32Usize,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32TupleI32UnorderedMap = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeI32UnorderedMap,
    UnorderedMapHasherI32UnorderedMapUniquePtr,
    UnorderedMapEqualI32UnorderedMapUniquePtr,
    allocator<PairI32ConstI32UnorderedMap>,
    tuple_1<*const i32>,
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
    tuple_1<*const u32>,
    tuple_0,
    HashTableInstructionStatisticsEntry,
>;

pub type HashTableEmplaceUniqueClosureUsizeI32 = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<i32, usize>,
    UnorderedMapHasherUsizeI32,
    UnorderedMapEqualUsizeI32,
    allocator<pair<i32, usize>>,
    *mut i32,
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
    *const ast::Identifier,
    HashPtr<*const ast::Identifier>,
    equal_to<*const ast::Identifier>,
    allocator<*const ast::Identifier>,
    *const *const ast::Identifier,
    HashTableIdentifierIdentifier,
>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureUsizeRefTuple = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<usize, Global<Context>>,
    UnorderedMapHasherContext,
    UnorderedMapEqualContext,
    allocator<pair<usize, Global<Context>>>,
    tuple_1_2<*mut usize>,
    tuple_2<*mut *mut v8_isolate::Isolate, *mut Local<Context>>,
    HashTableContext,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureAbstractCode = HashTableEmplaceUniqueClosure_2<
    pair<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>>,
    EnumerateCompiledFunctionsClosure,
    EqualToSharedFunctionInfo,
    AllocatorSharedFunctionInfoTagged,
    *mut Tagged<SharedFunctionInfo>,
    *mut Tagged<AbstractCode>,
    HashTableAbstractCode,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureThreadId = HashTableEmplaceUniqueClosure<
    __hash_value_type<ThreadId, *mut PerIsolateThreadData>,
    UnorderedMapHasherPerIsolateThreadData,
    UnorderedMapEqualPerIsolateThreadData,
    allocator<pair<ThreadId, *mut PerIsolateThreadData>>,
    pair<ThreadId, *mut PerIsolateThreadData>,
    HashTablePerIsolateThreadData,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureIsolateInfo = HashTableEmplaceUniqueClosure_2<
    HashValueTypeIsolateInfo,
    UnorderedMapHasherIsolateInfo,
    UnorderedMapEqualIsolateInfo,
    allocator<PairIsolateConstIsolateInfo>,
    *mut *mut Isolate,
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
    tuple_1<*const *mut Isolate>,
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
    __hash_value_type<*const BasicBlock, *mut Block>,
    UnorderedMapHasherBlock,
    UnorderedMapEqualBlock,
    ZoneAllocator<pair<*const BasicBlock, *mut Block>>,
    tuple_1<*const *const BasicBlock>,
    tuple_0,
    HashTableBlockBasicBlock,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureBlockBasicBlock = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<*const BasicBlock, *mut Block>,
    UnorderedMapHasherBlock,
    UnorderedMapEqualBlock,
    ZoneAllocator<pair<*const BasicBlock, *mut Block>>,
    *const *const BasicBlock,
    *mut Block,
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
    *mut WeakPtr,
    HashPtr<*mut WeakPtr>,
    equal_to<*mut WeakPtr>,
    allocator<*mut WeakPtr>,
    *mut WeakPtr,
    HashTableWeakPtr,
>;

#[cfg(feature = "testing")]
pub type HashTableEmplaceUniqueClosureUsizeMove = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<usize, CallReaction>,
    UnorderedMapHasherCallReaction,
    UnorderedMapEqualCallReaction,
    allocator<pair<usize, CallReaction>>,
    tuple_1_2<*mut usize>,
    tuple_0,
    HashTableCallReaction,
>;

#[cfg(feature = "testing")]
pub type HashTableEmplaceUniqueClosureUsizeTupleCallReaction = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<usize, CallReaction>,
    UnorderedMapHasherCallReaction,
    UnorderedMapEqualCallReaction,
    allocator<pair<usize, CallReaction>>,
    tuple_1<*const usize>,
    tuple_0,
    HashTableCallReaction,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureHeapObjectRef = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<TaggedHeapObject, TaggedHeapObject>,
    UnorderedMapHasherHeapObjectTaggedHeapObject,
    UnorderedMapEqualHeapObjectTaggedHeapObject,
    allocator<pair<TaggedHeapObject, TaggedHeapObject>>,
    *mut TaggedHeapObject,
    *mut TaggedHeapObject,
    HashTableHeapObjectTagged,
>;

#[cfg(feature = "unittests")]
pub type HashTableEmplaceUniqueClosureMockJobHandle = HashTableEmplaceUniqueClosure<
    *mut wasm_metrics_unittest::MockPlatformMockJobHandle,
    HashPtr<*mut wasm_metrics_unittest::MockPlatformMockJobHandle>,
    equal_to<*mut wasm_metrics_unittest::MockPlatformMockJobHandle>,
    allocator<*mut wasm_metrics_unittest::MockPlatformMockJobHandle>,
    *mut wasm_metrics_unittest::MockPlatformMockJobHandle,
    HashTableMockJobHandle,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureField = HashTableEmplaceUniqueClosure<
    __hash_value_type<*const Field, usize>,
    UnorderedMapHasherUsizeField,
    UnorderedMapEqualUsizeField,
    allocator<pair<*const Field, usize>>,
    pair<*const Field, usize>,
    HashTableUsizeField,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureHeapObjectTuple = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Handle<HeapObject>, usize>,
    UnorderedMapHasherHeapObjectHandle,
    UnorderedMapEqualHeapObjectHandle,
    allocator<pair<Handle<HeapObject>, usize>>,
    tuple_1<*const Handle<HeapObject>>,
    tuple_0,
    HashTableUsizeHeapObject,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureBasicBlockTupleGeneratorSplitEdge = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeGeneratorSplitEdge,
    UnorderedMapHasherGeneratorSplitEdge,
    UnorderedMapEqualGeneratorSplitEdge,
    allocator<PairBasicBlockConstGeneratorSplitEdge>,
    tuple_1<*const *const BasicBlock>,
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
    *const i32,
    vector<u32, allocator<u32>>,
    __hash_table<HashValueTypeU32, UnorderedMapHasherU32Vector, UnorderedMapEqualU32Vector, PairU32ConstU32>,
>;

pub type HashTableEmplaceUniqueClosureU32MoveU32Vector = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeU32,
    UnorderedMapHasherU32Vector,
    UnorderedMapEqualU32Vector,
    allocator<PairU32ConstU32>,
    tuple_1_2<*mut u32>,
    tuple_0,
    __hash_table<HashValueTypeU32, UnorderedMapHasherU32Vector, UnorderedMapEqualU32Vector, PairU32ConstU32>,
>;

pub type HashTableEmplaceUniqueClosureU32TupleU32Vector = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeU32,
    UnorderedMapHasherU32Vector,
    UnorderedMapEqualU32Vector,
    allocator<PairU32ConstU32>,
    tuple_1<*const u32>,
    tuple_0,
    __hash_table<HashValueTypeU32, UnorderedMapHasherU32Vector, UnorderedMapEqualU32Vector, PairU32ConstU32>,
>;

#[cfg(feature = "unittests")]
pub type HashTableEmplaceUniqueClosureOpIndexAllocator = HashTableEmplaceUniqueClosure<
    OpIndex,
    hash<OpIndex>,
    equal_to<OpIndex>,
    allocator<OpIndex>,
    *const OpIndex,
    HashTableOpIndexOpIndexAllocator,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureU8 = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<*const WasmCode, UniqueArray<u8>>,
    UnorderedMapHasherU8,
    UnorderedMapEqualU8,
    allocator<pair<*const WasmCode, UniqueArray<u8>>>,
    *mut *const WasmCode,
    UniqueArray<u8>,
    HashTableU8,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNativeModuleMoveWeakScriptHandle = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeWeakScriptHandle,
    UnorderedMapHasherWeakScriptHandle,
    UnorderedMapEqualWeakScriptHandle,
    allocator<PairNativeModuleConstWeakScriptHandle>,
    tuple_1_2<*mut *mut NativeModule>,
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
    __hash_value_type<*const NodeBase, *const BasicBlock>,
    UnorderedMapHasherBasicBlockNodeBase,
    UnorderedMapEqualBasicBlockNodeBase,
    allocator<pair<*const NodeBase, *const BasicBlock>>,
    tuple_1<*const *const NodeBase>,
    tuple_0,
    HashTableBasicBlockNodeBase,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureString16TupleScript = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<String16, UniquePtrScript>,
    UnorderedMapHasherScript,
    UnorderedMapEqualScript,
    allocator<pair<String16, UniquePtrScript>>,
    tuple_1<*const String16>,
    tuple_0,
    HashTableScript,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNativeModuleMoveCodeToLogPerModule = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<*mut NativeModule, CodeToLogPerModule>,
    UnorderedMapHasherCodeToLogPerModule,
    UnorderedMapEqualCodeToLogPerModule,
    allocator<pair<*mut NativeModule, CodeToLogPerModule>>,
    tuple_1_2<*mut *mut NativeModule>,
    tuple_0,
    HashTableCodeToLogPerModule,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNativeModuleTupleCodeToLogPerModule = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<*mut NativeModule, CodeToLogPerModule>,
    UnorderedMapHasherCodeToLogPerModule,
    UnorderedMapEqualCodeToLogPerModule,
    allocator<pair<*mut NativeModule, CodeToLogPerModule>>,
    tuple_1<*const *mut NativeModule>,
    tuple_0,
    HashTableCodeToLogPerModule,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureFunctionTypeFeedback = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<u32, FunctionTypeFeedback>,
    UnorderedMapHasherFunctionTypeFeedback,
    UnorderedMapEqualFunctionTypeFeedback,
    allocator<pair<u32, FunctionTypeFeedback>>,
    *mut u32,
    FunctionTypeFeedback,
    HashTableFunctionTypeFeedback,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureU32MoveFunctionTypeFeedback = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<u32, FunctionTypeFeedback>,
    UnorderedMapHasherFunctionTypeFeedback,
    UnorderedMapEqualFunctionTypeFeedback,
    allocator<pair<u32, FunctionTypeFeedback>>,
    tuple_1_2<*mut u32>,
    tuple_0,
    HashTableFunctionTypeFeedback,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureU32TupleFunctionTypeFeedback = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<u32, FunctionTypeFeedback>,
    UnorderedMapHasherFunctionTypeFeedback,
    UnorderedMapEqualFunctionTypeFeedback,
    allocator<pair<u32, FunctionTypeFeedback>>,
    tuple_1<*const u32>,
    tuple_0,
    HashTableFunctionTypeFeedback,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureU32TupleCharacterRange = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<u32, *mut ZoneList<CharacterRange>>,
    UnorderedMapHasherCharacterRange,
    UnorderedMapEqualCharacterRange,
    ZoneAllocator<pair<u32, *mut ZoneList<CharacterRange>>>,
    tuple_1<*const u32>,
    tuple_0,
    HashTableCharacterRange,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureCanonicalGroup = HashTableEmplaceUniqueClosure<
    CanonicalGroup,
    hash<CanonicalGroup>,
    equal_to<CanonicalGroup>,
    allocator<CanonicalGroup>,
    *mut CanonicalGroup,
    HashTableCanonicalGroup,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureClassTypeTuple = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<*const ClassType, *mut InstanceTypeTree>,
    UnorderedMapHasherInstanceTypeTree,
    UnorderedMapEqualInstanceTypeTree,
    allocator<pair<*const ClassType, *mut InstanceTypeTree>>,
    tuple_1<*const *const ClassType>,
    tuple_0,
    HashTableInstanceTypeTree,
>;

#[cfg(feature = "redline")]
pub type HashTableEmplaceUniqueClosureStatement = HashTableEmplaceUniqueClosure<
    *mut Statement,
    HashPtr<*mut Statement>,
    equal_to<*mut Statement>,
    allocator<*mut Statement>,
    *const *mut Statement,
    HashTableStatement,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureCallProbability = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<Builtin, CallProbability>,
    UnorderedMapHasherCallProbability,
    UnorderedMapEqualCallProbability,
    allocator<pair<Builtin, CallProbability>>,
    *const Builtin,
    *mut CallProbability,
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
    tuple_1<*const ImportWrapperCacheKey>,
    tuple_0,
    HashTableWasmWrapperHandleWeakPtrImportWrapperCacheKey,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureEvaluateCallback = HashTableEmplaceUniqueClosure<
    shared_ptr<EvaluateCallback>,
    HashSharedPtr<shared_ptr<EvaluateCallback>>,
    equal_to<shared_ptr<EvaluateCallback>>,
    allocator<shared_ptr<EvaluateCallback>>,
    *const shared_ptr<EvaluateCallback>,
    HashTableEvaluateCallback,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureBasicBlock = HashTableEmplaceUniqueClosure<
    *const BasicBlock,
    HashPtr<*const BasicBlock>,
    equal_to<*const BasicBlock>,
    allocator<*const BasicBlock>,
    *const *const BasicBlock,
    HashTableBasicBlockBasicBlock,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureBasicBlockTupleBasicBlock = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<*const BasicBlock, *const BasicBlock>,
    UnorderedMapHasherBasicBlockBasicBlock,
    UnorderedMapEqualBasicBlockBasicBlock,
    allocator<pair<*const BasicBlock, *const BasicBlock>>,
    tuple_1<*const *const BasicBlock>,
    tuple_0,
    HashTableBasicBlockBasicBlockHashValueType,
>;

#[cfg(feature = "unittests")]
pub type HashTableEmplaceUniqueClosureCanonicalTypeIndex = HashTableEmplaceUniqueClosure<
    CanonicalTypeIndex,
    hash<CanonicalTypeIndex>,
    equal_to<CanonicalTypeIndex>,
    allocator<CanonicalTypeIndex>,
    *const CanonicalTypeIndex,
    HashTableCanonicalTypeIndex,
>;

#[cfg(feature = "builtins")]
pub type HashTableEmplaceUniqueClosureStringTupleProfileDataFromFileInternal = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<string, ProfileDataFromFileInternal>,
    UnorderedMapHasherI8CharTraitsProfileDataFromFileInternal,
    UnorderedMapEqualI8CharTraitsProfileDataFromFileInternal,
    allocator<pair<string, ProfileDataFromFileInternal>>,
    tuple_1<*const string>,
    tuple_0,
    HashTableProfileDataFromFileInternal,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32MoveI32 = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, MapV8InspectorSessionImpl>,
    UnorderedMapHasherI32Map,
    UnorderedMapEqualI32Map,
    allocator<pair<i32, MapV8InspectorSessionImpl>>,
    tuple_1_2<*mut i32>,
    tuple_0,
    HashTableI32Map,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32TupleI32Map = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, MapV8InspectorSessionImpl>,
    UnorderedMapHasherI32Map,
    UnorderedMapEqualI32Map,
    allocator<pair<i32, MapV8InspectorSessionImpl>>,
    tuple_1<*const i32>,
    tuple_0,
    HashTableI32Map,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureSampler = HashTableEmplaceUniqueClosure_2<
    HashValueTypeSampler,
    UnorderedMapHasherSampler,
    UnorderedMapEqualSampler,
    allocator<PairI32ConstSampler>,
    *mut i32,
    vector<*mut Sampler, allocator<*mut Sampler>>,
    __hash_table<HashValueTypeSampler, UnorderedMapHasherSampler, UnorderedMapEqualSampler, PairI32ConstSampler>,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureBlockHashValueTypeLoopInfo = HashTableEmplaceUniqueClosure<
    __hash_value_type<*const Block, LoopFinderLoopInfo>,
    UnorderedMapHasherLoopInfo,
    UnorderedMapEqualLoopInfo,
    ZoneAllocator<pair<*const Block, LoopFinderLoopInfo>>,
    pair<*const Block, LoopFinderLoopInfo>,
    HashTableLoopInfo,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureAsyncStackTrace = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<i32, weak_ptr<AsyncStackTrace>>,
    UnorderedMapHasherAsyncStackTraceI32,
    UnorderedMapEqualAsyncStackTraceI32,
    allocator<pair<i32, weak_ptr<AsyncStackTrace>>>,
    *mut i32,
    *mut shared_ptr<AsyncStackTrace>,
    HashTableAsyncStackTraceI32,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureString16 = HashTableEmplaceUniqueClosure<
    String16,
    HashString16,
    equal_to<String16>,
    allocator<String16>,
    *const String16,
    __hash_table<String16, HashString16, equal_to<String16>>,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureJSDispatchHandleTuple = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<JSDispatchHandle, u32>,
    UnorderedMapHasherU32JSDispatchHandle,
    UnorderedMapEqualU32JSDispatchHandle,
    allocator<pair<JSDispatchHandle, u32>>,
    tuple_1<*const JSDispatchHandle>,
    tuple_0,
    HashTableU32JSDispatchHandle,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureJSDispatchHandleU32 = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<JSDispatchHandle, u32>,
    UnorderedMapHasherU32JSDispatchHandle,
    UnorderedMapEqualU32JSDispatchHandle,
    allocator<pair<JSDispatchHandle, u32>>,
    tuple_1<*const JSDispatchHandle>,
    tuple_1_2<*mut u32>,
    HashTableU32JSDispatchHandle,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32RefBuiltin = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<Builtin, u32>,
    UnorderedMapHasherU32Builtin,
    UnorderedMapEqualU32Builtin,
    allocator<pair<i32, u32>>,
    *mut Builtin,
    *mut i32,
    HashTableU32Builtin,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureBuiltinTupleU32 = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<Builtin, u32>,
    UnorderedMapHasherU32Builtin,
    UnorderedMapEqualU32Builtin,
    allocator<pair<i32, u32>>,
    tuple_1<*const i32>,
    tuple_0,
    HashTableU32Builtin,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureIsolateMove = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<*mut Isolate, PerIsolateDebugData>,
    UnorderedMapHasherPerIsolateDebugData,
    UnorderedMapEqualPerIsolateDebugData,
    allocator<pair<*mut Isolate, PerIsolateDebugData>>,
    tuple_1_2<*mut *mut Isolate>,
    tuple_0,
    HashTablePerIsolateDebugData,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureIsolateTuplePerIsolateDebugData = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<*mut Isolate, PerIsolateDebugData>,
    UnorderedMapHasherPerIsolateDebugData,
    UnorderedMapEqualPerIsolateDebugData,
    allocator<pair<*mut Isolate, PerIsolateDebugData>>,
    tuple_1<*const *mut Isolate>,
    tuple_0,
    HashTablePerIsolateDebugData,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureStringTupleLocalValue = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<string, optional<*mut Binding<LocalValue>>>,
    UnorderedMapHasherI8CharTraitsLocalValue,
    UnorderedMapEqualI8CharTraitsLocalValue,
    AllocatorStringPairLocalValue,
    tuple_1<*const string>,
    tuple_0,
    HashTableLocalValue,
>;

pub type HashTableEmplaceUniqueClosureBranchHint = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<u32, BranchHint>,
    UnorderedMapHasherBranchHint,
    UnorderedMapEqualBranchHint,
    allocator<pair<u32, BranchHint>>,
    *mut u32,
    *mut BranchHint,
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
    tuple_1<*const String16>,
    tuple_0,
    HashTableV8DebuggerScript,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureValueNodeHashValueType = HashTableEmplaceUniqueClosure<
    __hash_value_type<*mut ValueNode, *mut VirtualObject>,
    UnorderedMapHasherVirtualObjectValueNode,
    UnorderedMapEqualVirtualObjectValueNode,
    allocator<pair<*mut ValueNode, *mut VirtualObject>>,
    pair<*mut ValueNode, *mut VirtualObject>,
    HashTableVirtualObjectValueNode,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureCodeEntryAndPosition = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<CodeEntryAndPosition, *mut ProfileNode>,
    UnorderedMapHasherProfileNode,
    UnorderedMapEqualProfileNode,
    allocator<pair<CodeEntryAndPosition, *mut ProfileNode>>,
    tuple_1_2<*mut CodeEntryAndPosition>,
    tuple_0,
    HashTableProfileNode,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32MoveScopeInfoTagged = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, Tagged<ScopeInfo>>,
    UnorderedMapHasherScopeInfoTagged,
    UnorderedMapEqualScopeInfoTagged,
    allocator<pair<i32, Tagged<ScopeInfo>>>,
    tuple_1_2<*mut i32>,
    tuple_0,
    HashTableScopeInfoTagged,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureStrRef = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<TaggedHeapObject, *const i8>,
    UnorderedMapHasherHeapObjectTaggedStr,
    UnorderedMapEqualHeapObjectTaggedStr,
    allocator<pair<TaggedHeapObject, *const i8>>,
    TaggedHeapObject,
    *mut *const i8,
    HashTableStrHeapObject,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureStackFrame = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<CachedStackFrameKey, weak_ptr<StackFrame>>,
    UnorderedMapHasherStackFrame,
    UnorderedMapEqualStackFrame,
    allocator<pair<CachedStackFrameKey, weak_ptr<StackFrame>>>,
    *mut CachedStackFrameKey,
    *mut shared_ptr<StackFrame>,
    HashTableStackFrame,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32MoveScheduleGraphNode = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, *mut ScheduleGraphNode>,
    UnorderedMapHasherScheduleGraphNode,
    UnorderedMapEqualScheduleGraphNode,
    ZoneAllocator<pair<i32, *mut ScheduleGraphNode>>,
    tuple_1_2<*mut i32>,
    tuple_0,
    HashTableScheduleGraphNode,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureU32HashValueTypeVirtualObject = HashTableEmplaceUniqueClosure<
    __hash_value_type<u32, *mut escape_analysis::VirtualObject>,
    UnorderedMapHasherVirtualObjectU32,
    UnorderedMapEqualVirtualObjectU32,
    ZoneAllocator<pair<u32, *mut escape_analysis::VirtualObject>>,
    pair<u32, *mut escape_analysis::VirtualObject>,
    HashTableVirtualObjectU32,
>;

pub type HashTableEmplaceUniqueClosureInlineCacheState = HashTableEmplaceUniqueClosure<
    InlineCacheState,
    functional::hash<InlineCacheState>,
    equal_to<InlineCacheState>,
    allocator<InlineCacheState>,
    *const InlineCacheState,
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
    *const HeapEntry,
    HashPtr<*const HeapEntry>,
    equal_to<*const HeapEntry>,
    allocator<*const HeapEntry>,
    *const HeapEntry,
    HashTableHeapEntry,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureVirtualObjectTuple = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<*const VirtualObject, i32>,
    UnorderedMapHasherI32VirtualObject,
    UnorderedMapEqualI32VirtualObject,
    allocator<pair<*const VirtualObject, i32>>,
    tuple_1<*const *const VirtualObject>,
    tuple_0,
    HashTableI32VirtualObject,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureTypeVectorCallable = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<TypeVector, *mut Callable>,
    UnorderedMapHasherTypeCallable,
    UnorderedMapEqualTypeCallable,
    allocator<pair<TypeVector, *mut Callable>>,
    tuple_1<*const TypeVector>,
    tuple_0,
    HashTableCallable,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureIsizeTuple = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<isize, *mut Node>,
    UnorderedMapHasherNodeIsize,
    UnorderedMapEqualNodeIsize,
    ZoneAllocator<pair<isize, *mut Node>>,
    tuple_1<*const isize>,
    tuple_0,
    HashTableNodeIsizeZoneAllocator,
>;

pub type HashTableEmplaceUniqueClosureI32PairMove = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<pair<i32, i32>, i32>,
    UnorderedMapHasherI32I32Pair,
    UnorderedMapEqualI32I32Pair,
    AllocatorI32PairI32I32,
    tuple_1_2<*mut pair<i32, i32>>,
    tuple_0,
    HashTableI32I32Pair,
>;

pub type HashTableEmplaceUniqueClosureVoidTupleVoid = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<*mut rt::c_void, *mut rt::c_void>,
    UnorderedMapHasherVoidVoid,
    UnorderedMapEqualVoidVoid,
    allocator<pair<*mut rt::c_void, *mut rt::c_void>>,
    tuple_1<*const *mut rt::c_void>,
    tuple_0,
    HashTableVoidVoidHashValueType,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNodeTupleI32 = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<*mut Node, i32>,
    UnorderedMapHasherI32Node,
    UnorderedMapEqualI32Node,
    ZoneAllocator<pair<*mut Node, i32>>,
    tuple_1<*const *mut Node>,
    tuple_0,
    HashTableI32Node,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureHeapObjectTaggedHeapObject = HashTableEmplaceUniqueClosure<
    TaggedHeapObject,
    ObjectHasher,
    equal_to<TaggedHeapObject>,
    allocator<TaggedHeapObject>,
    *const TaggedHeapObject,
    __hash_table<TaggedHeapObject, ObjectHasher, equal_to<TaggedHeapObject>>,
>;

pub type HashTableEmplaceUniqueClosureBuiltinSet = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<i32, SetI32Allocator>,
    UnorderedMapHasherBuiltin,
    UnorderedMapEqualBuiltin,
    allocator<pair<i32, SetI32Allocator>>,
    *mut i32,
    SetI32Allocator,
    HashTableBuiltin,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32TupleScopeInfo = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, Handle<ScopeInfo>>,
    UnorderedMapHasherScopeInfoHandle,
    UnorderedMapEqualScopeInfoHandle,
    allocator<pair<i32, Handle<ScopeInfo>>>,
    tuple_1<*const i32>,
    tuple_0,
    HashTableScopeInfoHandle,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32MoveScopeInfoHandle = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, Handle<ScopeInfo>>,
    UnorderedMapHasherScopeInfoHandle,
    UnorderedMapEqualScopeInfoHandle,
    allocator<pair<i32, Handle<ScopeInfo>>>,
    tuple_1_2<*mut i32>,
    tuple_0,
    HashTableScopeInfoHandle,
>;

pub type HashTableEmplaceUniqueClosureI32 =
    HashTableEmplaceUniqueClosure<i32, functional::hash<i32>, equal_to<i32>, allocator<i32>, i32, HashTableI32I32>;

pub type HashTableEmplaceUniqueClosureUsizeHashValueTypeU16 = HashTableEmplaceUniqueClosure<
    __hash_value_type<usize, *const u16>,
    UnorderedMapHasherU16,
    UnorderedMapEqualU16,
    allocator<pair<usize, *const u16>>,
    pair<usize, *const u16>,
    HashTableU16,
>;

#[cfg(feature = "unittests")]
pub type HashTableEmplaceUniqueClosureStringTupleCachedKey = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<string, CachedKey>,
    UnorderedMapHasherI8CharTraitsCachedKey,
    UnorderedMapEqualI8CharTraitsCachedKey,
    allocator<pair<string, CachedKey>>,
    tuple_1<*const string>,
    tuple_0,
    HashTableCachedKey,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureSerializerReference = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<*mut rt::c_void, SerializerReference>,
    UnorderedMapHasherSerializerReference,
    UnorderedMapEqualSerializerReference,
    allocator<pair<*mut rt::c_void, SerializerReference>>,
    *mut *mut rt::c_void,
    *mut SerializerReference,
    HashTableSerializerReference,
>;

pub type HashTableEmplaceUniqueClosureUsizeTupleUsizeVector = HashTableEmplaceUniqueClosureTuple<
    HashValueTypeUsizeUsize,
    UnorderedMapHasherUsizeVectorUsize,
    UnorderedMapEqualUsizeVectorUsize,
    allocator<PairUsizeConstUsize>,
    tuple_1<*const usize>,
    tuple_0,
    __hash_table<
        HashValueTypeUsizeUsize,
        UnorderedMapHasherUsizeVectorUsize,
        UnorderedMapEqualUsizeVectorUsize,
        PairUsizeConstUsize,
    >,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureValueNodeTuple = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<TupleValueNode, *mut maglev_ir::Node>,
    UnorderedMapHasherI32ValueNode,
    UnorderedMapEqualI32ValueNode,
    ZoneAllocator<pair<TupleValueNode, *mut maglev_ir::Node>>,
    tuple_1<*const TupleValueNode>,
    tuple_0,
    HashTableNodeValueNode,
>;

pub type HashTableEmplaceUniqueClosureUsizePtr = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<u32, *mut usize>,
    UnorderedMapHasherUsizePtr,
    UnorderedMapEqualUsizePtr,
    allocator<pair<u32, *mut usize>>,
    i32,
    *mut *mut usize,
    HashTableUsizePtr,
>;

#[cfg(feature = "unittests")]
pub type HashTableEmplaceUniqueClosureMockJobHandle_2 = HashTableEmplaceUniqueClosure<
    *mut MockPlatformMockJobHandle,
    HashPtr<*mut MockPlatformMockJobHandle>,
    equal_to<*mut MockPlatformMockJobHandle>,
    allocator<*mut MockPlatformMockJobHandle>,
    *mut MockPlatformMockJobHandle,
    HashTableMockJobHandle_2,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureCodeEntry = HashTableEmplaceUniqueClosure<
    *mut CodeEntry,
    CodeEntryHasher,
    CodeEntryEquals,
    allocator<*mut CodeEntry>,
    *const *mut CodeEntry,
    __hash_table<*mut CodeEntry, CodeEntryHasher, CodeEntryEquals>,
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
    *mut SamplingHeapProfilerSample,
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
    tuple_1<*const *mut NativeModule>,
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
    __hash_value_type<*mut Callable, usize>,
    UnorderedMapHasherUsizeCallable,
    UnorderedMapEqualUsizeCallable,
    allocator<pair<*mut Callable, usize>>,
    pair<*mut Callable, usize>,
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
    __hash_value_type<*mut InlinedAllocation, *mut ZoneUnorderedSetInlinedAllocation>,
    UnorderedMapHasherInlinedAllocation,
    UnorderedMapEqualInlinedAllocation,
    ZoneAllocator<pair<*mut InlinedAllocation, *mut ZoneUnorderedSetInlinedAllocation>>,
    pair<*mut InlinedAllocation, *mut ZoneUnorderedSetInlinedAllocation>,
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
    *mut TraceStateObserver,
    HashPtr<*mut TraceStateObserver>,
    equal_to<*mut TraceStateObserver>,
    allocator<*mut TraceStateObserver>,
    *const *mut TraceStateObserver,
    HashTableTraceStateObserver,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureModuleHandle = HashTableEmplaceUniqueClosure<
    __hash_value_type<Handle<Module>, *mut UnorderedStringSet>,
    UnorderedMapHasherModuleHandle,
    UnorderedMapEqualModuleHandle,
    ZoneAllocator<pair<Handle<Module>, *mut UnorderedStringSet>>,
    pair<Handle<Module>, *mut UnorderedStringSet>,
    HashTableUnorderedStringSet,
>;

#[cfg(feature = "shell")]
pub type HashTableEmplaceUniqueClosureWorker = HashTableEmplaceUniqueClosure<
    shared_ptr<Worker>,
    HashSharedPtr<shared_ptr<Worker>>,
    equal_to<shared_ptr<Worker>>,
    allocator<shared_ptr<Worker>>,
    *const shared_ptr<Worker>,
    HashTableWorker,
>;

pub type HashTableEmplaceUniqueClosureStringHashValueTypeString = HashTableEmplaceUniqueClosure<
    __hash_value_type<string, string>,
    UnorderedMapHasherI8CharTraitsString,
    UnorderedMapEqualI8CharTraitsString,
    allocator<pair<string, string>>,
    *const pair<string, string>,
    HashTableStringBasicStringString,
>;

pub type HashTableEmplaceUniqueClosureString = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<string, string>,
    UnorderedMapHasherI8CharTraitsString,
    UnorderedMapEqualI8CharTraitsString,
    allocator<pair<string, string>>,
    *const string,
    *const string,
    HashTableStringBasicStringString,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureUsizeTupleAsyncStackTrace = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<usize, weak_ptr<AsyncStackTrace>>,
    UnorderedMapHasherAsyncStackTraceUsize,
    UnorderedMapEqualAsyncStackTraceUsize,
    allocator<pair<usize, weak_ptr<AsyncStackTrace>>>,
    tuple_1<*const usize>,
    tuple_0,
    HashTableAsyncStackTraceUsize,
>;

pub type HashTableEmplaceUniqueClosureStringMoveF64 = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<string, f64>,
    UnorderedMapHasherI8CharTraitsF64,
    UnorderedMapEqualI8CharTraitsF64,
    allocator<pair<string, f64>>,
    tuple_1_2<*mut string>,
    tuple_0,
    HashTableF64,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureUsizeTupleCancelable = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<usize, *mut Cancelable>,
    UnorderedMapHasherCancelable,
    UnorderedMapEqualCancelable,
    allocator<pair<usize, *mut Cancelable>>,
    tuple_1<*const usize>,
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
    tuple_1<*const *mut NativeModule>,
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
    *const Macro,
    HashPtr<*const Macro>,
    equal_to<*const Macro>,
    allocator<*const Macro>,
    *const *const Macro,
    HashTableMacro,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureVoidTupleAsyncStackTrace = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<*mut rt::c_void, weak_ptr<AsyncStackTrace>>,
    UnorderedMapHasherAsyncStackTraceVoid,
    UnorderedMapEqualAsyncStackTraceVoid,
    allocator<pair<*mut rt::c_void, weak_ptr<AsyncStackTrace>>>,
    tuple_1<*const *mut rt::c_void>,
    tuple_0,
    HashTableAsyncStackTraceVoid,
>;

#[cfg(feature = "shell")]
pub type HashTableEmplaceUniqueClosureTaskRunner = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<*mut TaskRunner, weak_ptr<DelayedTaskRunner>>,
    UnorderedMapHasherDelayedTaskRunner,
    UnorderedMapEqualDelayedTaskRunner,
    allocator<pair<*mut TaskRunner, weak_ptr<DelayedTaskRunner>>>,
    tuple_1_2<*mut *mut TaskRunner>,
    tuple_0,
    HashTableDelayedTaskRunner,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureInlinedAllocation = HashTableEmplaceUniqueClosure<
    *mut InlinedAllocation,
    hash<*mut InlinedAllocation>,
    equal_to<*mut InlinedAllocation>,
    ZoneAllocator<*mut InlinedAllocation>,
    *const *mut InlinedAllocation,
    HashTableInlinedAllocation,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureIsolate = HashTableEmplaceUniqueClosure<
    *mut Isolate,
    HashPtr<*mut Isolate>,
    equal_to<*mut Isolate>,
    allocator<*mut Isolate>,
    *const *mut Isolate,
    HashTableIsolate,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureDebugSideTable = HashTableEmplaceUniqueClosure_2<
    HashValueTypeDebugSideTable,
    UnorderedMapHasherDebugSideTable,
    UnorderedMapEqualDebugSideTable,
    allocator<PairWasmCodeConst>,
    *mut *mut WasmCode,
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
    tuple_1<*const *const WasmCode>,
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
    __hash_value_type<*mut V8DebuggerAgentImpl, i32>,
    UnorderedMapHasherI32V8DebuggerAgentImpl,
    UnorderedMapEqualI32V8DebuggerAgentImpl,
    allocator<pair<*mut V8DebuggerAgentImpl, i32>>,
    tuple_1<*const *mut V8DebuggerAgentImpl>,
    tuple_0,
    HashTableI32V8DebuggerAgentImpl,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureMemoryChunkTuple = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<*mut MemoryChunk, VectorUsizePairUsize>,
    UnorderedMapHasherUsizePair,
    UnorderedMapEqualUsizePair,
    allocator<pair<*mut MemoryChunk, VectorUsizePairUsize>>,
    tuple_1<*const *mut MemoryChunk>,
    tuple_0,
    HashTableUsizePair,
>;

#[cfg(feature = "testing")]
pub type HashTableEmplaceUniqueClosureTestSuite = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<string, *mut TestSuite>,
    UnorderedMapHasherI8CharTraitsTestSuite,
    UnorderedMapEqualI8CharTraitsTestSuite,
    allocator<pair<string, *mut TestSuite>>,
    *const string,
    *const *mut TestSuite,
    HashTableTestSuite,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32TupleInspectedContext = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, shared_ptr<InspectedContext>>,
    UnorderedMapHasherInspectedContext,
    UnorderedMapEqualInspectedContext,
    allocator<pair<i32, shared_ptr<InspectedContext>>>,
    tuple_1<*const i32>,
    tuple_0,
    HashTableInspectedContext,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32TupleInjectedScript = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, shared_ptr<InjectedScript>>,
    UnorderedMapHasherInjectedScript,
    UnorderedMapEqualInjectedScript,
    allocator<pair<i32, shared_ptr<InjectedScript>>>,
    tuple_1<*const i32>,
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
    tuple_1_2<*mut i32>,
    TupleScript,
    HashTableScriptData,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureCompilationDependency = HashTableEmplaceUniqueClosure<
    *const CompilationDependency,
    CompilationDependencyHash,
    CompilationDependencyEqual,
    ZoneAllocator<*const CompilationDependency>,
    *const *const CompilationDependency,
    HashTableZoneAllocator<
        *const CompilationDependency,
        CompilationDependencyHash,
        CompilationDependencyEqual,
        *const CompilationDependency,
    >,
>;

pub type HashTableEmplaceUniqueClosureStringTupleBuiltin = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<string, i32>,
    UnorderedMapHasherI8CharTraitsI32,
    UnorderedMapEqualI8CharTraitsI32,
    allocator<pair<string, i32>>,
    tuple_1<*const string>,
    tuple_0,
    HashTableI32String,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureBuiltinRef_2 = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<string, i32>,
    UnorderedMapHasherI8CharTraitsI32,
    UnorderedMapEqualI8CharTraitsI32,
    allocator<pair<string, i32>>,
    *mut string,
    *mut Builtin,
    HashTableI32String,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureI32RefScope = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<*mut Scope, i32>,
    UnorderedMapHasherI32Scope,
    UnorderedMapEqualI32Scope,
    allocator<pair<*mut Scope, i32>>,
    *mut *mut Scope,
    *mut i32,
    HashTableI32Scope,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureValue = HashTableEmplaceUniqueClosure<
    __hash_value_type<*const Value, usize>,
    UnorderedMapHasherUsizeValue,
    UnorderedMapEqualUsizeValue,
    allocator<pair<*const Value, usize>>,
    pair<*const Value, usize>,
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
    *mut usize,
    u32,
    HashTableU32ContextHash,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureNodeBaseZoneAllocator = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<*const NodeBase, OpIndex>,
    UnorderedMapHasherOpIndexNodeBase,
    UnorderedMapEqualOpIndexNodeBase,
    ZoneAllocator<pair<*const NodeBase, OpIndex>>,
    tuple_1<*const *const NodeBase>,
    tuple_0,
    HashTableOpIndexNodeBase,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureAny = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<*const NodeBase, OpIndex>,
    UnorderedMapHasherOpIndexNodeBase,
    UnorderedMapEqualOpIndexNodeBase,
    ZoneAllocator<pair<*const NodeBase, OpIndex>>,
    *const *const NodeBase,
    *mut V<Any>,
    HashTableOpIndexNodeBase,
>;

pub type HashTableEmplaceUniqueClosureStringMoveI32 = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<string, i32>,
    UnorderedMapHasherI8CharTraitsI32,
    UnorderedMapEqualI8CharTraitsI32,
    allocator<pair<string, i32>>,
    tuple_1_2<*mut string>,
    tuple_0,
    HashTableI32String,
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
    tuple_1<*const u32>,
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
    *mut *mut BasePage,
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
    __hash_value_type<string, *mut Counter>,
    UnorderedMapHasherI8CharTraitsCounter,
    UnorderedMapEqualI8CharTraitsCounter,
    allocator<pair<string, *mut Counter>>,
    tuple_1_2<*mut string>,
    tuple_0,
    HashTableCounter,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureWasmWrapperHandleI32 = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<i32, shared_ptr<WasmWrapperHandle>>,
    UnorderedMapHasherWasmWrapperHandleSharedPtr,
    UnorderedMapEqualWasmWrapperHandleSharedPtr,
    allocator<pair<i32, shared_ptr<WasmWrapperHandle>>>,
    *mut i32,
    shared_ptr<WasmWrapperHandle>,
    HashTableWasmWrapperHandleSharedPtrI32,
>;

pub type HashTableEmplaceUniqueClosureI32SmallVector = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<i32, SmallVector<i32, 32>>,
    UnorderedMapHasherI32SmallVector,
    UnorderedMapEqualI32SmallVector,
    AllocatorI32I32,
    *mut i32,
    SmallVector<i32, 32>,
    HashTableI32SmallVector,
>;

pub type HashTableEmplaceUniqueClosureI32TupleI32SmallVector = HashTableEmplaceUniqueClosureTuple<
    __hash_value_type<i32, SmallVector<i32, 32>>,
    UnorderedMapHasherI32SmallVector,
    UnorderedMapEqualI32SmallVector,
    AllocatorI32I32,
    tuple_1<*const i32>,
    tuple_0,
    HashTableI32SmallVector,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosureFixedUInt16Array = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<u32, Handle<FixedUInt16Array>>,
    UnorderedMapHasherFixedUInt16Array,
    UnorderedMapEqualFixedUInt16Array,
    ZoneAllocator<pair<u32, Handle<FixedUInt16Array>>>,
    *const u32,
    *mut Handle<FixedUInt16Array>,
    HashTableFixedUInt16Array,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosurePackNode = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<OpIndex, ZoneVector<*mut PackNode>>,
    UnorderedMapHasherPackNodeZoneVector,
    UnorderedMapEqualPackNodeZoneVector,
    ZoneAllocator<pair<OpIndex, ZoneVector<*mut PackNode>>>,
    *const OpIndex,
    ZoneVector<*mut PackNode>,
    HashTablePackNodeZoneVector,
>;

#[cfg(feature = "v8")]
pub type HashTableEmplaceUniqueClosurePackNodeRef = HashTableEmplaceUniqueClosure_2<
    __hash_value_type<OpIndex, ZoneVector<*mut PackNode>>,
    UnorderedMapHasherPackNodeZoneVector,
    UnorderedMapEqualPackNodeZoneVector,
    ZoneAllocator<pair<OpIndex, ZoneVector<*mut PackNode>>>,
    *mut OpIndex,
    ZoneVector<*mut PackNode>,
    HashTablePackNodeZoneVector,
>;

#[cfg(feature = "v8")]
pub trait ConstructNodeHashCompilationDependency<T, _Tp, U, _Args0>: Sized {
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: T,
    ) -> unique_ptr_2<__hash_node<_Tp, U>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, U>>>>;
}

#[cfg(feature = "v8")]
pub trait ConstructNodeHashBlock<T, U, _Args0>: Sized {
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair<T, U>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >;
}

pub trait ConstructNodeHashPiecewiseConstructT_2<_Args1, _Args2, T, U, V>: Sized {
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: piecewise_construct_t,
        __args_2: _Args1,
        __args_3: _Args2,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >;
}

pub trait ConstructNodeHashPiecewiseConstructT<_Args1, _Args2, T, U, V>: Sized {
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut _Args2,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >;
}

pub trait ConstructNodeHashWasmCode<T, U, V, _Args0, _Args1>: Sized {
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *mut T,
        __args_2: *mut U,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, V>, pair<T, V>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, V>, pair<T, V>>>>,
    >;
}

pub trait ConstructNodeHash<T, _Tp, U, _Args0>: Sized {
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: T,
    ) -> unique_ptr_2<__hash_node<_Tp, U>, __hash_node_destructor<allocator<__hash_node<_Tp, U>>>>;
}

#[cfg(feature = "v8")]
pub trait ConstructNodeHashNode<_Args0, T, U, _Args1>: Sized {
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: _Args0,
        __args_2: *mut T,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<U, T>, pair<U, T>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<U, T>, pair<U, T>>>>,
    >;
}

pub trait ConstructNodeHashPiecewiseConstructTString<_Args1, T, U>: Sized {
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >;
}

pub trait CallWithValue<_Key, T>: Sized {
    unsafe fn call(this: Self, __x: *const pair<_Key, T>, __y: _Key) -> bool;
}

impl<T: Copy, _Args0: Copy, _Tp: Copy, _Hash: Copy, _Equal: Copy> CallWithKeyIdentifier<T, *mut _Args0, _Tp, _Args0>
    for HashTableEmplaceUniqueClosure<
        _Tp,
        _Hash,
        _Equal,
        allocator<_Args0>,
        _Args0,
        __hash_table<_Tp, _Hash, _Equal, _Args0>,
    >
where
    unique_ptr_2<__hash_node<_Tp, _Args0>, __hash_node_destructor<allocator<__hash_node<_Tp, _Args0>>>>: rt::Destroy,
    _Hash: hashing::Call<T, ()>,
    _Equal: small_map::Call<_Args0, T>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __key: *const T,
        __args2: *mut _Args0,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, _Args0>>, bool> {
        HashTableEmplaceUniqueClosure::<
            _Tp,
            _Hash,
            _Equal,
            allocator<_Args0>,
            _Args0,
            __hash_table<_Tp, _Hash, _Equal, _Args0>,
        >::call_move::<T>(this, __key, __args2)
    }
}

#[cfg(feature = "v8")]
impl<U: Copy, T: Copy, _Tp: Copy, _Hash: Copy, _Equal: Copy> CallWithKeyIdentifier<U, *const T, _Tp, T>
    for HashTableEmplaceUniqueClosure<_Tp, _Hash, _Equal, allocator<T>, *const T, __hash_table<_Tp, _Hash, _Equal, T>>
where
    unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>: rt::Destroy,
    _Hash: hashing::Call<U, ()>,
    _Equal: small_map::Call<T, U>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __key: *const U,
        __args2: *const T,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, T>>, bool> {
        HashTableEmplaceUniqueClosure::<_Tp, _Hash, _Equal, allocator<T>, *const T, __hash_table<_Tp, _Hash, _Equal, T>>::call_2::<U>(this, __key, __args2)
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy, _Args0: Copy, _Tp: Copy, _Hash: Copy, _Equal: Copy>
    CallWithKey<T, *mut _Args0, __hash_iterator<*mut __hash_node<_Tp, _Args0>>, ()>
    for HashTableEmplaceUniqueClosure<
        _Tp,
        _Hash,
        _Equal,
        allocator<_Args0>,
        _Args0,
        __hash_table<_Tp, _Hash, _Equal, _Args0>,
    >
where
    unique_ptr_2<__hash_node<_Tp, _Args0>, __hash_node_destructor<allocator<__hash_node<_Tp, _Args0>>>>: rt::Destroy,
    _Hash: hashing::Call<T, ()>,
    _Equal: small_map::Call<_Args0, T>,
    __hash_node<_Tp, _Args0>: ConstructWithHash<_Args0, allocator<__hash_node<_Tp, _Args0>>, _Args0>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __key: *const T,
        __args2: *mut _Args0,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, _Args0>>, bool> {
        HashTableEmplaceUniqueClosure::<
            _Tp,
            _Hash,
            _Equal,
            allocator<_Args0>,
            _Args0,
            __hash_table<_Tp, _Hash, _Equal, _Args0>,
        >::call_move_2::<T>(this, __key, __args2)
    }
}

#[cfg(feature = "torque_base")]
impl<_Tp: Copy> CallWithKey<_Tp, *const _Tp, __hash_iterator<*mut __hash_node<_Tp, _Tp>>, ()>
    for HashTableEmplaceUniqueClosure<
        _Tp,
        HashPtr<_Tp>,
        equal_to<_Tp>,
        allocator<_Tp>,
        *const _Tp,
        __hash_table<_Tp, HashPtr<_Tp>, equal_to<_Tp>>,
    >
where
    unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
    equal_to<_Tp>: small_map::Call<_Tp, _Tp>,
    __hash_node<_Tp, _Tp>: ConstructWithHash<_Tp, allocator<__hash_node<_Tp, _Tp>>, *const _Tp>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __key: *const _Tp,
        __args2: *const _Tp,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, _Tp>>, bool> {
        HashTableEmplaceUniqueClosure::<
            _Tp,
            HashPtr<_Tp>,
            equal_to<_Tp>,
            allocator<_Tp>,
            *const _Tp,
            __hash_table<_Tp, HashPtr<_Tp>, equal_to<_Tp>>,
        >::call_ptr(this, __key, __args2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, _Args1: Copy, U: Copy, V: Copy> CallWithKeyBasicBlock<T, _Args1, tuple_0, U, V>
    for HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
        ZoneAllocator<pair<T, U>>,
        _Args1,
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
    __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>: hashing::Call<T, ()>,
    equal_to<T>: small_map::Call<T, T>,
    *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            *mut ZoneAllocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            piecewise_construct_t,
            _Args1,
            tuple_0,
            V,
        >,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __key: *const T,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut _Args1,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool> {
        HashTableEmplaceUniqueClosureTuple::<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
            ZoneAllocator<pair<T, U>>,
            _Args1,
            tuple_0,
            HashTableZoneAllocator<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
                pair<T, U>,
            >,
        >::call::<V>(this, __key, __args2, __args2_2, __args2_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, _Args1: Copy, _Args2: Copy, U: Copy, V: Copy, W: Copy> CallWithKeyBasicBlock<T, _Args1, _Args2, U, W>
    for HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
        allocator<pair<T, U>>,
        _Args1,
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
    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: hashing::Call<T, ()>,
    equal_to<T>: small_map::Call<T, T>,
    __hash_table<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
        pair<T, U>,
    >: ConstructNodeHashPiecewiseConstructT<_Args1, _Args2, T, U, W>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __key: *const T,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut _Args1,
        __args2_3: *mut _Args2,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool> {
        HashTableEmplaceUniqueClosureTuple::<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            allocator<pair<T, U>>,
            _Args1,
            _Args2,
            __hash_table<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                pair<T, U>,
            >,
        >::call_tuple_move_2::<W>(this, __key, __args2, __args2_2, __args2_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, X: Copy, U: Copy, V: Copy, W: Copy, _Args1: Copy> CallWithKeyWasmCode<T, *mut T, *mut X, U>
    for HashTableEmplaceUniqueClosure_2<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, W>,
        __unordered_map_equal<T, pair<T, U>, W, V>,
        allocator<pair<T, U>>,
        *mut T,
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
    __unordered_map_hasher<T, pair<T, U>, V, W>: hashing::Call<T, ()>,
    __unordered_map_equal<T, pair<T, U>, W, V>: CallWithValue<T, U>,
    __hash_table<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, W>,
        __unordered_map_equal<T, pair<T, U>, W, V>,
        pair<T, U>,
    >: ConstructNodeHashWasmCode<T, X, U, *mut T, _Args1>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __key: *const T,
        __args2: *mut T,
        __args2_2: *mut X,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool> {
        HashTableEmplaceUniqueClosure_2::<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, W>,
            __unordered_map_equal<T, pair<T, U>, W, V>,
            allocator<pair<T, U>>,
            *mut T,
            _Args1,
            __hash_table<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, W>,
                __unordered_map_equal<T, pair<T, U>, W, V>,
                pair<T, U>,
            >,
        >::call_ref::<X>(this, __key, __args2, __args2_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, _Args0: Copy, U: Copy, _Args1: Copy> CallWithKeyWasmCode<T, _Args0, *mut U, U>
    for HashTableEmplaceUniqueClosure_2<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
        ZoneAllocator<pair<T, U>>,
        _Args0,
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
    __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>: hashing::Call<T, ()>,
    equal_to<T>: small_map::Call<T, T>,
    HashTableZoneAllocator<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
        pair<T, U>,
    >: ConstructNodeHashNode<_Args0, U, T, _Args1>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __key: *const T,
        __args2: _Args0,
        __args2_2: *mut U,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool> {
        HashTableEmplaceUniqueClosure_2::<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
            ZoneAllocator<pair<T, U>>,
            _Args0,
            _Args1,
            HashTableZoneAllocator<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, hash<T>, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, hash<T>>,
                pair<T, U>,
            >,
        >::call(this, __key, __args2, __args2_2)
    }
}

#[cfg(feature = "v8")]
impl<U: Copy, V: Copy, _Tp: Copy, T: Copy, _Hash: Copy, _Equal: Copy, _Args0: Copy> CallWithKeyIdentifier<U, V, _Tp, T>
    for HashTableEmplaceUniqueClosure<
        _Tp,
        _Hash,
        _Equal,
        ZoneAllocator<T>,
        _Args0,
        HashTableZoneAllocator<_Tp, _Hash, _Equal, T>,
    >
where
    unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, T>>>>: rt::Destroy,
    _Hash: hashing::Call<U, ()>,
    _Equal: small_map::Call<T, U>,
    HashTableZoneAllocator<_Tp, _Hash, _Equal, T>: ConstructNodeHashCompilationDependency<V, _Tp, T, _Args0>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __key: *const U,
        __args2: V,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, T>>, bool> {
        HashTableEmplaceUniqueClosure::<
            _Tp,
            _Hash,
            _Equal,
            ZoneAllocator<T>,
            _Args0,
            HashTableZoneAllocator<_Tp, _Hash, _Equal, T>,
        >::call_2::<U, V>(this, __key, __args2)
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy, _Args1: Copy, U: Copy, V: Copy>
    CallWithKeyString<T, _Args1, __hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, (), ()>
    for HashTableEmplaceUniqueClosureTuple<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
        allocator<pair<T, U>>,
        _Args1,
        tuple_0,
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
    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: hashing::Call<*const T, ()>,
    equal_to<T>: small_map::Call<*const T, *const T>,
    __hash_table<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
        pair<T, U>,
    >: ConstructNodeHashPiecewiseConstructTString<_Args1, T, U>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        __key: *const T,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut _Args1,
        __args2_3: *mut tuple_0,
    ) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<T, U>, pair<T, U>>>, bool> {
        HashTableEmplaceUniqueClosureTuple::<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            allocator<pair<T, U>>,
            _Args1,
            tuple_0,
            __hash_table<
                __hash_value_type<T, U>,
                __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
                __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
                pair<T, U>,
            >,
        >::call_tuple_3(this, __key, __args2, __args2_2, __args2_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureVoidUsize as CallWithKeyWasmCode<usize, *const usize, *const *mut rt::c_void, *mut rt::c_void>: call(this: *const Self, __key: *const usize, __args2: *const usize, __args2_2: *const *mut rt::c_void) -> pair<__hash_iterator<*mut HashNodeVoidUsize>, bool> = Self::call);
#[cfg(feature = "shell")]
rt::forward!(HashTableEmplaceUniqueClosureModuleGlobal as CallWithKeyIdentifier<Global<v8_script::Module>, *mut pair<Global<v8_script::Module>, string>, __hash_value_type<Global<v8_script::Module>, string>, pair<Global<v8_script::Module>, string>>: call(this: *const Self, __key: *const Global<v8_script::Module>, __args2: *mut pair<Global<v8_script::Module>, string>) -> pair<__hash_iterator<*mut HashNodeStringBasicStringModule>, bool> = Self::call);
#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureCallProbability as CallWithKeyWasmCode<Builtin, *const Builtin, *mut CallProbability, CallProbability>: call(this: *const Self, __key: *const Builtin, __args2: *const Builtin, __args2_2: *mut CallProbability) -> pair<__hash_iterator<*mut HashNodeCallProbability>, bool> = Self::call);
#[cfg(feature = "v8")]
rt::forward!(HashTableEmplaceUniqueClosureCodeEntryAndPosition as CallWithKeyBasicBlock<CodeEntryAndPosition, tuple_1_2<*mut CodeEntryAndPosition>, tuple_0, *mut ProfileNode, ()>: call(this: *const Self, __key: *const CodeEntryAndPosition, __args2: *const piecewise_construct_t, __args2_2: *mut tuple_1_2<*mut CodeEntryAndPosition>, __args2_3: *mut tuple_0) -> pair<__hash_iterator<*mut HashNodeProfileNode>, bool> = Self::call_code_entry_and_position);
#[cfg(feature = "torque_base")]
rt::forward!(HashTableEmplaceUniqueClosureStringBasicString as CallWithKey<string, *const string, __hash_iterator<*mut __hash_node<string, string>>, ()>: call(this: *const Self, __key: *const string, __args2: *const string) -> PairStringHashNodeHashIterator = Self::call_string_2);

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureBlockBlock_2 = HashTableEmplaceUniqueClosureAllocator<
    *mut cfg::Block,
    HashPtr<*mut cfg::Block>,
    equal_to<*mut cfg::Block>,
    *const *mut cfg::Block,
>;

pub type HashTableEmplaceUniqueClosureStringTupleUsize_2 = HashTableEmplaceUniqueClosureTupleTuple<
    UnorderedMapHasherI8CharTraitsUsize,
    UnorderedMapEqualI8CharTraitsUsize,
    tuple_1<*const string>,
    string,
    usize,
>;

pub type HashTableEmplaceUniqueClosureStringBasicString_2 =
    HashTableEmplaceUniqueClosureAllocator<string, HashBasicString, equal_to<string>, *const string>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureStringTupleLocalLabel_2 = HashTableEmplaceUniqueClosureTupleTuple<
    UnorderedMapHasherI8CharTraitsLocalLabel,
    UnorderedMapEqualI8CharTraitsLocalLabel,
    tuple_1<*const string>,
    string,
    optional<*mut Binding<LocalLabel>>,
>;

pub type HashTableEmplaceUniqueClosureUsizeHashValueTypeUsize_2 = HashTableEmplaceUniqueClosureAllocator<
    __hash_value_type<usize, usize>,
    UnorderedMapHasherUsizeUsize,
    UnorderedMapEqualUsizeUsize,
    pair<usize, usize>,
    pair<usize, usize>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureTypeVectorType_2 = HashTableEmplaceUniqueClosureTupleTuple<
    UnorderedMapHasherTypeType,
    UnorderedMapEqualTypeType,
    tuple_1<*const TypeVector>,
    TypeVector,
    *const Type,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureExpressionTuple_2 = HashTableEmplaceUniqueClosureTupleTuple<
    UnorderedMapHasherIdentifier,
    UnorderedMapEqualIdentifier,
    tuple_1<*const *const Expression>,
    *const Expression,
    *const Identifier,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureExpressionMove_2 = HashTableEmplaceUniqueClosureTupleTuple<
    UnorderedMapHasherIdentifier,
    UnorderedMapEqualIdentifier,
    tuple_1_2<*mut *const Expression>,
    *const Expression,
    *const Identifier,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureDeclarable_2 = HashTableEmplaceUniqueClosureAllocator<
    __hash_value_type<*const Declarable, usize>,
    UnorderedMapHasherUsizeDeclarable,
    UnorderedMapEqualUsizeDeclarable,
    pair<*const Declarable, usize>,
    pair<*const Declarable, usize>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureStringTupleDeclarable_2 = HashTableEmplaceUniqueClosureTupleTuple<
    UnorderedMapHasherI8CharTraitsDeclarable,
    UnorderedMapEqualI8CharTraitsDeclarable,
    tuple_1<*const string>,
    string,
    vector<*mut Declarable, allocator<*mut Declarable>>,
>;

pub type HashTableEmplaceUniqueClosureStringMoveBool_2 = HashTableEmplaceUniqueClosureTupleTuple<
    UnorderedMapHasherI8CharTraitsBool,
    UnorderedMapEqualI8CharTraitsBool,
    tuple_1_2<*mut string>,
    string,
    bool,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureClassType_2 = HashTableEmplaceUniqueClosureAllocator<
    *const ClassType,
    HashPtr<*const ClassType>,
    equal_to<*const ClassType>,
    *const ClassType,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureField_2 = HashTableEmplaceUniqueClosureAllocator<
    __hash_value_type<*const Field, usize>,
    UnorderedMapHasherUsizeField,
    UnorderedMapEqualUsizeField,
    pair<*const Field, usize>,
    pair<*const Field, usize>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureClassTypeTuple_2 = HashTableEmplaceUniqueClosureTupleTuple<
    UnorderedMapHasherInstanceTypeTree,
    UnorderedMapEqualInstanceTypeTree,
    tuple_1<*const *const ClassType>,
    *const ClassType,
    *mut InstanceTypeTree,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureStringTupleLocalValue_2 = HashTableEmplaceUniqueClosureTupleTuple<
    UnorderedMapHasherI8CharTraitsLocalValue,
    UnorderedMapEqualI8CharTraitsLocalValue,
    tuple_1<*const string>,
    string,
    optional<*mut Binding<LocalValue>>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureTypeVectorCallable_2 = HashTableEmplaceUniqueClosureTupleTuple<
    UnorderedMapHasherTypeCallable,
    UnorderedMapEqualTypeCallable,
    tuple_1<*const TypeVector>,
    TypeVector,
    *mut Callable,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureCallable_2 = HashTableEmplaceUniqueClosureAllocator<
    __hash_value_type<*mut Callable, usize>,
    UnorderedMapHasherUsizeCallable,
    UnorderedMapEqualUsizeCallable,
    pair<*mut Callable, usize>,
    pair<*mut Callable, usize>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureUnionType_2 =
    HashTableEmplaceUniqueClosureAllocator<UnionType, hash<UnionType>, equal_to<UnionType>, UnionType>;

pub type HashTableEmplaceUniqueClosureStringHashValueTypeString_2 = HashTableEmplaceUniqueClosureAllocator<
    __hash_value_type<string, string>,
    UnorderedMapHasherI8CharTraitsString,
    UnorderedMapEqualI8CharTraitsString,
    *const pair<string, string>,
    pair<string, string>,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureMacro_2 = HashTableEmplaceUniqueClosureAllocator<
    *const Macro,
    HashPtr<*const Macro>,
    equal_to<*const Macro>,
    *const *const Macro,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureBuiltinPointerType_2 = HashTableEmplaceUniqueClosureAllocator<
    BuiltinPointerType,
    hash<BuiltinPointerType>,
    equal_to<BuiltinPointerType>,
    BuiltinPointerType,
>;

#[cfg(feature = "torque_base")]
pub type HashTableEmplaceUniqueClosureValue_2 = HashTableEmplaceUniqueClosureAllocator<
    __hash_value_type<*const Value, usize>,
    UnorderedMapHasherUsizeValue,
    UnorderedMapEqualUsizeValue,
    pair<*const Value, usize>,
    pair<*const Value, usize>,
>;

impl<_Tp: Copy, _Hash: Copy, _Equal: Copy> __hash_table<_Tp, _Hash, _Equal> {
    #[inline]
    pub unsafe fn new_2() -> Self {
        Self {
            __bucket_list: UniquePtrArray::new(),
            __first_node: __hash_node_base::new(),
            __size: 0,
            __max_load_factor: 1.0,
            _of: PhantomData,
        }
    }
}

impl<_Tp: Copy, _Hash: Copy, _Equal: Copy, T: Copy> Destroy for __hash_table<_Tp, _Hash, _Equal, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { __hash_table::<_Tp, _Hash, _Equal, T>::destroy_4(this) }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Hash: Copy, _Equal: Copy, T: Copy> Destroy for HashTableZoneAllocator<_Tp, _Hash, _Equal, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { HashTableZoneAllocator::<_Tp, _Hash, _Equal, T>::destroy(this) }
}

pub trait Clear: Sized {
    unsafe fn clear(this: *mut Self);
}

pub trait AssignMove: Sized {
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self;
}

impl<T: Copy, U: Copy, V: Copy> MoveAssign
    for __hash_table<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
        pair<T, U>,
    >
where
    Self: Clear,
    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: AssignMove,
{
    #[inline(always)]
    unsafe fn __move_assign(this: *mut Self, __u: *mut Self, p2: false_type) {
        __hash_table::<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            pair<T, U>,
        >::__move_assign(this, __u, p2)
    }
}

#[cfg(feature = "testing")]
rt::forward!(__hash_table<string, HashBasicString, equal_to<string>> as MoveAssign: __move_assign(this: *mut Self, __u: *mut Self, p2: false_type) = Self::__move_assign);
#[cfg(feature = "v8")]
rt::forward!(HashTableI32I32 as MoveAssign: __move_assign(this: *mut Self, __u: *mut Self, p2: false_type) = Self::__move_assign);
#[cfg(feature = "v8")]
rt::forward!(__hash_table<*mut CodeEntry, CodeEntryHasher, CodeEntryEquals> as MoveAssign: __move_assign(this: *mut Self, __u: *mut Self, p2: false_type) = Self::__move_assign);

pub trait MoveAssign: Sized {
    unsafe fn __move_assign(this: *mut Self, __u: *mut Self, p2: false_type);
}

impl<_Tp: Copy, T: Copy, _Hash: Copy, _Equal: Copy> Begin<_Tp, T> for __hash_table<_Tp, _Hash, _Equal, T> {
    #[inline(always)]
    unsafe fn begin(this: *mut Self) -> __hash_iterator<*mut __hash_node<_Tp, T>> {
        __hash_table::<_Tp, _Hash, _Equal, T>::begin_mut(this)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, T: Copy, _Hash: Copy, _Equal: Copy> Begin<_Tp, T> for HashTableZoneAllocator<_Tp, _Hash, _Equal, T> {
    #[inline(always)]
    unsafe fn begin(this: *mut Self) -> __hash_iterator<*mut __hash_node<_Tp, T>> {
        HashTableZoneAllocator::<_Tp, _Hash, _Equal, T>::begin_mut(this)
    }
}

impl<_Tp: Copy, T: Copy, _Hash: Copy, _Equal: Copy> End_2<_Tp, T> for __hash_table<_Tp, _Hash, _Equal, T> {
    #[inline(always)]
    unsafe fn end(this: *mut Self) -> __hash_iterator<*mut __hash_node<_Tp, T>> {
        __hash_table::<_Tp, _Hash, _Equal, T>::end_mut(this)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, T: Copy, _Hash: Copy, _Equal: Copy> End_2<_Tp, T> for HashTableZoneAllocator<_Tp, _Hash, _Equal, T> {
    #[inline(always)]
    unsafe fn end(this: *mut Self) -> __hash_iterator<*mut __hash_node<_Tp, T>> {
        HashTableZoneAllocator::<_Tp, _Hash, _Equal, T>::end_mut(this)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, T: Copy, _Hash: Copy, _Equal: Copy> Begin_2<_Tp, T> for HashTableZoneAllocator<_Tp, _Hash, _Equal, T> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> __hash_const_iterator<*mut __hash_node<_Tp, T>> {
        HashTableZoneAllocator::<_Tp, _Hash, _Equal, T>::begin(this)
    }
}

impl<_Tp: Copy, T: Copy, _Hash: Copy, _Equal: Copy> Begin_2<_Tp, T> for __hash_table<_Tp, _Hash, _Equal, T> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> __hash_const_iterator<*mut __hash_node<_Tp, T>> {
        __hash_table::<_Tp, _Hash, _Equal, T>::begin(this)
    }
}

impl<_Tp: Copy, T: Copy, _Hash: Copy, _Equal: Copy> End<_Tp, T> for __hash_table<_Tp, _Hash, _Equal, T> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> __hash_const_iterator<*mut __hash_node<_Tp, T>> {
        __hash_table::<_Tp, _Hash, _Equal, T>::end(this)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, T: Copy, _Hash: Copy, _Equal: Copy> End<_Tp, T> for HashTableZoneAllocator<_Tp, _Hash, _Equal, T> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> __hash_const_iterator<*mut __hash_node<_Tp, T>> {
        HashTableZoneAllocator::<_Tp, _Hash, _Equal, T>::end(this)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Hash: Copy, _Equal: Copy, T: Copy> Clear for HashTableZoneAllocator<_Tp, _Hash, _Equal, T> {
    #[inline(always)]
    unsafe fn clear(this: *mut Self) { HashTableZoneAllocator::<_Tp, _Hash, _Equal, T>::clear(this) }
}

impl<T: Copy> Clear
    for __hash_table<
        __hash_value_type<i32, T>,
        __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
        pair<i32, T>,
    >
where
    T: Dtor<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn clear(this: *mut Self) {
        __hash_table::<
            __hash_value_type<i32, T>,
            __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
            __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
            pair<i32, T>,
        >::clear_2(this)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableBranchHintMap as Clear: clear(this: *mut Self) = Self::clear_2);
#[cfg(feature = "v8")]
rt::forward!(HashTableContext as Clear: clear(this: *mut Self) = Self::clear_2);

impl<T: Copy, U: Copy, V: Copy> Clear
    for __hash_table<
        __hash_value_type<*mut T, U>,
        __unordered_map_hasher<*mut T, pair<*mut T, U>, V, equal_to<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, V>,
        pair<*mut T, U>,
    >
where
    U: Dtor<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn clear(this: *mut Self) {
        __hash_table::<
            __hash_value_type<*mut T, U>,
            __unordered_map_hasher<*mut T, pair<*mut T, U>, V, equal_to<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, U>, equal_to<*mut T>, V>,
            pair<*mut T, U>,
        >::clear_2(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy> Clear for __hash_table<T, U, equal_to<T>>
where
    T: Dtor<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn clear(this: *mut Self) { <__hash_table<T, U, equal_to<T>>>::clear_2(this) }
}

rt::forward!(HashTableStringBasicStringString as Clear: clear(this: *mut Self) = Self::clear_3);
#[cfg(feature = "v8")]
rt::forward!(HashTableV8DebuggerScript as Clear: clear(this: *mut Self) = Self::clear_3);

#[cfg(feature = "v8")]
impl<T: Copy> Clear
    for __hash_table<
        __hash_value_type<String16, vector<T, allocator<T>>>,
        __unordered_map_hasher<String16, pair<String16, vector<T, allocator<T>>>, HashString16, equal_to<String16>>,
        __unordered_map_equal<String16, pair<String16, vector<T, allocator<T>>>, equal_to<String16>, HashString16>,
        pair<String16, vector<T, allocator<T>>>,
    >
{
    #[inline(always)]
    unsafe fn clear(this: *mut Self) {
        __hash_table::<
            __hash_value_type<String16, vector<T, allocator<T>>>,
            __unordered_map_hasher<String16, pair<String16, vector<T, allocator<T>>>, HashString16, equal_to<String16>>,
            __unordered_map_equal<String16, pair<String16, vector<T, allocator<T>>>, equal_to<String16>, HashString16>,
            pair<String16, vector<T, allocator<T>>>,
        >::clear_3(this)
    }
}

#[cfg(feature = "shell")]
rt::forward!(HashTableCounter as Clear: clear(this: *mut Self) = Self::clear_string);
#[cfg(feature = "v8")]
rt::forward!(HashTableI32FlatHashSet as Clear: clear(this: *mut Self) = Self::clear_ephemeron_hash_table);
#[cfg(feature = "v8")]
rt::forward!(HashTableScript as Clear: clear(this: *mut Self) = Self::clear_string16);

#[cfg(feature = "v8")]
impl<_Tp: Copy> HashTableZoneAllocator<_Tp, hash<_Tp>, equal_to<_Tp>, _Tp> {
    pub unsafe fn __node_insert_unique<T: Copy>(
        this: *mut Self,
        __nd: *mut __hash_node<_Tp, _Tp>,
    ) -> pair<__hash_iterator<*mut __hash_node<_Tp, _Tp>>, bool>
    where
        _Tp: HashValueWithCStr<T>,
        equal_to<_Tp>: small_map::Call<_Tp, _Tp>,
    {
        (*__nd).__hash = (*Self::hash_function_mut(this)).call_3::<T>(*__hash_node::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::__hash(__nd as *const __hash_node_base<*mut __hash_node<_Tp, _Tp>>),
            __hash_node::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::__ptr(__nd as *mut __hash_node_base<*mut __hash_node<_Tp, _Tp>>);
            inserted = true;
        }
        pair::with_u1(__hash_iterator::with_node(existing_node), inserted)
    }

    pub unsafe fn find_ptr<T: Copy>(
        this: *const Self,
        __k: *const _Tp,
    ) -> __hash_const_iterator<*mut __hash_node<_Tp, _Tp>>
    where
        _Tp: HashValueWithCStr<T>,
        equal_to<_Tp>: small_map::Call<_Tp, _Tp>,
    {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_3::<T>(*__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && <equal_to<_Tp> as small_map::Call<_Tp, _Tp>>::call(
                            *Self::key_eq(this),
                            *__hash_node::__get_value(__hash_node_base::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    #[inline]
    pub unsafe fn __count_unique<T: Copy>(this: *const Self, __k: *const _Tp) -> usize
    where
        _Tp: HashValueWithCStr<T>,
        equal_to<_Tp>: small_map::Call<_Tp, _Tp>,
    {
        ne_hash_const_iterator(Self::find_ptr::<T>(this, __k), Self::end(this)) as usize
    }
}

pub trait DoRehash<const UNIQUE_KEYS: bool>: Sized {
    unsafe fn __do_rehash(this: *mut Self, __bucket_count: usize);
}

impl<_Tp: Copy, _Hash: Copy, _Equal: Copy, T: Copy> DoRehash<true> for __hash_table<_Tp, _Hash, _Equal, T> {
    #[inline(always)]
    unsafe fn __do_rehash(this: *mut Self, __bucket_count: usize) {
        __hash_table::<_Tp, _Hash, _Equal, T>::__do_rehash_unique_keys(this, __bucket_count)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableCpuProfiler as DoRehash<false>: __do_rehash(this: *mut Self, __bucket_count: usize) = Self::__do_rehash_no_unique_keys);

impl<_Key: Copy, T: Copy, U: Copy, V: Copy>
    __hash_table<
        __hash_value_type<_Key, T>,
        __unordered_map_hasher<_Key, pair<_Key, T>, U, V>,
        __unordered_map_equal<_Key, pair<_Key, T>, V, U>,
        pair<_Key, T>,
    >
{
    pub unsafe fn find_mut_4(
        this: *mut Self,
        __k: *const _Key,
    ) -> __hash_iterator<*mut __hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, T>, U, V>: hashing::Call<_Key, ()>,
        __unordered_map_equal<_Key, pair<_Key, T>, V, U>: CallWithValue<_Key, T>,
    {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = <__unordered_map_hasher<_Key, pair<_Key, T>, U, V> as hashing::Call<_Key, ()>>::call(
                *Self::hash_function_mut(this),
                *__k,
            );
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && <__unordered_map_equal<_Key, pair<_Key, T>, V, U> as CallWithValue<_Key, T>>::call(
                            *Self::key_eq_mut(this),
                            __hash_node::__get_value(__hash_node_base::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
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
        this: *mut Self,
        __k: *const _Key,
    ) -> __hash_iterator<*mut __hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, T>, U, equal_to<_Key>>: hashing::Call<_Key, ()>,
        equal_to<_Key>: small_map::Call<_Key, _Key>,
    {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash =
                <__unordered_map_hasher<_Key, pair<_Key, T>, U, equal_to<_Key>> as hashing::Call<_Key, ()>>::call(
                    *Self::hash_function_mut(this),
                    *__k,
                );
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && (*Self::key_eq_mut(this))
                            .call_value_3(__hash_node::__get_value(__hash_node_base::__upcast(nd)), *__k)
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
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
        this: *mut Self,
        __k: *const _Key,
    ) -> __hash_iterator<*mut __hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, T>, U, V>: hashing::Call<*const _Key, ()>,
        __unordered_map_equal<_Key, pair<_Key, T>, V, U>: small_map::Call<*const pair<_Key, T>, *const _Key>,
    {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size_mut(this) != 0 {
            let hash = <__unordered_map_hasher<_Key, pair<_Key, T>, U, V> as hashing::Call<*const _Key, ()>>::call(
                *Self::hash_function_mut(this),
                __k,
            );
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && <__unordered_map_equal<_Key, pair<_Key, T>, V, U> as small_map::Call<
                            *const pair<_Key, T>,
                            *const _Key,
                        >>::call(
                            *Self::key_eq_mut(this), __hash_node::__get_value(__hash_node_base::__upcast(nd)), __k
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end_mut(this)
    }
}

impl<_Key: Copy, _Tp: Copy, T: Copy, _Hash: Copy, _Equal: Copy> FindHeapEntry<_Key, _Tp, T>
    for __hash_table<_Tp, _Hash, _Equal, T>
where
    _Hash: hashing::Call<_Key, ()>,
    _Equal: small_map::Call<T, _Key>,
{
    #[inline(always)]
    unsafe fn find(this: *mut Self, __k: *const _Key) -> __hash_iterator<*mut __hash_node<_Tp, T>> {
        __hash_table::<_Tp, _Hash, _Equal, T>::find_mut::<_Key>(this, __k)
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, T: Copy, _Hash: Copy, _Equal: Copy> FindHeapEntry<_Key, _Tp, T>
    for HashTableZoneAllocator<_Tp, _Hash, _Equal, T>
where
    _Hash: hashing::Call<_Key, ()>,
    _Equal: small_map::Call<T, _Key>,
{
    #[inline(always)]
    unsafe fn find(this: *mut Self, __k: *const _Key) -> __hash_iterator<*mut __hash_node<_Tp, T>> {
        HashTableZoneAllocator::<_Tp, _Hash, _Equal, T>::find_mut::<_Key>(this, __k)
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, T: Copy>
    HashTableZoneAllocator<
        __hash_value_type<_Key, T>,
        __unordered_map_hasher<_Key, pair<_Key, T>, hash<_Key>, equal_to<_Key>>,
        __unordered_map_equal<_Key, pair<_Key, T>, equal_to<_Key>, hash<_Key>>,
        pair<_Key, T>,
    >
{
    pub unsafe fn find_2(
        this: *const Self,
        __k: *const _Key,
    ) -> __hash_const_iterator<*mut __hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, T>, hash<_Key>, equal_to<_Key>>: hashing::Call<_Key, ()>,
        equal_to<_Key>: small_map::Call<_Key, _Key>,
    {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = <__unordered_map_hasher<_Key, pair<_Key, T>, hash<_Key>, equal_to<_Key>> as hashing::Call<
                _Key,
                (),
            >>::call(*Self::hash_function(this), *__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && (*Self::key_eq(this))
                            .call_value_3(__hash_node::__get_value(__hash_node_base::__upcast(nd)), *__k)
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }
}

impl<_Key: Copy, T: Copy>
    __hash_table<
        __hash_value_type<_Key, T>,
        __unordered_map_hasher<_Key, pair<_Key, T>, functional::hash<_Key>, equal_to<_Key>>,
        __unordered_map_equal<_Key, pair<_Key, T>, equal_to<_Key>, functional::hash<_Key>>,
        pair<_Key, T>,
    >
{
    pub unsafe fn find_2(
        this: *const Self,
        __k: *const _Key,
    ) -> __hash_const_iterator<*mut __hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, T>, functional::hash<_Key>, equal_to<_Key>>: hashing::Call<_Key, ()>,
        equal_to<_Key>: small_map::Call<_Key, _Key>,
    {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash = <__unordered_map_hasher<_Key, pair<_Key, T>, functional::hash<_Key>, equal_to<_Key>> as hashing::Call<_Key, ()>>::call(*Self::hash_function(this), *__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::__hash(nd)
                        || __constrain_hash_2(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && (*Self::key_eq(this))
                            .call_value_3(__hash_node::__get_value(__hash_node_base::__upcast(nd)), *__k)
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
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
    pub unsafe fn find_4(
        this: *const Self,
        __k: *const _Key,
    ) -> __hash_const_iterator<*mut __hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>
    where
        __unordered_map_hasher<_Key, pair<_Key, T>, U, equal_to<_Key>>: hashing::Call<*const _Key, ()>,
        equal_to<_Key>: small_map::Call<*const _Key, *const _Key>,
    {
        let bc: usize = Self::bucket_count(this);
        if bc != 0 && Self::size(this) != 0 {
            let hash: usize = <__unordered_map_hasher<_Key, pair<_Key, T>, U, equal_to<_Key>> as hashing::Call<
                *const _Key,
                (),
            >>::call(*Self::hash_function(this), __k);
            let chash: usize = __constrain_hash(hash, bc);
            let mut nd = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (hash == __hash_node_base::__hash(nd)
                        || __constrain_hash(__hash_node_base::__hash(nd), bc) == chash)
                {
                    if __hash_node_base::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_value_2(
                            __hash_node::<__hash_value_type<_Key, T>, pair<_Key, T>>::__get_value(
                                __hash_node_base::__upcast(nd),
                            ),
                            __k,
                        )
                    {
                        return __hash_const_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __erase_unique_2(this: *mut Self, __k: *const _Key) -> usize
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, T>, U, equal_to<_Key>>: hashing::Call<_Key, ()>,
        equal_to<_Key>: small_map::Call<_Key, _Key>,
    {
        let i = Self::find_mut_4(this, __k);
        if eq(i, Self::end_mut(this)) {
            return 0;
        }
        Self::erase(this, __hash_const_iterator::from___hash_node(i));
        1
    }

    pub unsafe fn __erase_unique_3(this: *mut Self, __k: *const _Key) -> usize
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>,
            __hash_node_destructor<allocator<__hash_node<__hash_value_type<_Key, T>, pair<_Key, T>>>>,
        >: rt::Destroy,
        __unordered_map_hasher<_Key, pair<_Key, T>, U, equal_to<_Key>>: hashing::Call<*const _Key, ()>,
        __unordered_map_equal<_Key, pair<_Key, T>, equal_to<_Key>, U>:
            small_map::Call<*const pair<_Key, T>, *const _Key>,
    {
        let i = Self::find_mut_2::<_Key>(this, __k);
        if eq(i, Self::end_mut(this)) {
            return 0;
        }
        Self::erase(this, __hash_const_iterator::from___hash_node(i));
        1
    }
}

impl<_Key: Copy, _Tp: Copy, T: Copy, _Hash: Copy, _Equal: Copy> Find<_Key, _Tp, T>
    for __hash_table<_Tp, _Hash, _Equal, T>
where
    _Hash: hashing::Call<_Key, ()>,
    _Equal: small_map::Call<T, _Key>,
{
    #[inline(always)]
    unsafe fn find(this: *const Self, __k: *const _Key) -> __hash_const_iterator<*mut __hash_node<_Tp, T>> {
        __hash_table::<_Tp, _Hash, _Equal, T>::find::<_Key>(this, __k)
    }
}

#[cfg(feature = "v8")]
impl<_Key: Copy, _Tp: Copy, T: Copy, _Hash: Copy, _Equal: Copy> Find<_Key, _Tp, T>
    for HashTableZoneAllocator<_Tp, _Hash, _Equal, T>
where
    _Hash: hashing::Call<_Key, ()>,
    _Equal: small_map::Call<T, _Key>,
{
    #[inline(always)]
    unsafe fn find(this: *const Self, __k: *const _Key) -> __hash_const_iterator<*mut __hash_node<_Tp, T>> {
        HashTableZoneAllocator::<_Tp, _Hash, _Equal, T>::find::<_Key>(this, __k)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    HashTableZoneAllocator<
        __hash_value_type<T, ZoneVector<*mut U>>,
        __unordered_map_hasher<T, pair<T, ZoneVector<*mut U>>, hash<T>, equal_to<T>>,
        __unordered_map_equal<T, pair<T, ZoneVector<*mut U>>, equal_to<T>, hash<T>>,
        pair<T, ZoneVector<*mut U>>,
    >
{
    pub unsafe fn __construct_node_zone_vector(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut ZoneVector<*mut U>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>,
        __hash_node_destructor<
            ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>>,
        >,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>,
            __hash_node_destructor<
                ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>>,
            >,
        >: rt::Destroy,
        __unordered_map_hasher<T, pair<T, ZoneVector<*mut U>>, hash<T>, equal_to<T>>:
            hashing::Call<*const pair<T, ZoneVector<*mut U>>, ()>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>,
            __hash_node_destructor<
                ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>>,
            >,
        >>::with_ptr_move(
            allocator_traits::allocate::<
                __hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>,
            >(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<
            *mut T,
            ZoneVector<*mut U>,
            __hash_value_type<T, ZoneVector<*mut U>>,
            T,
            ZoneVector<*mut U>,
            *mut ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>>,
            T,
            *mut ZoneVector<*mut U>,
            ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>>,
        >(unique_ptr_2::deref(&raw const h), /* hash = */ 0, na, *__args, __args_2);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            <__unordered_map_hasher<T, pair<T, ZoneVector<*mut U>>, hash<T>, equal_to<T>> as hashing::Call<
                *const pair<T, ZoneVector<*mut U>>,
                (),
            >>::call(
                *Self::hash_function_mut(this), __hash_node::__get_value(unique_ptr_2::arrow(&raw const h))
            );
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_ref(
        this: *mut Self,
        __hash: usize,
        __args: *mut T,
        __args_2: *mut ZoneVector<*mut U>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>,
        __hash_node_destructor<
            ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>>,
        >,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>,
            __hash_node_destructor<
                ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>>,
            >,
        >: rt::Destroy,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>,
            __hash_node_destructor<
                ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>>,
            >,
        >>::with_ptr_move(
            allocator_traits::allocate::<
                __hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>,
            >(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_usize::<
            *mut T,
            ZoneVector<*mut U>,
            T,
            ZoneVector<*mut U>,
            *mut ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>>,
            T,
            *mut ZoneVector<*mut U>,
            ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>>,
        >(unique_ptr_2::deref(&raw const h), /* hash = */ __hash, na, *__args, __args_2);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    HashTableZoneAllocator<
        __hash_value_type<OpIndex, ZoneVector<*mut T>>,
        __unordered_map_hasher<OpIndex, pair<OpIndex, ZoneVector<*mut T>>, hash<OpIndex>, equal_to<OpIndex>>,
        __unordered_map_equal<OpIndex, pair<OpIndex, ZoneVector<*mut T>>, equal_to<OpIndex>, hash<OpIndex>>,
        pair<OpIndex, ZoneVector<*mut T>>,
    >
{
    pub unsafe fn __construct_node_ptr_zone_vector(
        this: *mut Self,
        __args: *const OpIndex,
        __args_2: *mut ZoneVector<*mut T>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
        __hash_node_destructor<
            ZoneAllocator<
                __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
            >,
        >,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
            __hash_node_destructor<
                ZoneAllocator<
                    __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
                >,
            >,
        >: rt::Destroy,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
            __hash_node_destructor<
                ZoneAllocator<
                    __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
                >,
            >,
        >>::with_ptr_move(
            allocator_traits::allocate::<
                __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
            >(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_i32_move::<
            *const OpIndex,
            ZoneVector<*mut T>,
            __hash_value_type<OpIndex, ZoneVector<*mut T>>,
            OpIndex,
            ZoneVector<*mut T>,
            *mut ZoneAllocator<
                __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
            >,
            OpIndex,
            *mut ZoneVector<*mut T>,
            ZoneAllocator<
                __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
            >,
        >(unique_ptr_2::deref(&raw const h), /* hash = */ 0, na, *__args, __args_2);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        (*unique_ptr_2::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call_pair_2(__hash_node::__get_value(unique_ptr_2::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash_op_index(
        this: *mut Self,
        __hash: usize,
        __args: *const OpIndex,
        __args_2: *mut ZoneVector<*mut T>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
        __hash_node_destructor<
            ZoneAllocator<
                __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
            >,
        >,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
            __hash_node_destructor<
                ZoneAllocator<
                    __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
                >,
            >,
        >: rt::Destroy,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
            __hash_node_destructor<
                ZoneAllocator<
                    __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
                >,
            >,
        >>::with_ptr_move(
            allocator_traits::allocate::<
                __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
            >(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_usize::<
            *const OpIndex,
            ZoneVector<*mut T>,
            OpIndex,
            ZoneVector<*mut T>,
            *mut ZoneAllocator<
                __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
            >,
            OpIndex,
            *mut ZoneVector<*mut T>,
            ZoneAllocator<
                __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
            >,
        >(unique_ptr_2::deref(&raw const h), /* hash = */ __hash, na, *__args, __args_2);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl __hash_table<string, HashBasicString, equal_to<string>> {
    pub unsafe fn __construct_node_string<T: Copy>(this: *mut Self, __args: T) -> UniquePtrStringHashNode
    where
        string: NewWithZone<T, (), false, (), (), false>,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrStringHashNode::with_ptr_move(
            allocator_traits::allocate::<__hash_node<string, string>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32_ref::<string, string, T, (), false, (), ()>(
            UniquePtrStringHashNode::deref(&raw const h),
            /* hash = */ 0,
            *na,
            __args,
        );
        (*UniquePtrStringHashNode::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrStringHashNode::arrow(&raw const h)).__hash = (*(Self::hash_function_mut(this)
            as *const __string_hash))
            .call(__hash_node::__get_value(UniquePtrStringHashNode::arrow(&raw const h)));
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "v8")]
impl<_Equal: Copy> __hash_table<TaggedHeapObject, ObjectHasher, _Equal> {
    pub unsafe fn __construct_node_2(this: *mut Self, __args: TaggedHeapObject) -> UniquePtrHeapObjectTagged {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrHeapObjectTagged::with_ptr_move(
            allocator_traits::allocate::<__hash_node<TaggedHeapObject, TaggedHeapObject>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at::<_, _, _, allocator<__hash_node<TaggedHeapObject, TaggedHeapObject>>>(
            UniquePtrHeapObjectTagged::deref(&raw const h),
            /* hash = */ 0,
            *na,
            __args,
        );
        (*UniquePtrHeapObjectTagged::get_deleter(&raw mut h)).__value_constructed = true;
        (*UniquePtrHeapObjectTagged::arrow(&raw const h)).__hash =
            (*Self::hash_function_mut(this)).call(TaggedObject::from_tagged_impl(
                (*__hash_node::__get_value(UniquePtrHeapObjectTagged::arrow(&raw const h))).base,
            ));
        core::mem::forget(_h);
        h
    }
}

pub trait ConstructAt<T, U, _Args1, _Args2>: Sized {
    unsafe fn __construct_at(__location: Self, __args: i32, __args_2: T, __args_3: U) -> Self;
}

#[cfg(feature = "v8")]
impl<W: Copy, _Args1: Copy, T: Copy, U: Copy, V: Copy> ConstructNodeWasmCode<*mut W, _Args1, T, U>
    for __hash_table<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
        __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
        pair<T, U>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >: rt::Destroy,
    *mut pair<T, U>: memory::ConstructAt<W, *mut _Args1, *mut W, _Args1>,
    __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>: hashing::Call<*const pair<T, U>, ()>,
{
    #[inline(always)]
    unsafe fn __construct_node(
        this: *mut Self,
        __args: *mut W,
        __args_2: *mut _Args1,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    > {
        __hash_table::<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, U>, equal_to<T>, V>,
            pair<T, U>,
        >::__construct_node_ref::<_Args1, W>(this, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableConstant as ConstructNode<*mut i32, Constant, i32, *mut Constant>: __construct_node(this: *mut Self, __args: *mut i32, __args_2: *mut Constant) -> unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>> = Self::__construct_node_constant);
#[cfg(feature = "v8")]
rt::forward!(__hash_table<HashValueTypeU32, UnorderedMapHasherU32Vector, UnorderedMapEqualU32Vector, PairU32ConstU32> as ConstructNodeWasmCode<*const i32, vector<u32, allocator<u32>>, u32, vector<u32, allocator<u32>>>: __construct_node(this: *mut Self, __args: *const i32, __args_2: *mut vector<u32, allocator<u32>>) -> UniquePtrU32HashValueTypeU32 = Self::__construct_node_u32);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> ConstructNode<*mut T, ZoneVector<*mut U>, T, ZoneVector<*mut U>>
    for HashTableZoneAllocator<
        __hash_value_type<T, ZoneVector<*mut U>>,
        __unordered_map_hasher<T, pair<T, ZoneVector<*mut U>>, hash<T>, equal_to<T>>,
        __unordered_map_equal<T, pair<T, ZoneVector<*mut U>>, equal_to<T>, hash<T>>,
        pair<T, ZoneVector<*mut U>>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>,
        __hash_node_destructor<
            ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>>,
        >,
    >: rt::Destroy,
    __unordered_map_hasher<T, pair<T, ZoneVector<*mut U>>, hash<T>, equal_to<T>>:
        hashing::Call<*const pair<T, ZoneVector<*mut U>>, ()>,
{
    #[inline(always)]
    unsafe fn __construct_node(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut ZoneVector<*mut U>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>,
        __hash_node_destructor<
            ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>>,
        >,
    > {
        HashTableZoneAllocator::<
            __hash_value_type<T, ZoneVector<*mut U>>,
            __unordered_map_hasher<T, pair<T, ZoneVector<*mut U>>, hash<T>, equal_to<T>>,
            __unordered_map_equal<T, pair<T, ZoneVector<*mut U>>, equal_to<T>, hash<T>>,
            pair<T, ZoneVector<*mut U>>,
        >::__construct_node_zone_vector(this, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> ConstructNode<*const OpIndex, ZoneVector<*mut T>, OpIndex, ZoneVector<*mut T>>
    for HashTableZoneAllocator<
        __hash_value_type<OpIndex, ZoneVector<*mut T>>,
        __unordered_map_hasher<OpIndex, pair<OpIndex, ZoneVector<*mut T>>, hash<OpIndex>, equal_to<OpIndex>>,
        __unordered_map_equal<OpIndex, pair<OpIndex, ZoneVector<*mut T>>, equal_to<OpIndex>, hash<OpIndex>>,
        pair<OpIndex, ZoneVector<*mut T>>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
        __hash_node_destructor<
            ZoneAllocator<
                __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
            >,
        >,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node(
        this: *mut Self,
        __args: *const OpIndex,
        __args_2: *mut ZoneVector<*mut T>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
        __hash_node_destructor<
            ZoneAllocator<
                __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
            >,
        >,
    > {
        HashTableZoneAllocator::<
            __hash_value_type<OpIndex, ZoneVector<*mut T>>,
            __unordered_map_hasher<OpIndex, pair<OpIndex, ZoneVector<*mut T>>, hash<OpIndex>, equal_to<OpIndex>>,
            __unordered_map_equal<OpIndex, pair<OpIndex, ZoneVector<*mut T>>, equal_to<OpIndex>, hash<OpIndex>>,
            pair<OpIndex, ZoneVector<*mut T>>,
        >::__construct_node_ptr_zone_vector(this, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Hash: Copy, _Equal: Copy, _Args0: Copy> HashTableZoneAllocator<_Tp, _Hash, _Equal, _Args0> {
    pub unsafe fn __construct_node_hash_move(
        this: *mut Self,
        __hash: usize,
        __args: *mut _Args0,
    ) -> unique_ptr_2<__hash_node<_Tp, _Args0>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, _Args0>>>>
    where
        unique_ptr_2<__hash_node<_Tp, _Args0>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, _Args0>>>>:
            rt::Destroy,
    {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            __hash_node<_Tp, _Args0>,
            __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, _Args0>>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<__hash_node<_Tp, _Args0>>(na, 1),
            __hash_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_hash_node::<_, _, _, ZoneAllocator<__hash_node<_Tp, _Args0>>>(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ __hash,
            na,
            *__args,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "torque_base")]
impl<T: Copy>
    __hash_table<
        __hash_value_type<string, optional<*mut Binding<T>>>,
        __unordered_map_hasher<string, pair<string, optional<*mut Binding<T>>>, HashBasicString, equal_to<string>>,
        __unordered_map_equal<string, pair<string, optional<*mut Binding<T>>>, equal_to<string>, HashBasicString>,
        pair<string, optional<*mut Binding<T>>>,
    >
{
    pub unsafe fn __construct_node_hash_tuple_string(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const string>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<string, optional<*mut Binding<T>>>, pair<string, optional<*mut Binding<T>>>>,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<string, optional<*mut Binding<T>>>,
                    pair<string, optional<*mut Binding<T>>>,
                >,
            >,
        >,
    >
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<string, optional<*mut Binding<T>>>, pair<string, optional<*mut Binding<T>>>>,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<string, optional<*mut Binding<T>>>,
                        pair<string, optional<*mut Binding<T>>>,
                    >,
                >,
            >,
        >: rt::Destroy,
    {
        let na: *mut allocator<
            __hash_node<__hash_value_type<string, optional<*mut Binding<T>>>, pair<string, optional<*mut Binding<T>>>>,
        > = Self::__node_alloc_mut(this);
        let mut h: unique_ptr_2<
            __hash_node<__hash_value_type<string, optional<*mut Binding<T>>>, pair<string, optional<*mut Binding<T>>>>,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<string, optional<*mut Binding<T>>>,
                        pair<string, optional<*mut Binding<T>>>,
                    >,
                >,
            >,
        > = <unique_ptr_2<
            __hash_node<__hash_value_type<string, optional<*mut Binding<T>>>, pair<string, optional<*mut Binding<T>>>>,
            __hash_node_destructor<
                allocator<
                    __hash_node<
                        __hash_value_type<string, optional<*mut Binding<T>>>,
                        pair<string, optional<*mut Binding<T>>>,
                    >,
                >,
            >,
        >>::with_ptr_move(
            allocator_traits::allocate_allocator(na, 1), __hash_node_destructor::new(na, false)
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize_string(
            unique_ptr_2::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, _Hash: Copy, _Equal: Copy> ConstructNodeHashCompilationDependency<*const _Tp, _Tp, _Tp, *const _Tp>
    for HashTableZoneAllocator<_Tp, _Hash, _Equal, _Tp>
where
    unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const _Tp,
    ) -> unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<ZoneAllocator<__hash_node<_Tp, _Tp>>>> {
        HashTableZoneAllocator::<_Tp, _Hash, _Equal, _Tp>::__construct_node_hash_2(this, __hash, __args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableOperation as ConstructNodeHashCompilationDependency<*mut *const Operation, *const Operation, *const Operation, *const Operation>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut *const Operation) -> UniquePtrOperation = Self::__construct_node_hash_move);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    ConstructNodeHashCompilationDependency<
        *mut pair<i32, SnapshotTableKey<T, U, V>>,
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
        this: *mut Self,
        __hash: usize,
        __args: *mut pair<i32, SnapshotTableKey<T, U, V>>,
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
        >::__construct_node_hash_move(this, __hash, __args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableUnorderedStringSet as ConstructNodeHashCompilationDependency<*mut pair<Handle<Module>, *mut UnorderedStringSet>, __hash_value_type<Handle<Module>, *mut UnorderedStringSet>, pair<Handle<Module>, *mut UnorderedStringSet>, pair<Handle<Module>, *mut UnorderedStringSet>>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut pair<Handle<Module>, *mut UnorderedStringSet>) -> unique_ptr_2<HashNodeUnorderedStringSet, __hash_node_destructor<ZoneAllocator<HashNodeUnorderedStringSet>>> = Self::__construct_node_hash_move);
#[cfg(feature = "v8")]
rt::forward!(HashTableInlinedAllocationZoneUnorderedSet as ConstructNodeHashCompilationDependency<*mut pair<*mut InlinedAllocation, *mut ZoneUnorderedSetInlinedAllocation>, __hash_value_type<*mut InlinedAllocation, *mut ZoneUnorderedSetInlinedAllocation>, pair<*mut InlinedAllocation, *mut ZoneUnorderedSetInlinedAllocation>, pair<*mut InlinedAllocation, *mut ZoneUnorderedSetInlinedAllocation>>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut pair<*mut InlinedAllocation, *mut ZoneUnorderedSetInlinedAllocation>) -> unique_ptr_2<HashNodeInlinedAllocation, __hash_node_destructor<ZoneAllocator<HashNodeInlinedAllocation>>> = Self::__construct_node_hash_move);
#[cfg(feature = "v8")]
rt::forward!(HashTableModule as ConstructNodeHashCompilationDependency<*mut Handle<Module>, Handle<Module>, Handle<Module>, Handle<Module>>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut Handle<Module>) -> UniquePtrModuleZoneAllocator = Self::__construct_node_hash_move);

#[cfg(feature = "v8")]
impl<T: Copy> ConstructNodeHashBlock<*const Block, T, pair<*const Block, T>>
    for HashTableZoneAllocator<
        __hash_value_type<*const Block, T>,
        __unordered_map_hasher<*const Block, pair<*const Block, T>, hash<*const Block>, equal_to<*const Block>>,
        __unordered_map_equal<*const Block, pair<*const Block, T>, equal_to<*const Block>, hash<*const Block>>,
        pair<*const Block, T>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<*const Block, T>, pair<*const Block, T>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<*const Block, T>, pair<*const Block, T>>>>,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair<*const Block, T>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<*const Block, T>, pair<*const Block, T>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<*const Block, T>, pair<*const Block, T>>>>,
    > {
        HashTableZoneAllocator::<
            __hash_value_type<*const Block, T>,
            __unordered_map_hasher<*const Block, pair<*const Block, T>, hash<*const Block>, equal_to<*const Block>>,
            __unordered_map_equal<*const Block, pair<*const Block, T>, equal_to<*const Block>, hash<*const Block>>,
            pair<*const Block, T>,
        >::__construct_node_hash(this, __hash, __args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableNodeValueNode as ConstructNodeHashBlock<TupleValueNode, *mut maglev_ir::Node, *mut pair<TupleValueNode, *mut maglev_ir::Node>>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut pair<TupleValueNode, *mut maglev_ir::Node>) -> unique_ptr_2<HashNodeNodeValueNode, __hash_node_destructor<ZoneAllocator<HashNodeNodeValueNode>>> = Self::__construct_node_hash);
#[cfg(feature = "v8")]
rt::forward!(HashTableProcessedFeedback as ConstructNodeHashBlock<FeedbackSource, *const ProcessedFeedback, pair<FeedbackSource, *const ProcessedFeedback>>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut pair<FeedbackSource, *const ProcessedFeedback>) -> unique_ptr_2<HashNodeProcessedFeedback, __hash_node_destructor<ZoneAllocator<HashNodeProcessedFeedback>>> = Self::__construct_node_hash);
#[cfg(feature = "v8")]
rt::forward!(HashTableOpIndexSnapshotTableKey as ConstructNodeHashBlock<WasmMemoryAddress, SnapshotTableKeyOpIndex_2, pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut pair<WasmMemoryAddress, SnapshotTableKeyOpIndex_2>) -> unique_ptr_2<HashNodeOpIndexSnapshotTableKey, __hash_node_destructor<ZoneAllocator<HashNodeOpIndexSnapshotTableKey>>> = Self::__construct_node_hash);

#[cfg(feature = "v8")]
impl<_Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    ConstructNodeHashPiecewiseConstructT_2<_Args1, tuple_0, T, U, X>
    for __hash_table<
        __hash_value_type<T, U>,
        __unordered_map_hasher<T, pair<T, U>, V, W>,
        __unordered_map_equal<T, pair<T, U>, W, V>,
        pair<T, U>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    >: rt::Destroy,
    *mut __hash_node<__hash_value_type<T, U>, pair<T, U>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>,
            piecewise_construct_t,
            _Args1,
            tuple_0,
            X,
        >,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: piecewise_construct_t,
        __args_2: _Args1,
        __args_3: tuple_0,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, U>, pair<T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, U>, pair<T, U>>>>,
    > {
        __hash_table::<
            __hash_value_type<T, U>,
            __unordered_map_hasher<T, pair<T, U>, V, W>,
            __unordered_map_equal<T, pair<T, U>, W, V>,
            pair<T, U>,
        >::__construct_node_hash_tuple_tuple::<_Args1, X>(this, __hash, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    ConstructNodeHashPiecewiseConstructT<T, tuple_0, U, vector<V, allocator<V>>, X>
    for __hash_table<
        __hash_value_type<U, vector<V, allocator<V>>>,
        __unordered_map_hasher<U, pair<U, vector<V, allocator<V>>>, W, equal_to<U>>,
        __unordered_map_equal<U, pair<U, vector<V, allocator<V>>>, equal_to<U>, W>,
        pair<U, vector<V, allocator<V>>>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<U, vector<V, allocator<V>>>, pair<U, vector<V, allocator<V>>>>,
        __hash_node_destructor<
            allocator<__hash_node<__hash_value_type<U, vector<V, allocator<V>>>, pair<U, vector<V, allocator<V>>>>>,
        >,
    >: rt::Destroy,
    *mut __hash_node<__hash_value_type<U, vector<V, allocator<V>>>, pair<U, vector<V, allocator<V>>>>:
        ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<__hash_node<__hash_value_type<U, vector<V, allocator<V>>>, pair<U, vector<V, allocator<V>>>>>,
                piecewise_construct_t,
                T,
                tuple_0,
                X,
            >,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut T,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<U, vector<V, allocator<V>>>, pair<U, vector<V, allocator<V>>>>,
        __hash_node_destructor<
            allocator<__hash_node<__hash_value_type<U, vector<V, allocator<V>>>, pair<U, vector<V, allocator<V>>>>>,
        >,
    > {
        __hash_table::<
            __hash_value_type<U, vector<V, allocator<V>>>,
            __unordered_map_hasher<U, pair<U, vector<V, allocator<V>>>, W, equal_to<U>>,
            __unordered_map_equal<U, pair<U, vector<V, allocator<V>>>, equal_to<U>, W>,
            pair<U, vector<V, allocator<V>>>,
        >::__construct_node_hash_2::<T, tuple_0, X>(this, __hash, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    ConstructNodeHashPiecewiseConstructT<tuple_1<*const T>, tuple_0, T, unique_ptr<U, default_delete<U>>, ()>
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
    *mut __hash_node<__hash_value_type<T, unique_ptr<U, default_delete<U>>>, pair<T, unique_ptr<U, default_delete<U>>>>:
        ConstructAtSimd128ReplaceLaneOp<
                usize,
                allocator<
                    __hash_node<
                        __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
                        pair<T, unique_ptr<U, default_delete<U>>>,
                    >,
                >,
                piecewise_construct_t,
                tuple_1<*const T>,
                tuple_0,
                (),
            >,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const T>,
        __args_3: *mut tuple_0,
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
        >::__construct_node_hash_2::<tuple_1<*const T>, tuple_0, ()>(this, __hash, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> ConstructNodeHashPiecewiseConstructT<tuple_1<*const T>, tuple_0, T, shared_ptr<U>, ()>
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
    *mut __hash_node<__hash_value_type<T, shared_ptr<U>>, pair<T, shared_ptr<U>>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<T, shared_ptr<U>>, pair<T, shared_ptr<U>>>>,
            piecewise_construct_t,
            tuple_1<*const T>,
            tuple_0,
            (),
        >,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const T>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, shared_ptr<U>>, pair<T, shared_ptr<U>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, shared_ptr<U>>, pair<T, shared_ptr<U>>>>>,
    > {
        __hash_table::<
            __hash_value_type<T, shared_ptr<U>>,
            __unordered_map_hasher<T, pair<T, shared_ptr<U>>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, shared_ptr<U>>, equal_to<T>, V>,
            pair<T, shared_ptr<U>>,
        >::__construct_node_hash_2::<tuple_1<*const T>, tuple_0, ()>(this, __hash, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ConstructNodeHashPiecewiseConstructT<T, U, V, Global<W>, X>
    for __hash_table<
        __hash_value_type<V, Global<W>>,
        __unordered_map_hasher<V, pair<V, Global<W>>, functional::hash<V>, equal_to<V>>,
        __unordered_map_equal<V, pair<V, Global<W>>, equal_to<V>, functional::hash<V>>,
        pair<V, Global<W>>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<V, Global<W>>, pair<V, Global<W>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<V, Global<W>>, pair<V, Global<W>>>>>,
    >: rt::Destroy,
    *mut pair<V, Global<W>>: ConstructAtI32Pair<piecewise_construct_t, T, U, *const piecewise_construct_t, T, U, X, 0>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut T,
        __args_3: *mut U,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<V, Global<W>>, pair<V, Global<W>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<V, Global<W>>, pair<V, Global<W>>>>>,
    > {
        __hash_table::<
            __hash_value_type<V, Global<W>>,
            __unordered_map_hasher<V, pair<V, Global<W>>, functional::hash<V>, equal_to<V>>,
            __unordered_map_equal<V, pair<V, Global<W>>, equal_to<V>, functional::hash<V>>,
            pair<V, Global<W>>,
        >::__construct_node_hash_2::<T, U, X>(this, __hash, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> ConstructNodeHashPiecewiseConstructT<T, tuple_0, i32, String16, U> for HashTableString16
where
    pair<i32, String16>: NewPiecewiseConstructT<T, U>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut T,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodeString16, __hash_node_destructor<allocator<HashNodeString16>>> {
        HashTableString16::__construct_node_hash_2::<T, tuple_0, U>(this, __hash, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "shell")]
rt::forward!(HashTableF64 as ConstructNodeHashPiecewiseConstructT<tuple_1_2<*mut string>, tuple_0, string, f64, ()>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *const piecewise_construct_t, __args_2: *mut tuple_1_2<*mut string>, __args_3: *mut tuple_0) -> unique_ptr_2<HashNodeF64, __hash_node_destructor<allocator<HashNodeF64>>> = Self::__construct_node_hash_2::<tuple_1_2<*mut string>, tuple_0, ()>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> ConstructNodeHashPiecewiseConstructT<T, tuple_0, string, i32, U> for HashTableI32String
where
    string: NewWithZone<U, (), false, (), (), false>,
    *mut T: Get<U>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut T,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>> {
        HashTableI32String::__construct_node_hash_2::<T, tuple_0, U>(this, __hash, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ConstructNodeHashPiecewiseConstructT<T, tuple_0, U, *mut V, X>
    for __hash_table<
        __hash_value_type<U, *mut V>,
        __unordered_map_hasher<U, pair<U, *mut V>, W, equal_to<U>>,
        __unordered_map_equal<U, pair<U, *mut V>, equal_to<U>, W>,
        pair<U, *mut V>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<U, *mut V>, pair<U, *mut V>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<U, *mut V>, pair<U, *mut V>>>>,
    >: rt::Destroy,
    *mut __hash_node<__hash_value_type<U, *mut V>, pair<U, *mut V>>: ConstructAtSimd128ReplaceLaneOp<
            usize,
            allocator<__hash_node<__hash_value_type<U, *mut V>, pair<U, *mut V>>>,
            piecewise_construct_t,
            T,
            tuple_0,
            X,
        >,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut T,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<U, *mut V>, pair<U, *mut V>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<U, *mut V>, pair<U, *mut V>>>>,
    > {
        __hash_table::<
            __hash_value_type<U, *mut V>,
            __unordered_map_hasher<U, pair<U, *mut V>, W, equal_to<U>>,
            __unordered_map_equal<U, pair<U, *mut V>, equal_to<U>, W>,
            pair<U, *mut V>,
        >::__construct_node_hash_2::<T, tuple_0, X>(this, __hash, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableInstanceType as ConstructNodeHashPiecewiseConstructT<tuple_1_2<*mut string>, tuple_0, string, InstanceType, ()>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *const piecewise_construct_t, __args_2: *mut tuple_1_2<*mut string>, __args_3: *mut tuple_0) -> unique_ptr_2<HashNodeInstanceType, __hash_node_destructor<allocator<HashNodeInstanceType>>> = Self::__construct_node_hash_2::<tuple_1_2<*mut string>, tuple_0, ()>);
#[cfg(feature = "unittests")]
rt::forward!(HashTableCachedKey as ConstructNodeHashPiecewiseConstructT<tuple_1<*const string>, tuple_0, string, CachedKey, ()>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const string>, __args_3: *mut tuple_0) -> unique_ptr_2<HashNodeCachedKey, __hash_node_destructor<allocator<HashNodeCachedKey>>> = Self::__construct_node_hash_2::<tuple_1<*const string>, tuple_0, ()>);
#[cfg(feature = "unittests")]
rt::forward!(HashTableBranchHintMap as ConstructNodeHashPiecewiseConstructT<tuple_1_2<*mut u32>, tuple_0, u32, BranchHintMap, ()>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *const piecewise_construct_t, __args_2: *mut tuple_1_2<*mut u32>, __args_3: *mut tuple_0) -> unique_ptr_2<HashNodeBranchHintMap, __hash_node_destructor<allocator<HashNodeBranchHintMap>>> = Self::__construct_node_hash_2::<tuple_1_2<*mut u32>, tuple_0, ()>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> ConstructNodeHashPiecewiseConstructT<T, tuple_0, u32, FunctionTypeFeedback, U>
    for HashTableFunctionTypeFeedback
where
    pair<u32, FunctionTypeFeedback>: NewPiecewiseConstructT<T, U>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut T,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodeFunctionTypeFeedback, __hash_node_destructor<allocator<HashNodeFunctionTypeFeedback>>>
    {
        HashTableFunctionTypeFeedback::__construct_node_hash_2::<T, tuple_0, U>(
            this, __hash, __args, __args_2, __args_3,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(__hash_table<HashValueTypeI8, UnorderedMapHasherI8Array, UnorderedMapEqualI8Array, PairUsizeConstI8> as ConstructNodeHashPiecewiseConstructT<tuple_1<*const usize>, tuple_0, usize, UniquePtrArray_2<[i8; 0], *mut i8>, ()>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const usize>, __args_3: *mut tuple_0) -> UniquePtrUsizeHashValueTypeI8 = Self::__construct_node_hash_2::<tuple_1<*const usize>, tuple_0, ()>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ConstructNodeHashPiecewiseConstructT<T, tuple_0, U, weak_ptr<V>, X>
    for __hash_table<
        __hash_value_type<U, weak_ptr<V>>,
        __unordered_map_hasher<U, pair<U, weak_ptr<V>>, W, equal_to<U>>,
        __unordered_map_equal<U, pair<U, weak_ptr<V>>, equal_to<U>, W>,
        pair<U, weak_ptr<V>>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<U, weak_ptr<V>>, pair<U, weak_ptr<V>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<U, weak_ptr<V>>, pair<U, weak_ptr<V>>>>>,
    >: rt::Destroy,
    pair<U, weak_ptr<V>>: NewPiecewiseConstructT<T, X>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut T,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<U, weak_ptr<V>>, pair<U, weak_ptr<V>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<U, weak_ptr<V>>, pair<U, weak_ptr<V>>>>>,
    > {
        __hash_table::<
            __hash_value_type<U, weak_ptr<V>>,
            __unordered_map_hasher<U, pair<U, weak_ptr<V>>, W, equal_to<U>>,
            __unordered_map_equal<U, pair<U, weak_ptr<V>>, equal_to<U>, W>,
            pair<U, weak_ptr<V>>,
        >::__construct_node_hash_2::<T, tuple_0, X>(this, __hash, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> ConstructNodeHashPiecewiseConstructT<T, tuple_0, InstanceType, UnorderedMapI32String, U>
    for HashTableStringUnorderedMap
where
    pair<InstanceType, UnorderedMapI32String>: NewPiecewiseConstructT<T, U>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut T,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodeStringUnorderedMap, __hash_node_destructor<allocator<HashNodeStringUnorderedMap>>> {
        HashTableStringUnorderedMap::__construct_node_hash_2::<T, tuple_0, U>(this, __hash, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> ConstructNodeHashPiecewiseConstructT<T, tuple_0, *mut Isolate, PerIsolateDebugData, U>
    for HashTablePerIsolateDebugData
where
    pair<*mut Isolate, PerIsolateDebugData>: NewPiecewiseConstructT<T, U>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut T,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodePerIsolateDebugData, __hash_node_destructor<allocator<HashNodePerIsolateDebugData>>> {
        HashTablePerIsolateDebugData::__construct_node_hash_2::<T, tuple_0, U>(this, __hash, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> ConstructNodeHashPiecewiseConstructT<T, tuple_0, *mut NativeModule, CodeToLogPerModule, U>
    for HashTableCodeToLogPerModule
where
    pair<*mut NativeModule, CodeToLogPerModule>: NewPiecewiseConstructT<T, U>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut T,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodeCodeToLogPerModule, __hash_node_destructor<allocator<HashNodeCodeToLogPerModule>>> {
        HashTableCodeToLogPerModule::__construct_node_hash_2::<T, tuple_0, U>(this, __hash, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableI32UnorderedSet as ConstructNodeHashPiecewiseConstructT<tuple_1<*const String16>, tuple_0, String16, UnorderedSetI32EqualTo, ()>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const String16>, __args_3: *mut tuple_0) -> unique_ptr_2<HashNodeI32UnorderedSet, __hash_node_destructor<allocator<HashNodeI32UnorderedSet>>> = Self::__construct_node_hash_2::<tuple_1<*const String16>, tuple_0, ()>);
#[cfg(feature = "v8")]
rt::forward!(HashTableU8 as ConstructNodeHashWasmCode<*const WasmCode, UniqueArray<u8>, UniqueArray<u8>, *mut *const WasmCode, UniqueArray<u8>>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut *const WasmCode, __args_2: *mut UniqueArray<u8>) -> unique_ptr_2<HashNodeU8, __hash_node_destructor<allocator<HashNodeU8>>> = Self::__construct_node_hash_usize_move::<*const WasmCode>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy>
    ConstructNodeHashWasmCode<
        *mut T,
        unique_ptr<U, default_delete<U>>,
        unique_ptr<U, default_delete<U>>,
        *mut V,
        unique_ptr<U, default_delete<U>>,
    >
    for __hash_table<
        __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
        __unordered_map_hasher<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, W, equal_to<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, equal_to<*mut T>, W>,
        pair<*mut T, unique_ptr<U, default_delete<U>>>,
    >
where
    unique_ptr_2<
        __hash_node<
            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *mut *mut T,
        __args_2: *mut unique_ptr<U, default_delete<U>>,
    ) -> unique_ptr_2<
        __hash_node<
            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
                    pair<*mut T, unique_ptr<U, default_delete<U>>>,
                >,
            >,
        >,
    > {
        __hash_table::<
            __hash_value_type<*mut T, unique_ptr<U, default_delete<U>>>,
            __unordered_map_hasher<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, W, equal_to<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, unique_ptr<U, default_delete<U>>>, equal_to<*mut T>, W>,
            pair<*mut T, unique_ptr<U, default_delete<U>>>,
        >::__construct_node_hash_usize_move::<V>(this, __hash, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableBuiltin as ConstructNodeHashWasmCode<i32, SetI32Allocator, SetI32Allocator, *mut i32, SetI32Allocator>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut i32, __args_2: *mut SetI32Allocator) -> unique_ptr_2<HashNodeBuiltin, __hash_node_destructor<allocator<HashNodeBuiltin>>> = Self::__construct_node_hash_usize_move::<i32>);
#[cfg(feature = "v8")]
rt::forward!(HashTableWasmWrapperHandleSharedPtrI32 as ConstructNodeHashWasmCode<i32, shared_ptr<WasmWrapperHandle>, shared_ptr<WasmWrapperHandle>, *mut i32, shared_ptr<WasmWrapperHandle>>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut i32, __args_2: *mut shared_ptr<WasmWrapperHandle>) -> unique_ptr_2<HashNodeWasmWrapperHandleSharedPtr, __hash_node_destructor<allocator<HashNodeWasmWrapperHandleSharedPtr>>> = Self::__construct_node_hash_usize_move::<i32>);

#[cfg(feature = "v8")]
impl<T: Copy>
    ConstructNodeHashWasmCode<i32, vector<T, allocator<T>>, vector<T, allocator<T>>, *mut i32, vector<T, allocator<T>>>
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
        this: *mut Self,
        __hash: usize,
        __args: *mut i32,
        __args_2: *mut vector<T, allocator<T>>,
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
        >::__construct_node_hash_usize_move::<i32>(this, __hash, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableI32SmallVector as ConstructNodeHashWasmCode<i32, SmallVector<i32, 32>, SmallVector<i32, 32>, *mut i32, SmallVector<i32, 32>>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut i32, __args_2: *mut SmallVector<i32, 32>) -> unique_ptr_2<HashNodeI32SmallVector, __hash_node_destructor<allocator<HashNodeI32SmallVector>>> = Self::__construct_node_hash_usize_move::<i32>);
#[cfg(feature = "v8")]
rt::forward!(HashTableBranchHintMap as ConstructNodeHashWasmCode<u32, BranchHintMap, BranchHintMap, *mut u32, BranchHintMap>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut u32, __args_2: *mut BranchHintMap) -> unique_ptr_2<HashNodeBranchHintMap, __hash_node_destructor<allocator<HashNodeBranchHintMap>>> = Self::__construct_node_hash_usize_move::<u32>);
#[cfg(feature = "v8")]
rt::forward!(HashTableFunctionTypeFeedback as ConstructNodeHashWasmCode<u32, FunctionTypeFeedback, FunctionTypeFeedback, *mut u32, FunctionTypeFeedback>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut u32, __args_2: *mut FunctionTypeFeedback) -> unique_ptr_2<HashNodeFunctionTypeFeedback, __hash_node_destructor<allocator<HashNodeFunctionTypeFeedback>>> = Self::__construct_node_hash_usize_move::<u32>);

#[cfg(feature = "v8")]
impl<T: Copy>
    ConstructNodeHashWasmCode<
        Builtin,
        unordered_map::unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>,
        unordered_map::unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>,
        *mut Builtin,
        unordered_map::unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>,
    >
    for __hash_table<
        __hash_value_type<Builtin, unordered_map::unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        __unordered_map_hasher<
            Builtin,
            pair<Builtin, unordered_map::unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            functional::hash<i32>,
            equal_to<i32>,
        >,
        __unordered_map_equal<
            Builtin,
            pair<Builtin, unordered_map::unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            equal_to<i32>,
            functional::hash<i32>,
        >,
        pair<Builtin, unordered_map::unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
    >
where
    unique_ptr_2<
        __hash_node<
            __hash_value_type<Builtin, unordered_map::unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            pair<Builtin, unordered_map::unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<
                        Builtin,
                        unordered_map::unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>,
                    >,
                    pair<Builtin, unordered_map::unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                >,
            >,
        >,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *mut Builtin,
        __args_2: *mut unordered_map::unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>,
    ) -> unique_ptr_2<
        __hash_node<
            __hash_value_type<Builtin, unordered_map::unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            pair<Builtin, unordered_map::unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<
                        Builtin,
                        unordered_map::unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>,
                    >,
                    pair<Builtin, unordered_map::unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                >,
            >,
        >,
    > {
        __hash_table::<
            __hash_value_type<Builtin, unordered_map::unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
            __unordered_map_hasher<
                Builtin,
                pair<Builtin, unordered_map::unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                functional::hash<i32>,
                equal_to<i32>,
            >,
            __unordered_map_equal<
                Builtin,
                pair<Builtin, unordered_map::unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
                equal_to<i32>,
                functional::hash<i32>,
            >,
            pair<Builtin, unordered_map::unordered_map<i32, T, functional::hash<i32>, equal_to<i32>>>,
        >::__construct_node_hash_usize_move::<Builtin>(this, __hash, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableI32FlatHashSet as ConstructNodeHashWasmCode<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator, FlatHashSetI32Allocator, *mut Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut Tagged<EphemeronHashTable>, __args_2: *mut FlatHashSetI32Allocator) -> unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>> = Self::__construct_node_hash_usize_move::<Tagged<EphemeronHashTable>>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    ConstructNodeHash<
        *mut pair<T, weak_ptr<U>>,
        __hash_value_type<T, weak_ptr<U>>,
        pair<T, weak_ptr<U>>,
        pair<T, weak_ptr<U>>,
    >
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
        this: *mut Self,
        __hash: usize,
        __args: *mut pair<T, weak_ptr<U>>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>,
    > {
        __hash_table::<
            __hash_value_type<T, weak_ptr<U>>,
            __unordered_map_hasher<T, pair<T, weak_ptr<U>>, V, equal_to<T>>,
            __unordered_map_equal<T, pair<T, weak_ptr<U>>, equal_to<T>, V>,
            pair<T, weak_ptr<U>>,
        >::__construct_node_hash_3::<*mut pair<T, weak_ptr<U>>, (), false, (), ()>(this, __hash, __args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(HashTableStringBasicStringUsize as ConstructNodeHash<*mut pair<usize, string>, __hash_value_type<usize, string>, pair<usize, string>, pair<usize, string>>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut pair<usize, string>) -> unique_ptr_2<HashNodeStringBasicStringUsize, __hash_node_destructor<allocator<HashNodeStringBasicStringUsize>>> = Self::__construct_node_hash_3::<*mut pair<usize, string>, (), false, (), ()>);
#[cfg(feature = "v8")]
rt::forward!(HashTableI32FlatHashSet as ConstructNodeHash<*mut pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>, __hash_value_type<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>, pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>, pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>) -> unique_ptr_2<HashNodeI32FlatHashSet, __hash_node_destructor<allocator<HashNodeI32FlatHashSet>>> = Self::__construct_node_hash_3::<*mut pair<Tagged<EphemeronHashTable>, FlatHashSetI32Allocator>, i32, true, Hash<i32>, equal_to<i32>>);
#[cfg(feature = "v8")]
rt::forward!(HashTableWasmWrapperHandleSharedPtrWasmWrapperHandle as ConstructNodeHash<*mut shared_ptr<WasmWrapperHandle>, shared_ptr<WasmWrapperHandle>, shared_ptr<WasmWrapperHandle>, shared_ptr<WasmWrapperHandle>>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut shared_ptr<WasmWrapperHandle>) -> UniquePtrWasmWrapperHandle = Self::__construct_node_hash_3::<*mut shared_ptr<WasmWrapperHandle>, (), false, (), ()>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> ConstructNodeHash<T, string, string, U>
    for __hash_table<string, HashBasicString, equal_to<string>>
where
    string: NewWithZone<T, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(this: *mut Self, __hash: usize, __args: T) -> UniquePtrStringHashNode {
        <__hash_table<string, HashBasicString, equal_to<string>>>::__construct_node_hash_3::<T, (), false, (), ()>(
            this, __hash, __args,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(__hash_table<String16, HashString16, equal_to<String16>> as ConstructNodeHash<*const String16, String16, String16, *const String16>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *const String16) -> UniquePtrString16HashNode = <__hash_table<String16, HashString16, equal_to<String16>>>::__construct_node_hash_3::<*const String16, (), false, (), ()>);

#[cfg(feature = "v8")]
impl<_Args1: Copy, T: Copy> ConstructNodeHashPiecewiseConstructT<_Args1, tuple_0, i32, MapV8InspectorSessionImpl, T>
    for HashTableI32Map
where
    pair<i32, MapV8InspectorSessionImpl>: ConstructWithPiecewiseConstructT<_Args1, T>,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut _Args1,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<HashNodeI32Map, __hash_node_destructor<allocator<HashNodeI32Map>>> {
        HashTableI32Map::__construct_node_hash_tuple_tuple_3::<_Args1, T>(this, __hash, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    ConstructNodeHash<
        *mut pair<T, unique_ptr<U, default_delete<U>>>,
        __hash_value_type<T, unique_ptr<U, default_delete<U>>>,
        pair<T, unique_ptr<U, default_delete<U>>>,
        pair<T, unique_ptr<U, default_delete<U>>>,
    >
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
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair<T, unique_ptr<U, default_delete<U>>>,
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
        >::__construct_node_hash_pair_2(this, __hash, __args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__hash_table<HashValueTypeI8, UnorderedMapHasherI8Array, UnorderedMapEqualI8Array, PairUsizeConstI8> as ConstructNodeHash<*mut PairUsizeConstI8, HashValueTypeI8, PairUsizeConstI8, PairUsizeConstI8>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut PairUsizeConstI8) -> UniquePtrUsizeHashValueTypeI8 = Self::__construct_node_hash_pair_2);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy>
    ConstructNodeHashWasmCode<T, shared_ptr<U>, weak_ptr<U>, *mut T, *mut shared_ptr<U>>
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
        this: *mut Self,
        __hash: usize,
        __args: *mut T,
        __args_2: *mut shared_ptr<U>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<T, weak_ptr<U>>, pair<T, weak_ptr<U>>>>>,
    > {
        __hash_table::<
            __hash_value_type<T, weak_ptr<U>>,
            __unordered_map_hasher<T, pair<T, weak_ptr<U>>, V, W>,
            __unordered_map_equal<T, pair<T, weak_ptr<U>>, W, V>,
            pair<T, weak_ptr<U>>,
        >::__construct_node_hash_usize_shared_ptr(this, __hash, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableOpIndexDoublyThreadedList as ConstructNodeHashBlock<i32, DoublyThreadedList<SnapshotTableKeyOpIndex_2, OffsetListTraits>, pair<i32, DoublyThreadedList<SnapshotTableKeyOpIndex_2, OffsetListTraits>>>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut pair<i32, DoublyThreadedList<SnapshotTableKeyOpIndex_2, OffsetListTraits>>) -> unique_ptr_2<HashNodeOpIndexDoublyThreadedList, __hash_node_destructor<ZoneAllocator<HashNodeOpIndexDoublyThreadedList>>> = Self::__construct_node_hash_pair);
#[cfg(feature = "v8")]
rt::forward!(HashTablePropertyAccessInfo as ConstructNodeHashBlock<PropertyAccessTarget, PropertyAccessInfo, pair<PropertyAccessTarget, PropertyAccessInfo>>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut pair<PropertyAccessTarget, PropertyAccessInfo>) -> unique_ptr_2<HashNodePropertyAccessInfo, __hash_node_destructor<ZoneAllocator<HashNodePropertyAccessInfo>>> = Self::__construct_node_hash_pair);
#[cfg(feature = "v8")]
rt::forward!(HashTableGapJumpRecordRecord as ConstructNodeHashBlock<RpoNumber, ZoneVector<GapJumpRecordRecord>, pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut pair<RpoNumber, ZoneVector<GapJumpRecordRecord>>) -> unique_ptr_2<HashNodeGapJumpRecordRecord, __hash_node_destructor<ZoneAllocator<HashNodeGapJumpRecordRecord>>> = Self::__construct_node_hash_pair);
#[cfg(feature = "v8")]
rt::forward!(HashTableBaseData as ConstructNodeHashBlock<OpIndex, BaseData, pair<OpIndex, BaseData>>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut pair<OpIndex, BaseData>) -> unique_ptr_2<HashNodeBaseData, __hash_node_destructor<ZoneAllocator<HashNodeBaseData>>> = Self::__construct_node_hash_pair);
#[cfg(feature = "v8")]
rt::forward!(HashTableI32SmallVector as ConstructNodeHashPiecewiseConstructT<tuple_1<*const i32>, tuple_0, i32, SmallVector<i32, 32>, ()>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const i32>, __args_3: *mut tuple_0) -> unique_ptr_2<HashNodeI32SmallVector, __hash_node_destructor<allocator<HashNodeI32SmallVector>>> = Self::__construct_node_hash_tuple_i32);
#[cfg(feature = "v8")]
rt::forward!(HashTableScriptData as ConstructNodeHashPiecewiseConstructT<tuple_1_2<*mut i32>, TupleScript, i32, AllocationTrackerScriptData, ()>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *const piecewise_construct_t, __args_2: *mut tuple_1_2<*mut i32>, __args_3: *mut TupleScript) -> unique_ptr_2<HashNodeScriptData, __hash_node_destructor<allocator<HashNodeScriptData>>> = Self::__construct_node_hash_script);
#[cfg(feature = "v8")]
rt::forward!(HashTableConstant as ConstructNodeHashNode<*mut i32, Constant, i32, *mut Constant>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut i32, __args_2: *mut Constant) -> unique_ptr_2<HashNodeConstant, __hash_node_destructor<ZoneAllocator<HashNodeConstant>>> = Self::__construct_node_hash_i32);
#[cfg(feature = "torque_base")]
rt::forward!(HashTableBoolString as ConstructNodeHashPiecewiseConstructTString<tuple_1_2<*mut string>, string, bool>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *const piecewise_construct_t, __args_2: *mut tuple_1_2<*mut string>, __args_3: *mut tuple_0) -> unique_ptr_2<HashNodeBoolString, __hash_node_destructor<allocator<HashNodeBoolString>>> = Self::__construct_node_hash_tuple_tuple_2::<tuple_1_2<*mut string>>);
#[cfg(feature = "torque_base")]
rt::forward!(HashTableUsizeString as ConstructNodeHashPiecewiseConstructTString<tuple_1<*const string>, string, usize>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const string>, __args_3: *mut tuple_0) -> unique_ptr_2<HashNodeUsizeString, __hash_node_destructor<allocator<HashNodeUsizeString>>> = Self::__construct_node_hash_tuple_tuple_2::<tuple_1<*const string>>);

#[cfg(feature = "torque_base")]
impl<T: Copy> ConstructNodeHashPiecewiseConstructTString<tuple_1<*const TypeVector>, TypeVector, T>
    for __hash_table<
        __hash_value_type<TypeVector, T>,
        __unordered_map_hasher<TypeVector, pair<TypeVector, T>, hash<TypeVector>, equal_to<TypeVector>>,
        __unordered_map_equal<TypeVector, pair<TypeVector, T>, equal_to<TypeVector>, hash<TypeVector>>,
        pair<TypeVector, T>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<TypeVector, T>, pair<TypeVector, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<TypeVector, T>, pair<TypeVector, T>>>>,
    >: rt::Destroy,
    __hash_node<__hash_value_type<TypeVector, T>, pair<TypeVector, T>>: ConstructWithHashExpression<
            tuple_1<*const TypeVector>,
            allocator<__hash_node<__hash_value_type<TypeVector, T>, pair<TypeVector, T>>>,
        >,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const TypeVector>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<TypeVector, T>, pair<TypeVector, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<TypeVector, T>, pair<TypeVector, T>>>>,
    > {
        __hash_table::<
            __hash_value_type<TypeVector, T>,
            __unordered_map_hasher<TypeVector, pair<TypeVector, T>, hash<TypeVector>, equal_to<TypeVector>>,
            __unordered_map_equal<TypeVector, pair<TypeVector, T>, equal_to<TypeVector>, hash<TypeVector>>,
            pair<TypeVector, T>,
        >::__construct_node_hash_tuple_tuple_2::<tuple_1<*const TypeVector>>(
            this, __hash, __args, __args_2, __args_3
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(HashTableI32String as ConstructNodeHash<*mut pair<string, i32>, __hash_value_type<string, i32>, pair<string, i32>, pair<string, i32>>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut pair<string, i32>) -> unique_ptr_2<HashNodeI32String, __hash_node_destructor<allocator<HashNodeI32String>>> = Self::__construct_node_hash_string);
#[cfg(feature = "redline")]
rt::forward!(HashTableAction as ConstructNodeHashPiecewiseConstructT<tuple_1<*const string>, tuple_0, string, Action, ()>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const string>, __args_3: *mut tuple_0) -> unique_ptr_2<HashNodeAction, __hash_node_destructor<allocator<HashNodeAction>>> = Self::__construct_node_hash_tuple_action);

#[cfg(feature = "torque_base")]
impl<T: Copy> ConstructNodeHashPiecewiseConstructTString<tuple_1<*const string>, string, optional<*mut Binding<T>>>
    for __hash_table<
        __hash_value_type<string, optional<*mut Binding<T>>>,
        __unordered_map_hasher<string, pair<string, optional<*mut Binding<T>>>, HashBasicString, equal_to<string>>,
        __unordered_map_equal<string, pair<string, optional<*mut Binding<T>>>, equal_to<string>, HashBasicString>,
        pair<string, optional<*mut Binding<T>>>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<string, optional<*mut Binding<T>>>, pair<string, optional<*mut Binding<T>>>>,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<string, optional<*mut Binding<T>>>,
                    pair<string, optional<*mut Binding<T>>>,
                >,
            >,
        >,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const string>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<string, optional<*mut Binding<T>>>, pair<string, optional<*mut Binding<T>>>>,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<string, optional<*mut Binding<T>>>,
                    pair<string, optional<*mut Binding<T>>>,
                >,
            >,
        >,
    > {
        __hash_table::<
            __hash_value_type<string, optional<*mut Binding<T>>>,
            __unordered_map_hasher<string, pair<string, optional<*mut Binding<T>>>, HashBasicString, equal_to<string>>,
            __unordered_map_equal<string, pair<string, optional<*mut Binding<T>>>, equal_to<string>, HashBasicString>,
            pair<string, optional<*mut Binding<T>>>,
        >::__construct_node_hash_tuple_string(this, __hash, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(__hash_table<HashValueTypeDeclarable, UnorderedMapHasherI8CharTraitsDeclarable, UnorderedMapEqualI8CharTraitsDeclarable, PairStringBasicStringDeclarable> as ConstructNodeHashPiecewiseConstructTString<tuple_1<*const string>, string, vector<*mut Declarable, allocator<*mut Declarable>>>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const string>, __args_3: *mut tuple_0) -> UniquePtrStringHashValueTypeDeclarable = Self::__construct_node_hash_tuple_declarable);
#[cfg(feature = "builtins")]
rt::forward!(HashTableProfileDataFromFileInternal as ConstructNodeHashPiecewiseConstructT<tuple_1<*const string>, tuple_0, string, ProfileDataFromFileInternal, ()>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *const piecewise_construct_t, __args_2: *mut tuple_1<*const string>, __args_3: *mut tuple_0) -> unique_ptr_2<HashNodeProfileDataFromFileInternal, __hash_node_destructor<allocator<HashNodeProfileDataFromFileInternal>>> = Self::__construct_node_hash_tuple_profile_data_from_file_internal);
#[cfg(feature = "redline")]
rt::forward!(HashTableBindingInfo as ConstructNodeHashPiecewiseConstructT<tuple_1_2<*mut string_view>, tuple_1_2<*mut BindingInfo>, string_view, BindingInfo, ()>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *const piecewise_construct_t, __args_2: *mut tuple_1_2<*mut string_view>, __args_3: *mut tuple_1_2<*mut BindingInfo>) -> unique_ptr_2<HashNodeBindingInfo, __hash_node_destructor<allocator<HashNodeBindingInfo>>> = Self::__construct_node_hash_binding_info);
#[cfg(feature = "v8")]
rt::forward!(HashTableVariableTrackerState as ConstructNodeHashBlock<u32, VariableTrackerState, pair<u32, VariableTrackerState>>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut pair<u32, VariableTrackerState>) -> unique_ptr_2<HashNodeVariableTrackerState, __hash_node_destructor<ZoneAllocator<HashNodeVariableTrackerState>>> = Self::__construct_node_hash_u32);
#[cfg(feature = "v8")]
rt::forward!(HashTableVirtualObjectU32 as ConstructNodeHashCompilationDependency<*mut pair<u32, *mut escape_analysis::VirtualObject>, __hash_value_type<u32, *mut escape_analysis::VirtualObject>, pair<u32, *mut escape_analysis::VirtualObject>, pair<u32, *mut escape_analysis::VirtualObject>>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut pair<u32, *mut escape_analysis::VirtualObject>) -> unique_ptr_2<HashNodeVirtualObjectU32, __hash_node_destructor<ZoneAllocator<HashNodeVirtualObjectU32>>> = Self::__construct_node_hash_u32);
#[cfg(feature = "v8")]
rt::forward!(HashTableU32JSDispatchHandle as ConstructNodeHashPiecewiseConstructT_2<tuple_1<*const JSDispatchHandle>, tuple_1_2<*mut u32>, JSDispatchHandle, u32, ()>: __construct_node_hash(this: *mut Self, __hash: usize, __args: piecewise_construct_t, __args_2: tuple_1<*const JSDispatchHandle>, __args_3: tuple_1_2<*mut u32>) -> unique_ptr_2<HashNodeU32JSDispatchHandle, __hash_node_destructor<allocator<HashNodeU32JSDispatchHandle>>> = Self::__construct_node_hash_u32);
#[cfg(feature = "v8")]
rt::forward!(HashTableObjectString as ConstructNodeHashCompilationDependency<*mut pair<Handle<String>, Handle<Cell>>, __hash_value_type<Handle<String>, Handle<Object>>, pair<Handle<String>, Handle<Object>>, pair<Handle<String>, Handle<Cell>>>: __construct_node_hash(this: *mut Self, __hash: usize, __args: *mut pair<Handle<String>, Handle<Cell>>) -> unique_ptr_2<HashNodeObjectString, __hash_node_destructor<ZoneAllocator<HashNodeObjectString>>> = Self::__construct_node_hash_string);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> ConstructNodeHashNode<*mut T, ZoneVector<*mut U>, T, ZoneVector<*mut U>>
    for HashTableZoneAllocator<
        __hash_value_type<T, ZoneVector<*mut U>>,
        __unordered_map_hasher<T, pair<T, ZoneVector<*mut U>>, hash<T>, equal_to<T>>,
        __unordered_map_equal<T, pair<T, ZoneVector<*mut U>>, equal_to<T>, hash<T>>,
        pair<T, ZoneVector<*mut U>>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>,
        __hash_node_destructor<
            ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>>,
        >,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *mut T,
        __args_2: *mut ZoneVector<*mut U>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>,
        __hash_node_destructor<
            ZoneAllocator<__hash_node<__hash_value_type<T, ZoneVector<*mut U>>, pair<T, ZoneVector<*mut U>>>>,
        >,
    > {
        HashTableZoneAllocator::<
            __hash_value_type<T, ZoneVector<*mut U>>,
            __unordered_map_hasher<T, pair<T, ZoneVector<*mut U>>, hash<T>, equal_to<T>>,
            __unordered_map_equal<T, pair<T, ZoneVector<*mut U>>, equal_to<T>, hash<T>>,
            pair<T, ZoneVector<*mut U>>,
        >::__construct_node_hash_ref(this, __hash, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> ConstructNodeHashNode<*const OpIndex, ZoneVector<*mut T>, OpIndex, ZoneVector<*mut T>>
    for HashTableZoneAllocator<
        __hash_value_type<OpIndex, ZoneVector<*mut T>>,
        __unordered_map_hasher<OpIndex, pair<OpIndex, ZoneVector<*mut T>>, hash<OpIndex>, equal_to<OpIndex>>,
        __unordered_map_equal<OpIndex, pair<OpIndex, ZoneVector<*mut T>>, equal_to<OpIndex>, hash<OpIndex>>,
        pair<OpIndex, ZoneVector<*mut T>>,
    >
where
    unique_ptr_2<
        __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
        __hash_node_destructor<
            ZoneAllocator<
                __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
            >,
        >,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const OpIndex,
        __args_2: *mut ZoneVector<*mut T>,
    ) -> unique_ptr_2<
        __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
        __hash_node_destructor<
            ZoneAllocator<
                __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
            >,
        >,
    > {
        HashTableZoneAllocator::<
            __hash_value_type<OpIndex, ZoneVector<*mut T>>,
            __unordered_map_hasher<OpIndex, pair<OpIndex, ZoneVector<*mut T>>, hash<OpIndex>, equal_to<OpIndex>>,
            __unordered_map_equal<OpIndex, pair<OpIndex, ZoneVector<*mut T>>, equal_to<OpIndex>, hash<OpIndex>>,
            pair<OpIndex, ZoneVector<*mut T>>,
        >::__construct_node_hash_op_index(this, __hash, __args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> ConstructNodeHash<*const shared_ptr<T>, shared_ptr<T>, shared_ptr<T>, *const shared_ptr<T>>
    for __hash_table<shared_ptr<T>, HashSharedPtr<shared_ptr<T>>, equal_to<shared_ptr<T>>>
where
    unique_ptr_2<
        __hash_node<shared_ptr<T>, shared_ptr<T>>,
        __hash_node_destructor<allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>>,
    >: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *const shared_ptr<T>,
    ) -> unique_ptr_2<
        __hash_node<shared_ptr<T>, shared_ptr<T>>,
        __hash_node_destructor<allocator<__hash_node<shared_ptr<T>, shared_ptr<T>>>>,
    > {
        <__hash_table<shared_ptr<T>, HashSharedPtr<shared_ptr<T>>, equal_to<shared_ptr<T>>>>::__construct_node_hash_shared_ptr(this, __hash, __args)
    }
}

impl<_Tp: Copy> __hash_table<_Tp, HashPtr<_Tp>, equal_to<_Tp>> {
    #[cfg(feature = "torque_base")]
    pub unsafe fn erase_ptr___hash_node_ptr___hash_const_iterator(
        this: *mut Self,
        __p: __hash_const_iterator<*mut __hash_node<_Tp, _Tp>>,
    ) -> __hash_iterator<*mut __hash_node<_Tp, _Tp>>
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
    {
        let np = __p.__node;
        rt::check!(ne_hash_const_iterator(__p, __hash_const_iterator::<*mut __hash_node<_Tp, _Tp>>::from___hash_node(Self::end_mut(this))), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:1869: libc++ Hardening assertion __p != end() failed: unordered container::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let mut r: __hash_iterator<*mut __hash_node<_Tp, _Tp>> = __hash_iterator::with_node(np);
        __hash_iterator::inc(&raw mut r);
        &mut rt::scoped(Self::remove_ptr___hash_node_ptr___hash_const_iterator(this, __p)).0
            as *mut unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>;
        r
    }

    #[cfg(feature = "torque_base")]
    pub unsafe fn __erase_unique_ptr(this: *mut Self, __k: *const _Tp) -> usize
    where
        unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>: rt::Destroy,
        HashPtr<_Tp>: hashing::Call<_Tp, ()>,
        equal_to<_Tp>: small_map::Call<_Tp, _Tp>,
    {
        let i: __hash_iterator<*mut __hash_node<_Tp, _Tp>> = Self::find_mut_3::<_Tp>(this, __k);
        if eq(i, Self::end_mut(this)) {
            return 0;
        }
        Self::erase_ptr___hash_node_ptr___hash_const_iterator(this, __hash_const_iterator::from___hash_node(i));
        1
    }

    pub unsafe fn remove_ptr___hash_node_ptr___hash_const_iterator(
        this: *mut Self,
        __p: __hash_const_iterator<*mut __hash_node<_Tp, _Tp>>,
    ) -> unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>> {
        // current node
        let cn = __p.__node;
        let bc: usize = Self::bucket_count(this);
        let chash: usize = __constrain_hash(__hash_node_base::__hash(cn), bc);
        // find previous node
        let mut pn = *UniquePtrArray::index(&raw const (*this).__bucket_list, chash);
        while (*pn).__next != cn {
            pn = (*pn).__next;
        }
        // Fix up __bucket_list_
        // if __pn is not in same bucket (before begin is not in same bucket) &&
        //    if __cn->__next_ is not in same bucket (nullptr is not in same bucket)
        if pn == __hash_node_base::__ptr(&raw mut (*this).__first_node)
            || __constrain_hash(__hash_node_base::__hash(pn), bc) != chash
        {
            if (*cn).__next.is_null() || __constrain_hash(__hash_node_base::__hash((*cn).__next), bc) != chash {
                *UniquePtrArray::index(&raw const (*this).__bucket_list, chash) = ptr::null_mut();
            }
        }
        // if __cn->__next_ is not in same bucket (nullptr is in same bucket)
        if !(*cn).__next.is_null() {
            let nhash: usize = __constrain_hash(__hash_node_base::__hash((*cn).__next), bc);
            if nhash != chash {
                *UniquePtrArray::index(&raw const (*this).__bucket_list, nhash) = pn;
            }
        }
        // remove __cn
        (*pn).__next = (*cn).__next;
        (*cn).__next = ptr::null_mut();
        let p = Self::size_mut(this);
        *p = (*p).wrapping_sub(1);
        <unique_ptr_2<__hash_node<_Tp, _Tp>, __hash_node_destructor<allocator<__hash_node<_Tp, _Tp>>>>>::with_ptr_move(
            __hash_node_base::__upcast(cn),
            __hash_node_destructor::<allocator<__hash_node<_Tp, _Tp>>>::new(Self::__node_alloc_mut(this), true),
        )
    }
}

impl<_Key: Copy, _Tp: Copy, _Hash: Copy, _Equal: Copy, T: Copy> EraseUnique<_Key>
    for __hash_table<_Tp, _Hash, _Equal, T>
where
    unique_ptr_2<__hash_node<_Tp, T>, __hash_node_destructor<allocator<__hash_node<_Tp, T>>>>: rt::Destroy,
    _Hash: hashing::Call<_Key, ()>,
    _Equal: small_map::Call<T, _Key>,
{
    #[inline(always)]
    unsafe fn __erase_unique(this: *mut Self, __k: *const _Key) -> usize {
        __hash_table::<_Tp, _Hash, _Equal, T>::__erase_unique::<_Key>(this, __k)
    }
}

#[cfg(feature = "v8")]
rt::forward!(HashTableNodeNodeZoneAllocator as EraseUnique<*mut Node>: __erase_unique(this: *mut Self, __k: *const *mut Node) -> usize = Self::__erase_unique);

impl<T: Copy>
    __hash_table<
        __hash_value_type<i32, T>,
        __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>,
        __unordered_map_equal<i32, pair<i32, T>, equal_to<i32>, functional::hash<i32>>,
        pair<i32, T>,
    >
{
    #[inline]
    pub unsafe fn __count_unique_2(this: *const Self, __k: *const i32) -> usize
    where
        __unordered_map_hasher<i32, pair<i32, T>, functional::hash<i32>, equal_to<i32>>: hashing::Call<i32, ()>,
    {
        ne_hash_const_iterator(Self::find_2(this, __k), Self::end(this)) as usize
    }
}

impl<_Key: Copy, _Tp: Copy, _Hash: Copy, _Equal: Copy, T: Copy> CountUnique<_Key, ()>
    for __hash_table<_Tp, _Hash, _Equal, T>
where
    _Hash: hashing::Call<_Key, ()>,
    _Equal: small_map::Call<T, _Key>,
{
    #[inline(always)]
    unsafe fn __count_unique(this: *const Self, __k: *const _Key) -> usize {
        __hash_table::<_Tp, _Hash, _Equal, T>::__count_unique::<_Key>(this, __k)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, T: Copy> CountUnique<_Tp, T> for HashTableZoneAllocator<_Tp, hash<_Tp>, equal_to<_Tp>, _Tp>
where
    _Tp: HashValueWithCStr<T>,
    equal_to<_Tp>: small_map::Call<_Tp, _Tp>,
{
    #[inline(always)]
    unsafe fn __count_unique(this: *const Self, __k: *const _Tp) -> usize {
        HashTableZoneAllocator::<_Tp, hash<_Tp>, equal_to<_Tp>, _Tp>::__count_unique::<T>(this, __k)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/hash_table.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
