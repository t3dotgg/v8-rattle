//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/comparison.h, third_party/libc++/src/include/__vector/layout.h, third_party/libc++/src/include/__vector/vector.h, third_party/libc++/src/include/__vector/vector_bool.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec, OpKind,
    SourceModuleSpec, StmtSpec, SyntheticModuleKind, ThenExportSpec, ThenSettleKind, WrapperKind,
};
use crate::imports::{__libcpp_verbose_abort, assign_move_value};
use crate::include::cppgc::custom_space::CustomSpaceBase;
use crate::include::cppgc::internal::pointer_policies::{NoWriteBarrierPolicy, StrongPersistentPolicy};
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_internal::StrongRootAllocator;
use crate::include::v8_isolate::{Isolate, UseCounterFeature};
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_script::FlexibleExternalSourceStreamChunk;
use crate::include::v8_traced_handle::TracedReference;
use crate::include::v8_unwinder::MemoryRange;
use crate::include::v8_wasm::CompiledWasmModule;
use crate::lib::iterator;
use crate::lib::absl::flags::parse::UnrecognizedFlag;
use crate::lib::absl::strings::internal::str_split_internal::raw_view;
use crate::lib::algorithm::{
    UnwrapIterImplFalse, __copy, __copy_2, __copy_3, __copy_n, __unwrap_iter_impl, copy_n_ptr, equal_3, equal_str,
    fill_n, move__4,
};
use crate::lib::bit_reference::{SpecializedAlgorithmCopy, __bit_iterator};
use crate::lib::compare::{CmpUnspecifiedParam, le_2};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{
    WrapIterU8Vector, WrapIterU8Vector_2, __wrap_iter, cmp, distance_2, distance_3, eq_wrap_iter_wrap_iter, next,
    sub_wrap_iter, sub_wrap_iter_ptr_wrap_iter,
};
use crate::lib::json::value::Value;
use crate::lib::list::list;
use crate::lib::map::{MapI32I32Allocator, MapValueString};
use crate::lib::memory::{
    AllocatorCopyableAnyTuple, AllocatorElementOfImplCorpusTypeTupleCopyableAny, AllocatorTraitsCopyableAnyTuple,
    AllocatorTraitsCustomSpaceBase, AllocatorTraitsElementOfImplCorpusTypeTupleCopyableAny,
    AllocatorTraitsGCedBasicMember, AllocatorTraitsU8Vector, AllocatorTraitsValueVector, AllocatorTuple,
    AllocatorU8DictionaryEntry, __temp_value, allocator, allocator_traits, default_delete, unique_ptr,
};
use crate::lib::optional::OptionalASTNode;
use crate::lib::set::SetI32Allocator;
use crate::lib::span::span;
use crate::lib::split_buffer::{
    SplitBufferCopyableAnyTuple, SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny,
    SplitBufferSizeLayoutCopyableAnyTupleAllocator, SplitBufferSizeLayoutCopyableAnyTupleAllocatorTuple,
    SplitBufferSizeLayoutCustomSpaceBase, SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleCopyableAny,
    SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny,
    SplitBufferSizeLayoutEphemeronKey, SplitBufferSizeLayoutGCedBasicMember, SplitBufferSizeLayoutI32PersistentMap,
    SplitBufferSizeLayoutObjectTracedReference, SplitBufferSizeLayoutVariantVariant, SplitBufferU8, SplitBufferVariant,
    __split_buffer, __split_buffer_size_layout,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::TreeNodeI32I32ValueType;
use crate::lib::tuple::{
    TupleCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeVariantList, TupleI32I32U8, TupleI32I32U8Allocator, TupleList,
    TupleSimd128ArraySimd128, TupleStringBasicStringFlagsU16, TupleStringBasicStringFlagsU8, TupleU8ListTupleU8,
    TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128Simd128,
    TupleWasmOpcodeWasmOpcodeSimd128, tuple, tuple_1_3, tuple_4,
};
use crate::lib::utility::{
    PairI32Vector, PairU8SpanTestObject, PairU8SpanU8, __exception_guard_noexceptions, __exchange_ptr,
    __exchange_usize, __make_exception_guard, pair,
};
use crate::lib::variant::VariantNumType;
use crate::lib::vector::{
    VectorBasicBlock, VectorCachedData, VectorConcurrentAllocationThread, VectorConstructTransactionASTNodeAllocator,
    VectorConstructTransactionASTNodeTuple, VectorConstructTransactionAddOrSub128,
    VectorConstructTransactionAddressType, VectorConstructTransactionAllocatedOperand,
    VectorConstructTransactionArchShuffle, VectorConstructTransactionBinaryOperation,
    VectorConstructTransactionBoolTuple, VectorConstructTransactionBoolVector, VectorConstructTransactionBoundedLoop,
    VectorConstructTransactionBoundedPartialLoop, VectorConstructTransactionBreakPoint,
    VectorConstructTransactionBreakpointValues, VectorConstructTransactionCompileType,
    VectorConstructTransactionConstantOperand, VectorConstructTransactionCopyableAnyAllocator,
    VectorConstructTransactionCopyableAnyListAllocator, VectorConstructTransactionCopyableAnyListTuple,
    VectorConstructTransactionCopyableAnyTupleAllocator,
    VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAny,
    VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyTuple,
    VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyTuple_2,
    VectorConstructTransactionCopyableAnyTupleTuple, VectorConstructTransactionCopyableAnyTupleTupleTuple,
    VectorConstructTransactionCopyableAnyVariant, VectorConstructTransactionCopyableAnyVariantList,
    VectorConstructTransactionCustomSpaceIndex, VectorConstructTransactionDebugSideTableEntry,
    VectorConstructTransactionDefaultExportKind, VectorConstructTransactionDriverActionKind,
    VectorConstructTransactionDriverActionSpec, VectorConstructTransactionEdgeKind, VectorConstructTransactionEdgeSpec,
    VectorConstructTransactionElementAccess, VectorConstructTransactionElementOfImplCorpusTypeAllocatorList,
    VectorConstructTransactionElementOfImplCorpusTypeAllocatorTuple,
    VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleBool,
    VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleCopyableAny,
    VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleCopyableAnyTuple,
    VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeCopyableAny,
    VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeElementOfImplCorpusType,
    VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny,
    VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleElementOfImplCorpusType,
    VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeU8,
    VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleU8ElementOfImplCorpusType,
    VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleU8U8,
    VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantElementOfImplCorpusType,
    VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantI32,
    VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantI8U16,
    VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantI8U8,
    VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantU32,
    VectorConstructTransactionElementOfImplCorpusTypeListElementOfImplCorpusType,
    VectorConstructTransactionElementOfImplCorpusTypeListU8,
    VectorConstructTransactionElementOfImplCorpusTypeTupleTuple,
    VectorConstructTransactionElementOfImplCorpusTypeTupleVariant,
    VectorConstructTransactionElementOfImplCorpusTypeVariant,
    VectorConstructTransactionElementOfImplCorpusTypeVariantAllocator,
    VectorConstructTransactionElementOfImplCorpusTypeVariantList,
    VectorConstructTransactionElementOfImplCorpusTypeVariantList_2,
    VectorConstructTransactionElementOfImplCorpusTypeVariantVariant,
    VectorConstructTransactionElementOfImplCorpusTypeVariantVariant_2, VectorConstructTransactionF32Array16,
    VectorConstructTransactionF32Array8, VectorConstructTransactionF64Array, VectorConstructTransactionF64Pair,
    VectorConstructTransactionF64Tuple, VectorConstructTransactionFieldType,
    VectorConstructTransactionFixedArrayHandle, VectorConstructTransactionFixedArrayLocalUnchecked,
    VectorConstructTransactionFlagAllocator, VectorConstructTransactionFlagAndName,
    VectorConstructTransactionFlagTuple, VectorConstructTransactionFlexibleExternalSourceStreamChunk,
    VectorConstructTransactionFloat32Type, VectorConstructTransactionFloat64Type, VectorConstructTransactionFunction,
    VectorConstructTransactionFunctionId, VectorConstructTransactionFuzzBinopOp,
    VectorConstructTransactionFuzzExtMulPairwiseTree,
    VectorConstructTransactionGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy,
    VectorConstructTransactionGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy,
    VectorConstructTransactionGCedBasicPersistent131072, VectorConstructTransactionGCedBasicPersistent8,
    VectorConstructTransactionGCedBasicPersistentGCedStrongPersistentPolicy,
    VectorConstructTransactionGCedBasicPersistentGCedWeakPersistentPolicy, VectorConstructTransactionGenerationLimit,
    VectorConstructTransactionHeapEntry, VectorConstructTransactionI16Array, VectorConstructTransactionI32Allocator,
    VectorConstructTransactionI32ArrayAllocator, VectorConstructTransactionI32ArrayTuple,
    VectorConstructTransactionI32ListAllocator, VectorConstructTransactionI32ListTuple,
    VectorConstructTransactionI32Map, VectorConstructTransactionI32Optional,
    VectorConstructTransactionI32RecyclingZoneAllocator, VectorConstructTransactionI32Tuple,
    VectorConstructTransactionI32TupleI32, VectorConstructTransactionI32TupleI32Tuple,
    VectorConstructTransactionI32TupleU8, VectorConstructTransactionI32VectorAllocator,
    VectorConstructTransactionI32VectorDictionaryEntry, VectorConstructTransactionI32VectorPair,
    VectorConstructTransactionI32VectorTuple, VectorConstructTransactionI8, VectorConstructTransactionI8Array,
    VectorConstructTransactionI8ListTuple, VectorConstructTransactionI8ListVariant, VectorConstructTransactionI8Ptr,
    VectorConstructTransactionI8TupleTuple, VectorConstructTransactionI8TupleVariant,
    VectorConstructTransactionI8Variant, VectorConstructTransactionIRObject,
    VectorConstructTransactionInstructionOperand, VectorConstructTransactionJSArray,
    VectorConstructTransactionLastEdgeAndCounterAllocator, VectorConstructTransactionLastEdgeAndCounterVector,
    VectorConstructTransactionList, VectorConstructTransactionLoadWithToInt64Extension,
    VectorConstructTransactionMachInst2, VectorConstructTransactionMachineType, VectorConstructTransactionMemoryAccess,
    VectorConstructTransactionMemoryRange, VectorConstructTransactionMicrotaskQueueTestConfig,
    VectorConstructTransactionModuleAllocator, VectorConstructTransactionMutexTestThread,
    VectorConstructTransactionNodeAllocator_3, VectorConstructTransactionNodeMatcher,
    VectorConstructTransactionNullability, VectorConstructTransactionNumberFormatSpan,
    VectorConstructTransactionObjectRequest, VectorConstructTransactionObjectTagged,
    VectorConstructTransactionObjectTracedReference, VectorConstructTransactionOldLimit,
    VectorConstructTransactionOpKind, VectorConstructTransactionOverflowBinopOp,
    VectorConstructTransactionParameterType, VectorConstructTransactionPositionTableEntry,
    VectorConstructTransactionPrefilter, VectorConstructTransactionPrefilterTreeEntry,
    VectorConstructTransactionPropertyDetails, VectorConstructTransactionPureOperator,
    VectorConstructTransactionRecursionGroup, VectorConstructTransactionRegexp,
    VectorConstructTransactionRegexpDFAEdgeAllocator, VectorConstructTransactionRegexpDFAEdgeVector,
    VectorConstructTransactionRegexpDFAState, VectorConstructTransactionScopeType,
    VectorConstructTransactionSharedFlag, VectorConstructTransactionSharedOperator,
    VectorConstructTransactionSharedOperator_2, VectorConstructTransactionShuffleWithZeroInput,
    VectorConstructTransactionSnapshotScopeId, VectorConstructTransactionSourceModuleSpec,
    VectorConstructTransactionStateTransition, VectorConstructTransactionStmtSpec,
    VectorConstructTransactionStrPairStr, VectorConstructTransactionStrTupleI32,
    VectorConstructTransactionStringDictionaryEntry, VectorConstructTransactionStringDirectHandleUnchecked,
    VectorConstructTransactionStringHasSubstrMatcher, VectorConstructTransactionStringLocal,
    VectorConstructTransactionStringPairByteSize, VectorConstructTransactionStringPairUsize,
    VectorConstructTransactionStringTupleAllocator, VectorConstructTransactionStringTupleCopyableAny,
    VectorConstructTransactionStringTupleStringBasicString, VectorConstructTransactionStringTupleStringTuple,
    VectorConstructTransactionStringTupleTuple, VectorConstructTransactionStringVector,
    VectorConstructTransactionStringViewAllocator, VectorConstructTransactionSubType,
    VectorConstructTransactionSwizzleConstants, VectorConstructTransactionSyntheticModuleKind,
    VectorConstructTransactionTestBodyWrapped, VectorConstructTransactionTestCase,
    VectorConstructTransactionTestCaseData, VectorConstructTransactionTestCase_2, VectorConstructTransactionTestCase_3,
    VectorConstructTransactionTestCase_4, VectorConstructTransactionTestClass1,
    VectorConstructTransactionThenSettleKind, VectorConstructTransactionThreadId,
    VectorConstructTransactionTrapHandlerStyle, VectorConstructTransactionTupleListList,
    VectorConstructTransactionTupleListVariant, VectorConstructTransactionTupleTupleList,
    VectorConstructTransactionTupleTupleList_2, VectorConstructTransactionTupleTupleVariant,
    VectorConstructTransactionTupleVariantElementOfImplCorpusType, VectorConstructTransactionTupleVariantList,
    VectorConstructTransactionU16Array, VectorConstructTransactionU16DictionaryEntry,
    VectorConstructTransactionU32Tuple, VectorConstructTransactionU8Array16, VectorConstructTransactionU8Array32,
    VectorConstructTransactionU8DictionaryEntry, VectorConstructTransactionU8ListAllocator,
    VectorConstructTransactionU8ListTuple, VectorConstructTransactionU8Tuple,
    VectorConstructTransactionU8TupleAllocator, VectorConstructTransactionU8TupleList,
    VectorConstructTransactionUseCounterFeature, VectorConstructTransactionUsizeArray12,
    VectorConstructTransactionUsizeArray4, VectorConstructTransactionUsizeArray8,
    VectorConstructTransactionUsizeStrongRootAllocator, VectorConstructTransactionValType,
    VectorConstructTransactionValueAllocator, VectorConstructTransactionVariantListList,
    VectorConstructTransactionVariantListTuple, VectorConstructTransactionVariantVariant,
    VectorConstructTransactionWasmCodeRange, VectorConstructTransactionWasmValueAllocator,
    VectorConstructTransactionWord32Type, VectorConstructTransactionWord64Type, VectorConstructTransactionWrapperKind,
    VectorConstructTransactionWriteBarrierKind, VectorConstructTransactionYoungLimit,
    VectorConstructTransactionZoneIntAllocator, VectorConsumeCodeCacheTask, VectorCopyableAnyTuple,
    VectorCopyableAnyTupleTuple, VectorCustomSpaceBase, VectorDeserializeThread, VectorDestroyVectorBoolVector,
    VectorDestroyVectorCopyableAnyTupleAllocatorCopyableAny, VectorDestroyVectorCopyableAnyTupleTuple,
    VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleBool,
    VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleCopyableAny,
    VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny,
    VectorDestroyVectorI32Allocator, VectorDestroyVectorI32Map, VectorDestroyVectorI32SetAllocator,
    VectorDestroyVectorI32TupleI32Tuple, VectorDestroyVectorI32TupleU8, VectorDestroyVectorI32VectorPair,
    VectorDestroyVectorI8, VectorDestroyVectorStringMap, VectorDestroyVectorStringPairPairValue,
    VectorDestroyVectorTestBodyWrapped, VectorDestroyVectorU8DictionaryEntry, VectorDestroyVectorU8PairTestObject,
    VectorDestroyVectorU8TupleList, VectorDestroyVectorUsizeStrongRootAllocator, VectorDestroyVectorValueAllocator,
    VectorDestroyVectorValueVector, VectorDestroyVectorVariantListTuple, VectorDestroyVectorVariantVariant,
    VectorDestroyVectorWasmOpcodeFuzzBinopOp, VectorDestroyVectorZoneIntAllocator, VectorDriverActionSpec,
    VectorEdgeSpec, VectorElementOfImplCorpusTypeTupleCopyableAny, VectorElementOfImplCorpusTypeTupleCopyableAny_2,
    VectorEphemeronKey, VectorF32_16, VectorF32_8, VectorF64Array, VectorF64Pair, VectorFieldType,
    VectorFixedArrayHandle, VectorFixedArrayTagged, VectorFunction, VectorFunctionType, VectorFuzzBinopOp,
    VectorGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy,
    VectorGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy, VectorGCedBasicMember,
    VectorGCedBasicPersistent131072, VectorGCedBasicPersistent240, VectorGCedBasicPersistent8,
    VectorGCedBasicPersistentGCedStrongPersistentPolicy, VectorGCedBasicPersistentGCedWeakPersistentPolicy,
    VectorGenericKind, VectorHeapNumberHandle, VectorI16, VectorI32Array, VectorI32DictionaryEntry, VectorI32Matcher,
    VectorI32Optional, VectorI32PersistentMap, VectorI8Array32, VectorIdentityMapOnClientThread,
    VectorInfiniteLooperThread, VectorIsolateAllocatingThread, VectorJSArray,
    VectorLargeObjectConcurrentAllocationThread, VectorLastEdgeAndCounter, VectorLayoutCopyableAnyTuple,
    VectorLayoutCopyableAnyTupleTuple, VectorLayoutCustomSpaceBase,
    VectorLayoutElementOfImplCorpusTypeTupleCopyableAny, VectorLayoutElementOfImplCorpusTypeTupleCopyableAny_2,
    VectorLayoutEphemeronKey, VectorLayoutGCedBasicMember, VectorLayoutI32PersistentMap,
    VectorLayoutObjectTracedReference, VectorLayoutStringPairString, VectorLayoutStringPairValue,
    VectorLayoutTupleVariant, VectorLayoutU8DictionaryEntry, VectorLayoutU8Vector, VectorLayoutUseCounterFeature,
    VectorLayoutValueVector, VectorMapHandle, VectorMergeThread, VectorModuleGlobal, VectorModuleVector,
    VectorMutexTestThread, VectorNodeMatcher, VectorNodeMatcher_2, VectorObjectTracedReference, VectorRecursionGroup,
    VectorSharedFixedArrayAllocationThread, VectorSharedLargeOldSpaceAllocationThread,
    VectorSharedMapSpaceAllocationThread, VectorSharedOldSpaceAllocationThread,
    VectorSharedTrustedLargeObjectSpaceAllocationThread, VectorSharedTrustedSpaceAllocationThread, VectorSimd128_2,
    VectorSimd128_3, VectorSimd128_4, VectorSourceModuleSpec, VectorStmtSpec, VectorStringDictionaryEntry,
    VectorStringHandle, VectorStringHasSubstrMatcher, VectorStringLocal, VectorStringPairByteSize,
    VectorStringPairString, VectorStringPairUsize, VectorStringPairValue, VectorSubType, VectorSyntheticModuleKind,
    VectorTestingAssemblerBuffer, VectorTrustedToSharedTrustedPointerOnClient, VectorTryAbortResult,
    VectorTupleVariant, VectorU16Array, VectorU16DictionaryEntry, VectorU32Matcher, VectorU32UniquePtr,
    VectorU8Array16, VectorU8Array32, VectorU8DictionaryEntry, VectorU8Matcher, VectorU8UniquePtr, VectorU8Vector,
    VectorUseCounterFeature, VectorUsizeArray12, VectorUsizeArray4, VectorUsizeArray8, VectorUsizePairI32,
    VectorValType, VectorValueVector, VectorWasmExportedFunction, VectorWasmOpcode, __vector_layout, __vector_layout_2,
    vector, vector_2,
};
use crate::opaque::UntracedMemberTag;
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::thread_id::ThreadId;
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::common::globals::WasmCodePointer;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::backend::instruction::{AllocatedOperand, ConstantOperand, InstructionOperand};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::persistent_map::PersistentMapI32;
use crate::src::compiler::turboshaft::graph;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::vector::{VectorBool, vector_destroy_vector};
use crate::src::debug::debug_interface::ScopeIteratorScopeType;
use crate::src::debug::interface_types::Location;
use crate::src::heap::heap::StrongRootAllocatorUsize;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::tagged::TaggedObject;
use crate::src::parsing::token::TokenValue;
use crate::src::profiler::heap_snapshot_generator::HeapGraphEdge;
use crate::src::regexp::regexp_nodes::Node;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::segmented_table::SegmentedTableBaseSegmentBase;
use crate::src::utils::boxed_float::Float32;
use crate::src::utils::sparse_bit_vector::SparseBitVectorIterator;
use crate::src::wasm::value_type::{Nullability, RefTypeKind};
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_debug::EntryValue;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneIntAllocator};
use crate::src::zone::zone_segment::Segment;
use crate::test_::unittests::base::logging_unittest::TestClass1;
use crate::test_::unittests::copies::lib::algorithm;
use crate::test_::unittests::copies::lib::algorithm::{equal_number_format_span, move_backward};
use crate::test_::unittests::copies::lib::iterator::distance;
use crate::test_::unittests::copies::lib::memory::{
    __allocate_at_least, __uninitialized_allocator_copy_element_of_impl_corpus_type,
    __uninitialized_allocator_copy_i32_allocator, __uninitialized_allocator_copy_i32_tuple,
    __uninitialized_allocator_copy_i32_vector, __uninitialized_allocator_copy_i8,
    __uninitialized_allocator_copy_string_view, __uninitialized_allocator_copy_u8,
    __uninitialized_allocator_copy_value,
};
use crate::test_::unittests::copies::lib::tuple::{
    TupleElementOfImplCorpusTypeVariantVariant, TupleI32Set, TupleI32VectorI32, TupleModule, TupleModuleGraphSpec,
    TupleStr, TupleStringBasicStringI8, TupleStringBasicStringString, TupleWasmOpcode,
};
use crate::test_::unittests::execution::microtask_queue_unittest::MicrotaskQueueTestConfig;
use crate::test_::unittests::flags::flag_definitions_unittest::FlagAndName;
use crate::test_::unittests::heap::cppgc::{compactor_unittest, custom_spaces_unittest};
use crate::test_::unittests::heap::cppgc::allocation_unittest::CompactableCustomSpaceForSampler;
use crate::test_::unittests::heap::cppgc::custom_spaces_unittest::{
    CustomSpace1, CustomSpace2, DefaultCompactableCustomSpace, NotCompactableCustomSpace,
};
use crate::test_::unittests::heap::cppgc::free_list_unittest::Block;
use crate::test_::unittests::heap::cppgc::member_unittest::GCed;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{CompactableCustomSpace, EphemeronKey};
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::CustomSpaceForTest;
use crate::test_::unittests::heap::heap_unittest::{GenerationLimit, OldLimit, YoungLimit};
use crate::test_::unittests::heap::inner_pointer_resolution_unittest::ObjectRequest;
use crate::test_::unittests::heap::safepoint_unittest::{ParkedThread, RunningThread};
use crate::test_::unittests::heap::strong_root_allocator_unittest::StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped;
use crate::test_::unittests::interpreter::source_positions_unittest::TestCaseData;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
use crate::test_::unittests::snapshot::serialize_unittest::InternalFieldData;
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::trap_handler_native_unittest::TrapHandlerStyle;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
};
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{RawHashSetIteratorU8, raw_hash_set_iterator};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{LastEdgeAndCounter, RegexpDFAEdge};
use crate::third_party::fuzztest::src::fuzztest::internal::io::FilePathAndData;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTestFuzzerImplInput;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::inspector_protocol::crdtp::cbor::EnvelopeEncoder;
use crate::third_party::inspector_protocol::crdtp::cbor_test::{
    EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase, EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase,
    EncodeDecodeString16TestErrorCasesTestTestBodyTestCase, EncodeDecodeString8TestErrorCasesTestTestBodyTestCase,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first_test::TestObject;
use crate::third_party::re2::src::re2::parse::Frame;
use crate::third_party::re2::src::re2::prefilter::Prefilter;
use crate::third_party::re2::src::re2::prog::ProgInst;
use crate::third_party::re2::src::re2::regexp::{Regexp, RuneRange};

#[inline]
pub unsafe fn eq_u8(__x: *const vector<u8, allocator<u8>>, __y: *const vector<u8, allocator<u8>>) -> bool {
    let sz = vector::<u8, allocator<u8>>::size(__x);
    sz == vector::<u8, allocator<u8>>::size(__y)
        && equal_str::<u8>(
            vector::<u8, allocator<u8>>::begin(__x),
            vector::<u8, allocator<u8>>::end(__x),
            vector::<u8, allocator<u8>>::begin(__y),
        )
}

#[inline]
pub unsafe fn eq_number_format_span(
    __x: *const vector<NumberFormatSpan, allocator<NumberFormatSpan>>,
    __y: *const vector<NumberFormatSpan, allocator<NumberFormatSpan>>,
) -> bool {
    let sz = vector::<NumberFormatSpan, allocator<NumberFormatSpan>>::size(__x);
    sz == vector::<NumberFormatSpan, allocator<NumberFormatSpan>>::size(__y)
        && equal_number_format_span(
            vector::<NumberFormatSpan, allocator<NumberFormatSpan>>::begin(__x),
            vector::<NumberFormatSpan, allocator<NumberFormatSpan>>::end(__x),
            vector::<NumberFormatSpan, allocator<NumberFormatSpan>>::begin(__y),
        )
}

#[inline]
pub unsafe fn eq_debug_side_table_entry(
    __x: *const vector<DebugSideTableEntry, allocator<DebugSideTableEntry>>,
    __y: *const vector<DebugSideTableEntry, allocator<DebugSideTableEntry>>,
) -> bool {
    let sz = vector::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::size(__x);
    sz == vector::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::size(__y)
        && equal_3::<
            __wrap_iter<*const DebugSideTableEntry>,
            *const DebugSideTableEntry,
            __unwrap_iter_impl<__wrap_iter<*const DebugSideTableEntry>>,
        >(
            vector::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::begin(__x),
            vector::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::end(__x),
            vector::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::begin(__y),
        )
}

impl __vector_layout<MapI32I32Allocator, allocator<MapI32I32Allocator>> {
    #[inline]
    pub unsafe fn __relocate_i32(this: *mut Self, __buffer: *mut __split_buffer<MapI32I32Allocator>) {
        __split_buffer_size_layout::<__split_buffer<MapI32I32Allocator>, MapI32I32Allocator>::__relocate_i32(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<MapI32I32Allocator>, MapI32I32Allocator>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl VectorLayoutCopyableAnyTuple {
    #[inline]
    pub unsafe fn __relocate_copyable_any(this: *mut Self, __buffer: *mut SplitBufferCopyableAnyTuple) {
        SplitBufferSizeLayoutCopyableAnyTupleAllocator::__relocate_copyable_any_split_buffer(
            __buffer as *mut SplitBufferSizeLayoutCopyableAnyTupleAllocator,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl VectorLayoutCopyableAnyTupleTuple {
    #[inline]
    pub unsafe fn __relocate_copyable_any(
        this: *mut Self,
        __buffer: *mut __split_buffer<tuple<CopyableAny, CopyableAny, CopyableAny>>,
    ) {
        SplitBufferSizeLayoutCopyableAnyTupleAllocatorTuple::__relocate_copyable_any_split_buffer(
            __buffer as *mut SplitBufferSizeLayoutCopyableAnyTupleAllocatorTuple,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl VectorLayoutElementOfImplCorpusTypeTupleCopyableAny {
    #[inline]
    pub unsafe fn __relocate_element_of_impl_corpus_type(
        this: *mut Self,
        __buffer: *mut __split_buffer<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>,
    ) {
        SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny::__relocate_element_of_impl_corpus_type(__buffer as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny, &raw mut (*this).__begin, &raw mut (*this).__size, &raw mut (*this).__capacity);
    }
}

impl VectorLayoutElementOfImplCorpusTypeTupleCopyableAny_2 {
    #[inline]
    pub unsafe fn __relocate_element_of_impl_corpus_type(
        this: *mut Self,
        __buffer: *mut SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny,
    ) {
        SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleCopyableAny::__relocate_element_of_impl_corpus_type(
            __buffer as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleCopyableAny,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl
    __vector_layout<
        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
    >
{
    #[inline]
    pub unsafe fn __relocate_element_of_impl_corpus_type(
        this: *mut Self,
        __buffer: *mut __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
    ) {
        __split_buffer_size_layout::<
            __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        >::__relocate_element_of_impl_corpus_type(
            __buffer
                as *mut __split_buffer_size_layout<
                    __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
                    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                >,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl __vector_layout<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>> {
    #[inline]
    pub unsafe fn __relocate_u8(this: *mut Self, __buffer: *mut __split_buffer<TupleU8ListTupleU8>) {
        __split_buffer_size_layout::<__split_buffer<TupleU8ListTupleU8>, TupleU8ListTupleU8>::__relocate_u8(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<TupleU8ListTupleU8>, TupleU8ListTupleU8>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl VectorLayoutTupleVariant {
    #[inline]
    pub unsafe fn __relocate_tuple_variant(this: *mut Self, __buffer: *mut SplitBufferVariant) {
        SplitBufferSizeLayoutVariantVariant::__relocate_variant_variant(
            __buffer as *mut SplitBufferSizeLayoutVariantVariant,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl __vector_layout<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>> {
    #[inline]
    pub unsafe fn __relocate_copyable_any_tuple(
        this: *mut Self,
        __buffer: *mut __split_buffer<TupleCopyableAnyTupleCopyableAny>,
    ) {
        __split_buffer_size_layout::<__split_buffer<TupleCopyableAnyTupleCopyableAny>, TupleCopyableAnyTupleCopyableAny>::__relocate_copyable_any_tuple(__buffer as *mut __split_buffer_size_layout<__split_buffer<TupleCopyableAnyTupleCopyableAny>, TupleCopyableAnyTupleCopyableAny>, &raw mut (*this).__begin, &raw mut (*this).__size, &raw mut (*this).__capacity);
    }
}

impl __vector_layout<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>> {
    #[inline]
    pub unsafe fn __relocate_tuple_list(
        this: *mut Self,
        __buffer: *mut __split_buffer<TupleElementOfImplCorpusTypeVariantList>,
    ) {
        __split_buffer_size_layout::<
            __split_buffer<TupleElementOfImplCorpusTypeVariantList>,
            TupleElementOfImplCorpusTypeVariantList,
        >::__relocate_variant_list(
            __buffer
                as *mut __split_buffer_size_layout<
                    __split_buffer<TupleElementOfImplCorpusTypeVariantList>,
                    TupleElementOfImplCorpusTypeVariantList,
                >,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl __vector_layout<Value, allocator<Value>> {
    #[inline]
    pub unsafe fn __relocate_with_pivot_value(
        this: *mut Self,
        __buffer: *mut __split_buffer<Value>,
        __pivot: *mut Value,
    ) -> *mut Value {
        let result = __split_buffer_size_layout::<__split_buffer<Value>, Value>::__relocate_with_pivot_value(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<Value>, Value>,
            __pivot,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
        result
    }
}

impl VectorDestroyVectorValueAllocator {
    #[inline]
    pub unsafe fn call_value(this: *mut Self) {
        if !__vector_layout::<Value, allocator<Value>>::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            vector::<Value, allocator<Value>>::clear_value((*this).__vec);
            allocator_traits::<allocator<Value>>::deallocate::<Value>(
                __vector_layout::<Value, allocator<Value>>::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                __vector_layout::<Value, allocator<Value>>::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                vector::<Value, allocator<Value>>::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorTestBodyWrapped {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout::<
            StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped,
            StrongRootAllocator<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped>,
        >::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout)
        .is_null()
        {
            vector::<
                StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped,
                StrongRootAllocator<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped>,
            >::clear((*this).__vec);
            allocator_traits::<StrongRootAllocator<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped>>::deallocate_strong_root_allocator(__vector_layout::<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped, StrongRootAllocator<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped>>::__alloc_mut(&raw mut (*(*this).__vec).__layout), __vector_layout::<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped, StrongRootAllocator<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped>>::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout), vector::<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped, StrongRootAllocator<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped>>::capacity((*this).__vec));
        }
    }
}

impl VectorDestroyVectorZoneIntAllocator {
    #[inline]
    pub unsafe fn call_i32(this: *mut Self) {
        if !__vector_layout_2::<i32, ZoneIntAllocator>::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null() {
            vector_2::<i32, ZoneIntAllocator>::clear((*this).__vec);
        }
    }
}

impl VectorDestroyVectorI32Map {
    #[inline]
    pub unsafe fn call_i32_map(this: *mut Self) {
        if !__vector_layout::<MapI32I32Allocator, allocator<MapI32I32Allocator>>::__begin_ptr_mut(
            &raw mut (*(*this).__vec).__layout,
        )
        .is_null()
        {
            vector::<MapI32I32Allocator, allocator<MapI32I32Allocator>>::clear_i32_map((*this).__vec);
            allocator_traits::<allocator<MapI32I32Allocator>>::deallocate::<MapI32I32Allocator>(
                __vector_layout::<MapI32I32Allocator, allocator<MapI32I32Allocator>>::__alloc_mut(
                    &raw mut (*(*this).__vec).__layout,
                ),
                __vector_layout::<MapI32I32Allocator, allocator<MapI32I32Allocator>>::__begin_ptr_mut(
                    &raw mut (*(*this).__vec).__layout,
                ),
                vector::<MapI32I32Allocator, allocator<MapI32I32Allocator>>::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorStringMap {
    #[inline]
    pub unsafe fn call_string_map(this: *mut Self) {
        if !__vector_layout::<MapValueString, allocator<MapValueString>>::__begin_ptr_mut(
            &raw mut (*(*this).__vec).__layout,
        )
        .is_null()
        {
            vector::<MapValueString, allocator<MapValueString>>::clear_string_map((*this).__vec);
            allocator_traits::<allocator<MapValueString>>::deallocate::<MapValueString>(
                __vector_layout::<MapValueString, allocator<MapValueString>>::__alloc_mut(
                    &raw mut (*(*this).__vec).__layout,
                ),
                __vector_layout::<MapValueString, allocator<MapValueString>>::__begin_ptr_mut(
                    &raw mut (*(*this).__vec).__layout,
                ),
                vector::<MapValueString, allocator<MapValueString>>::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorU8PairTestObject {
    #[inline]
    pub unsafe fn call_u8_span(this: *mut Self) {
        if !__vector_layout::<PairU8SpanTestObject, allocator<PairU8SpanTestObject>>::__begin_ptr_mut(
            &raw mut (*(*this).__vec).__layout,
        )
        .is_null()
        {
            vector::<PairU8SpanTestObject, allocator<PairU8SpanTestObject>>::clear_u8_span((*this).__vec);
            allocator_traits::<allocator<PairU8SpanTestObject>>::deallocate::<PairU8SpanTestObject>(
                __vector_layout::<PairU8SpanTestObject, allocator<PairU8SpanTestObject>>::__alloc_mut(
                    &raw mut (*(*this).__vec).__layout,
                ),
                __vector_layout::<PairU8SpanTestObject, allocator<PairU8SpanTestObject>>::__begin_ptr_mut(
                    &raw mut (*(*this).__vec).__layout,
                ),
                vector::<PairU8SpanTestObject, allocator<PairU8SpanTestObject>>::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorStringPairPairValue {
    #[inline]
    pub unsafe fn call_string_pair(this: *mut Self) {
        if !VectorLayoutStringPairValue::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorStringPairValue::clear_string_pair((*this).__vec);
            allocator_traits::<allocator<pair<string, Value>>>::deallocate::<pair<string, Value>>(
                VectorLayoutStringPairValue::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                VectorLayoutStringPairValue::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                VectorStringPairValue::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorI32SetAllocator {
    #[inline]
    pub unsafe fn call_i32_set(this: *mut Self) {
        if !__vector_layout::<SetI32Allocator, allocator<SetI32Allocator>>::__begin_ptr_mut(
            &raw mut (*(*this).__vec).__layout,
        )
        .is_null()
        {
            vector::<SetI32Allocator, allocator<SetI32Allocator>>::clear_i32_set((*this).__vec);
            allocator_traits::<allocator<SetI32Allocator>>::deallocate::<SetI32Allocator>(
                __vector_layout::<SetI32Allocator, allocator<SetI32Allocator>>::__alloc_mut(
                    &raw mut (*(*this).__vec).__layout,
                ),
                __vector_layout::<SetI32Allocator, allocator<SetI32Allocator>>::__begin_ptr_mut(
                    &raw mut (*(*this).__vec).__layout,
                ),
                vector::<SetI32Allocator, allocator<SetI32Allocator>>::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorCopyableAnyTupleAllocatorCopyableAny {
    #[inline]
    pub unsafe fn call_copyable_any(this: *mut Self) {
        if !VectorLayoutCopyableAnyTuple::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorCopyableAnyTuple::clear_copyable_any((*this).__vec);
            allocator_traits::<AllocatorCopyableAnyTuple>::deallocate::<
                tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
            >(
                VectorLayoutCopyableAnyTuple::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                VectorLayoutCopyableAnyTuple::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                VectorCopyableAnyTuple::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type(this: *mut Self) {
        if !VectorLayoutElementOfImplCorpusTypeTupleCopyableAny::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout)
            .is_null()
        {
            VectorElementOfImplCorpusTypeTupleCopyableAny::clear_element_of_impl_corpus_type((*this).__vec);
            AllocatorTraitsElementOfImplCorpusTypeTupleCopyableAny::deallocate::<
                tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
            >(
                VectorLayoutElementOfImplCorpusTypeTupleCopyableAny::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                VectorLayoutElementOfImplCorpusTypeTupleCopyableAny::__begin_ptr_mut(
                    &raw mut (*(*this).__vec).__layout,
                ),
                VectorElementOfImplCorpusTypeTupleCopyableAny::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleCopyableAny {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type(this: *mut Self) {
        if !VectorLayoutElementOfImplCorpusTypeTupleCopyableAny_2::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout)
            .is_null()
        {
            VectorElementOfImplCorpusTypeTupleCopyableAny_2::clear_element_of_impl_corpus_type((*this).__vec);
            allocator_traits::<AllocatorElementOfImplCorpusTypeTupleCopyableAny>::deallocate::<
                tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
            >(
                VectorLayoutElementOfImplCorpusTypeTupleCopyableAny_2::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                VectorLayoutElementOfImplCorpusTypeTupleCopyableAny_2::__begin_ptr_mut(
                    &raw mut (*(*this).__vec).__layout,
                ),
                VectorElementOfImplCorpusTypeTupleCopyableAny_2::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleBool {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type(this: *mut Self) {
        if !__vector_layout::<
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
        >::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout)
        .is_null()
        {
            vector::<
                TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
            >::clear_element_of_impl_corpus_type((*this).__vec);
            allocator_traits::<allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>>::deallocate::<
                TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            >(
                __vector_layout::<
                    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                    allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
                >::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                __vector_layout::<
                    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                    allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
                >::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                vector::<
                    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                    allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
                >::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorI32TupleI32Tuple {
    #[inline]
    pub unsafe fn call_i32_tuple(this: *mut Self) {
        if !__vector_layout::<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>::__begin_ptr_mut(
            &raw mut (*(*this).__vec).__layout,
        )
        .is_null()
        {
            vector::<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>::clear_i32_tuple((*this).__vec);
            allocator_traits::<allocator<TupleI32I32U8Allocator>>::deallocate::<TupleI32I32U8Allocator>(
                __vector_layout::<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>::__alloc_mut(
                    &raw mut (*(*this).__vec).__layout,
                ),
                __vector_layout::<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>::__begin_ptr_mut(
                    &raw mut (*(*this).__vec).__layout,
                ),
                vector::<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorI32TupleU8 {
    #[inline]
    pub unsafe fn call_i32_tuple(this: *mut Self) {
        if !__vector_layout::<TupleI32I32U8, allocator<TupleI32I32U8>>::__begin_ptr_mut(
            &raw mut (*(*this).__vec).__layout,
        )
        .is_null()
        {
            vector::<TupleI32I32U8, allocator<TupleI32I32U8>>::clear_i32_tuple((*this).__vec);
            allocator_traits::<allocator<TupleI32I32U8>>::deallocate::<TupleI32I32U8>(
                __vector_layout::<TupleI32I32U8, allocator<TupleI32I32U8>>::__alloc_mut(
                    &raw mut (*(*this).__vec).__layout,
                ),
                __vector_layout::<TupleI32I32U8, allocator<TupleI32I32U8>>::__begin_ptr_mut(
                    &raw mut (*(*this).__vec).__layout,
                ),
                vector::<TupleI32I32U8, allocator<TupleI32I32U8>>::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorU8TupleList {
    #[inline]
    pub unsafe fn call_u8_tuple(this: *mut Self) {
        if !__vector_layout::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::__begin_ptr_mut(
            &raw mut (*(*this).__vec).__layout,
        )
        .is_null()
        {
            vector::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::clear_u8_tuple((*this).__vec);
            allocator_traits::<allocator<TupleU8ListTupleU8>>::deallocate::<TupleU8ListTupleU8>(
                __vector_layout::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::__alloc_mut(
                    &raw mut (*(*this).__vec).__layout,
                ),
                __vector_layout::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::__begin_ptr_mut(
                    &raw mut (*(*this).__vec).__layout,
                ),
                vector::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorVariantVariant {
    #[inline]
    pub unsafe fn call_tuple_variant(this: *mut Self) {
        if !VectorLayoutTupleVariant::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorTupleVariant::clear_tuple_variant((*this).__vec);
            allocator_traits::<AllocatorTuple>::deallocate::<
                TupleList<
                    list<
                        TupleElementOfImplCorpusTypeVariantVariant,
                        allocator<TupleElementOfImplCorpusTypeVariantVariant>,
                    >,
                >,
            >(
                VectorLayoutTupleVariant::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                VectorLayoutTupleVariant::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                VectorTupleVariant::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorCopyableAnyTupleTuple {
    #[inline]
    pub unsafe fn call_copyable_any_tuple(this: *mut Self) {
        if !__vector_layout::<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>>::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            vector::<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>>::clear_copyable_any_tuple((*this).__vec);
            allocator_traits::<allocator<TupleCopyableAnyTupleCopyableAny>>::deallocate::<TupleCopyableAnyTupleCopyableAny>(__vector_layout::<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>>::__alloc_mut(&raw mut (*(*this).__vec).__layout), __vector_layout::<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>>::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout), vector::<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>>::capacity((*this).__vec));
        }
    }
}

impl VectorDestroyVectorVariantListTuple {
    #[inline]
    pub unsafe fn call_tuple_list(this: *mut Self) {
        if !__vector_layout::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            vector::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::clear_tuple_list((*this).__vec);
            allocator_traits::<allocator<TupleElementOfImplCorpusTypeVariantList>>::deallocate::<TupleElementOfImplCorpusTypeVariantList>(__vector_layout::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::__alloc_mut(&raw mut (*(*this).__vec).__layout), __vector_layout::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout), vector::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::capacity((*this).__vec));
        }
    }
}

impl VectorDestroyVectorWasmOpcodeFuzzBinopOp {
    #[inline]
    pub unsafe fn call_wasm_opcode(this: *mut Self) {
        if !__vector_layout::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            vector::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>::clear_wasm_opcode((*this).__vec);
            allocator_traits::<allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>::deallocate::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>(__vector_layout::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>::__alloc_mut(&raw mut (*(*this).__vec).__layout), __vector_layout::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout), vector::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>::capacity((*this).__vec));
        }
    }
}

impl VectorDestroyVectorValueVector {
    #[inline]
    pub unsafe fn call_value_vector(this: *mut Self) {
        if !VectorLayoutValueVector::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorValueVector::clear_value_vector((*this).__vec);
            AllocatorTraitsValueVector::deallocate::<vector<Value, allocator<Value>>>(
                VectorLayoutValueVector::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                VectorLayoutValueVector::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                VectorValueVector::capacity((*this).__vec),
            );
        }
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

impl rt::Destroy for VectorConstructTransactionI8Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8Ptr) { VectorConstructTransactionI8Ptr::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionCustomSpaceIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCustomSpaceIndex) {
        VectorConstructTransactionCustomSpaceIndex::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy,
    ) {
        VectorConstructTransactionGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy,
    ) {
        VectorConstructTransactionGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionGCedBasicPersistentGCedStrongPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionGCedBasicPersistentGCedStrongPersistentPolicy) {
        VectorConstructTransactionGCedBasicPersistentGCedStrongPersistentPolicy::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionGCedBasicPersistentGCedWeakPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionGCedBasicPersistentGCedWeakPersistentPolicy) {
        VectorConstructTransactionGCedBasicPersistentGCedWeakPersistentPolicy::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionGCedBasicPersistent131072 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionGCedBasicPersistent131072) {
        VectorConstructTransactionGCedBasicPersistent131072::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionGCedBasicPersistent8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionGCedBasicPersistent8) {
        VectorConstructTransactionGCedBasicPersistent8::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyAllocator) {
        VectorConstructTransactionCopyableAnyAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringDictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringDictionaryEntry) {
        VectorConstructTransactionStringDictionaryEntry::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32VectorDictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32VectorDictionaryEntry) {
        VectorConstructTransactionI32VectorDictionaryEntry::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8DictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8DictionaryEntry) {
        VectorConstructTransactionU8DictionaryEntry::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU16DictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU16DictionaryEntry) {
        VectorConstructTransactionU16DictionaryEntry::destroy(this)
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
        VectorConstructTransactionI32RecyclingZoneAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionZoneIntAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionZoneIntAllocator) {
        VectorConstructTransactionZoneIntAllocator::destroy(this)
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

impl rt::Destroy for VectorConstructTransactionF64Array {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionF64Array) {
        VectorConstructTransactionF64Array::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionF32Array16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionF32Array16) {
        VectorConstructTransactionF32Array16::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionF32Array8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionF32Array8) {
        VectorConstructTransactionF32Array8::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32ArrayAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32ArrayAllocator) {
        VectorConstructTransactionI32ArrayAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI16Array {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI16Array) {
        VectorConstructTransactionI16Array::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI8Array {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8Array) { VectorConstructTransactionI8Array::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionU8Array16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8Array16) {
        VectorConstructTransactionU8Array16::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8Array32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8Array32) {
        VectorConstructTransactionU8Array32::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionUsizeArray12 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionUsizeArray12) {
        VectorConstructTransactionUsizeArray12::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionUsizeArray4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionUsizeArray4) {
        VectorConstructTransactionUsizeArray4::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionUsizeArray8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionUsizeArray8) {
        VectorConstructTransactionUsizeArray8::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU16Array {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU16Array) {
        VectorConstructTransactionU16Array::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyListAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyListAllocator) {
        VectorConstructTransactionCopyableAnyListAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorList {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorList) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorList::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32ListAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32ListAllocator) {
        VectorConstructTransactionI32ListAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI8ListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8ListTuple) {
        VectorConstructTransactionI8ListTuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeListElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeListElementOfImplCorpusType) {
        VectorConstructTransactionElementOfImplCorpusTypeListElementOfImplCorpusType::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeListU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeListU8) {
        VectorConstructTransactionElementOfImplCorpusTypeListU8::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8ListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8ListTuple) {
        VectorConstructTransactionU8ListTuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringTupleAllocator) {
        VectorConstructTransactionStringTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI8ListVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8ListVariant) {
        VectorConstructTransactionI8ListVariant::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeVariantList {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeVariantList) {
        VectorConstructTransactionElementOfImplCorpusTypeVariantList::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTupleListList {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTupleListList) {
        VectorConstructTransactionTupleListList::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTupleListVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTupleListVariant) {
        VectorConstructTransactionTupleListVariant::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8ListAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8ListAllocator) {
        VectorConstructTransactionU8ListAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionVariantListList {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionVariantListList) {
        VectorConstructTransactionVariantListList::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32Map {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32Map) { VectorConstructTransactionI32Map::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionI32Optional {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32Optional) {
        VectorConstructTransactionI32Optional::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStrPairStr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStrPairStr) {
        VectorConstructTransactionStrPairStr::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionUseCounterFeature {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionUseCounterFeature) {
        VectorConstructTransactionUseCounterFeature::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionF64Pair {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionF64Pair) { VectorConstructTransactionF64Pair::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionStringPairUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringPairUsize) {
        VectorConstructTransactionStringPairUsize::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringPairByteSize {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringPairByteSize) {
        VectorConstructTransactionStringPairByteSize::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32VectorPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32VectorPair) {
        VectorConstructTransactionI32VectorPair::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringHasSubstrMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringHasSubstrMatcher) {
        VectorConstructTransactionStringHasSubstrMatcher::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionBoolTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBoolTuple) {
        VectorConstructTransactionBoolTuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI8TupleTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8TupleTuple) {
        VectorConstructTransactionI8TupleTuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStrTupleI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStrTupleI32) {
        VectorConstructTransactionStrTupleI32::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionF64Tuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionF64Tuple) {
        VectorConstructTransactionF64Tuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAny) {
        VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAny::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyTuple) {
        VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyTuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyTuple_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyTuple_2) {
        VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyTuple_2::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyTupleAllocator) {
        VectorConstructTransactionCopyableAnyTupleAllocator::destroy(this)
    }
}

impl rt::Destroy
    for VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny,
    ) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny::destroy(
            this,
        )
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeCopyableAny {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeCopyableAny,
    ) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeCopyableAny::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleCopyableAny) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleCopyableAny::destroy(this)
    }
}

impl rt::Destroy
    for VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeElementOfImplCorpusType
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeElementOfImplCorpusType,
    ) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeElementOfImplCorpusType::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleCopyableAnyTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleCopyableAnyTuple) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleCopyableAnyTuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleU8ElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleU8ElementOfImplCorpusType,
    ) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleU8ElementOfImplCorpusType::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleU8U8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleU8U8) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleU8U8::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleElementOfImplCorpusType) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleElementOfImplCorpusType::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleBool) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleBool::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeU8 {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeU8,
    ) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeU8::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorTuple) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorTuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionASTNodeTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionASTNodeTuple) {
        VectorConstructTransactionASTNodeTuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32TupleI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32TupleI32) {
        VectorConstructTransactionI32TupleI32::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32TupleI32Tuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32TupleI32Tuple) {
        VectorConstructTransactionI32TupleI32Tuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32TupleU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32TupleU8) {
        VectorConstructTransactionI32TupleU8::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32Tuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32Tuple) {
        VectorConstructTransactionI32Tuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32ArrayTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32ArrayTuple) {
        VectorConstructTransactionI32ArrayTuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyListTuple) {
        VectorConstructTransactionCopyableAnyListTuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32ListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32ListTuple) {
        VectorConstructTransactionI32ListTuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8TupleList {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8TupleList) {
        VectorConstructTransactionU8TupleList::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringTupleTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringTupleTuple) {
        VectorConstructTransactionStringTupleTuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeVariantList_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeVariantList_2) {
        VectorConstructTransactionElementOfImplCorpusTypeVariantList_2::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionList {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionList) { VectorConstructTransactionList::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionVariantVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionVariantVariant) {
        VectorConstructTransactionVariantVariant::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8TupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8TupleAllocator) {
        VectorConstructTransactionU8TupleAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTupleTupleList {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTupleTupleList) {
        VectorConstructTransactionTupleTupleList::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringTupleCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringTupleCopyableAny) {
        VectorConstructTransactionStringTupleCopyableAny::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringTupleStringBasicString {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringTupleStringBasicString) {
        VectorConstructTransactionStringTupleStringBasicString::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringTupleStringTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringTupleStringTuple) {
        VectorConstructTransactionStringTupleStringTuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyTupleTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyTupleTuple) {
        VectorConstructTransactionCopyableAnyTupleTuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyTupleTupleTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyTupleTupleTuple) {
        VectorConstructTransactionCopyableAnyTupleTupleTuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeTupleTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeTupleTuple) {
        VectorConstructTransactionElementOfImplCorpusTypeTupleTuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTupleTupleList_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTupleTupleList_2) {
        VectorConstructTransactionTupleTupleList_2::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTupleTupleVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTupleTupleVariant) {
        VectorConstructTransactionTupleTupleVariant::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI8TupleVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8TupleVariant) {
        VectorConstructTransactionI8TupleVariant::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeTupleVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeTupleVariant) {
        VectorConstructTransactionElementOfImplCorpusTypeTupleVariant::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeVariantAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeVariantAllocator) {
        VectorConstructTransactionElementOfImplCorpusTypeVariantAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionVariantListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionVariantListTuple) {
        VectorConstructTransactionVariantListTuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeVariantVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeVariantVariant) {
        VectorConstructTransactionElementOfImplCorpusTypeVariantVariant::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionFlagTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFlagTuple) {
        VectorConstructTransactionFlagTuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32VectorTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32VectorTuple) {
        VectorConstructTransactionI32VectorTuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8Tuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8Tuple) { VectorConstructTransactionU8Tuple::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionU32Tuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU32Tuple) {
        VectorConstructTransactionU32Tuple::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionMutexTestThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionMutexTestThread) {
        VectorConstructTransactionMutexTestThread::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI8Variant {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8Variant) {
        VectorConstructTransactionI8Variant::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyVariant) {
        VectorConstructTransactionCopyableAnyVariant::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyVariantList {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyVariantList) {
        VectorConstructTransactionCopyableAnyVariantList::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantElementOfImplCorpusType,
    ) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantElementOfImplCorpusType::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantI32) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantI32::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantI8U8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantI8U8) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantI8U8::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantI8U16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantI8U16) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantI8U16::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantU32) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantU32::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeVariant) {
        VectorConstructTransactionElementOfImplCorpusTypeVariant::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTupleVariantElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTupleVariantElementOfImplCorpusType) {
        VectorConstructTransactionTupleVariantElementOfImplCorpusType::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTupleVariantList {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTupleVariantList) {
        VectorConstructTransactionTupleVariantList::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeVariantVariant_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeVariantVariant_2) {
        VectorConstructTransactionElementOfImplCorpusTypeVariantVariant_2::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionFlagAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFlagAllocator) {
        VectorConstructTransactionFlagAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionLastEdgeAndCounterVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionLastEdgeAndCounterVector) {
        VectorConstructTransactionLastEdgeAndCounterVector::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionBoolVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBoolVector) {
        VectorConstructTransactionBoolVector::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionRegexpDFAEdgeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionRegexpDFAEdgeVector) {
        VectorConstructTransactionRegexpDFAEdgeVector::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32VectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32VectorAllocator) {
        VectorConstructTransactionI32VectorAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringVector) {
        VectorConstructTransactionStringVector::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionNodeMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionNodeMatcher) {
        VectorConstructTransactionNodeMatcher::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionUsizeStrongRootAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionUsizeStrongRootAllocator) {
        VectorConstructTransactionUsizeStrongRootAllocator::destroy(this)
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

impl rt::Destroy for VectorConstructTransactionStringLocal {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringLocal) {
        VectorConstructTransactionStringLocal::destroy(this)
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

impl rt::Destroy for VectorConstructTransactionObjectTracedReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionObjectTracedReference) {
        VectorConstructTransactionObjectTracedReference::destroy(this)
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

impl rt::Destroy for VectorConstructTransactionStringDirectHandleUnchecked {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringDirectHandleUnchecked) {
        VectorConstructTransactionStringDirectHandleUnchecked::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionFlagAndName {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFlagAndName) {
        VectorConstructTransactionFlagAndName::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionFixedArrayHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFixedArrayHandle) {
        VectorConstructTransactionFixedArrayHandle::destroy(this)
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

impl rt::Destroy for VectorConstructTransactionFixedArrayLocalUnchecked {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFixedArrayLocalUnchecked) {
        VectorConstructTransactionFixedArrayLocalUnchecked::destroy(this)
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

impl rt::Destroy for VectorConstructTransactionObjectTagged {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionObjectTagged) {
        VectorConstructTransactionObjectTagged::destroy(this)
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

impl rt::Destroy for VectorConstructTransactionNodeAllocator_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionNodeAllocator_3) {
        VectorConstructTransactionNodeAllocator_3::destroy(this)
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

impl vector_2<usize, StrongRootAllocatorUsize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __n: usize, __a: StrongRootAllocatorUsize) {
        (*this).__layout = __vector_layout_2::<usize, StrongRootAllocatorUsize>::new(__a);
        let mut guard = rt::room!(__exception_guard_noexceptions<VectorDestroyVectorUsizeStrongRootAllocator>);
        __make_exception_guard::<
            __exception_guard_noexceptions<VectorDestroyVectorUsizeStrongRootAllocator>,
            VectorDestroyVectorUsizeStrongRootAllocator,
        >(&raw mut guard, VectorDestroyVectorUsizeStrongRootAllocator::new(this));
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end(this, __n);
        }
        __exception_guard_noexceptions::<VectorDestroyVectorUsizeStrongRootAllocator>::__complete(&raw mut guard);
    }

    ///
    /// element access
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

impl vector<VectorBool, allocator<VectorBool>> {
    #[inline]
    pub unsafe fn with_n_and_x_bool(__n: usize, __x: *const VectorBool) -> Self {
        let mut this = Self {
            __layout: __vector_layout::<VectorBool, allocator<VectorBool>>::new(),
            _of: std::marker::PhantomData,
        };
        let mut guard = rt::room!(__exception_guard_noexceptions<VectorDestroyVectorBoolVector>);
        __make_exception_guard::<
            __exception_guard_noexceptions<VectorDestroyVectorBoolVector>,
            VectorDestroyVectorBoolVector,
        >(&raw mut guard, VectorDestroyVectorBoolVector::new(&raw mut this));
        if __n > 0 {
            Self::__vallocate(&raw mut this, __n);
            Self::__construct_at_end_with_x_bool(&raw mut this, __n, __x);
        }
        __exception_guard_noexceptions::<VectorDestroyVectorBoolVector>::__complete(&raw mut guard);
        this
    }

    ///  Copy constructs __n objects starting at __layout_.__end_ptr() from __x
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == old size() + __n
    ///  Postcondition:  [i] == __x for all i in [size() - __n, __n)
    #[inline]
    pub unsafe fn __construct_at_end_with_x_bool(this: *mut Self, __n: usize, __x: *const VectorBool) {
        rt::scoped!(VectorConstructTransactionBoolVector, tx = VectorConstructTransactionBoolVector::new(this, __n));
        let new_end = tx.__new_end;
        let mut pos = tx.__pos;
        while pos as *const VectorBool != new_end {
            allocator_traits::<allocator<VectorBool>>::construct_bool(
                *__vector_layout::<VectorBool, allocator<VectorBool>>::__alloc_mut(&raw mut (*this).__layout),
                pos,
                __x,
            );
            pos = pos.add(1);
            tx.__pos = pos;
        }
    }
}

impl vector<i8, allocator<i8>> {
    #[inline]
    pub unsafe fn with_first_first_raw_hash_set_iterator_i8(
        __first: raw_hash_set_iterator<FlatHashSetPolicy<u8>, u8>,
        __last: raw_hash_set_iterator<FlatHashSetPolicy<u8>, u8>,
    ) -> Self {
        let mut this = Self { __layout: __vector_layout::<i8, allocator<i8>>::new(), _of: std::marker::PhantomData };
        let n = distance_3::<raw_hash_set_iterator<FlatHashSetPolicy<u8>, u8>>(__first, __last) as usize;
        Self::__init_with_size_i8(&raw mut this, __first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn __init_with_size_i8(
        this: *mut Self,
        __first: raw_hash_set_iterator<FlatHashSetPolicy<u8>, u8>,
        __last: raw_hash_set_iterator<FlatHashSetPolicy<u8>, u8>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<VectorDestroyVectorI8>);
        __make_exception_guard::<__exception_guard_noexceptions<VectorDestroyVectorI8>, VectorDestroyVectorI8>(
            &raw mut guard,
            VectorDestroyVectorI8::new(this),
        );
        if __n > 0 {
            Self::__vallocate_3(this, __n);
            Self::__construct_at_end_first_i8(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<VectorDestroyVectorI8>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_i8(
        this: *mut Self,
        __first: raw_hash_set_iterator<FlatHashSetPolicy<u8>, u8>,
        __last: raw_hash_set_iterator<FlatHashSetPolicy<u8>, u8>,
        __n: usize,
    ) {
        rt::scoped!(VectorConstructTransactionI8, tx = VectorConstructTransactionI8::new(this, __n));
        tx.__pos = __uninitialized_allocator_copy_i8(
            __vector_layout::<i8, allocator<i8>>::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }
}

impl VectorU8DictionaryEntry {
    #[inline]
    pub unsafe fn with_first_first_raw_hash_set_iterator_u8_vector(
        __first: RawHashSetIteratorU8,
        __last: RawHashSetIteratorU8,
    ) -> Self {
        let mut this = Self { __layout: VectorLayoutU8DictionaryEntry::new(), _of: std::marker::PhantomData };
        let n = distance_3::<RawHashSetIteratorU8>(__first, __last) as usize;
        Self::__init_with_size_u8_dictionary_entry_raw_hash_set_iterator(&raw mut this, __first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn new_copy_u8_dictionary_entry(__x: *const Self) -> Self {
        let mut this = Self {
            __layout: VectorLayoutU8DictionaryEntry::with_a_allocator(
                allocator_traits::<AllocatorU8DictionaryEntry>::select_on_container_copy_construction(
                    *VectorLayoutU8DictionaryEntry::__alloc(&raw const (*__x).__layout),
                ),
            ),
            _of: std::marker::PhantomData,
        };
        Self::__init_with_size_u8_dictionary_entry_u8(
            &raw mut this,
            VectorLayoutU8DictionaryEntry::__begin_ptr(&raw const (*__x).__layout),
            VectorLayoutU8DictionaryEntry::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_u8_vector(
        this: *mut Self,
        __position: WrapIterU8Vector,
        __first: WrapIterU8Vector,
        __last: WrapIterU8Vector,
    ) -> WrapIterU8Vector_2 {
        Self::__insert_with_size_u8_vector(
            this,
            __position,
            __first,
            __last,
            distance_2::<WrapIterU8Vector, *const DictionaryEntry<vector<u8, allocator<u8>>>>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __init_with_size_u8_dictionary_entry_raw_hash_set_iterator(
        this: *mut Self,
        __first: RawHashSetIteratorU8,
        __last: RawHashSetIteratorU8,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<VectorDestroyVectorU8DictionaryEntry>);
        __make_exception_guard::<
            __exception_guard_noexceptions<VectorDestroyVectorU8DictionaryEntry>,
            VectorDestroyVectorU8DictionaryEntry,
        >(&raw mut guard, VectorDestroyVectorU8DictionaryEntry::new(this));
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_u8_dictionary_entry(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<VectorDestroyVectorU8DictionaryEntry>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_size_u8_dictionary_entry_u8(
        this: *mut Self,
        __first: *const DictionaryEntry<vector<u8, allocator<u8>>>,
        __last: *const DictionaryEntry<vector<u8, allocator<u8>>>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<VectorDestroyVectorU8DictionaryEntry>);
        __make_exception_guard::<
            __exception_guard_noexceptions<VectorDestroyVectorU8DictionaryEntry>,
            VectorDestroyVectorU8DictionaryEntry,
        >(&raw mut guard, VectorDestroyVectorU8DictionaryEntry::new(this));
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_8::<*const DictionaryEntry<vector<u8, allocator<u8>>>>(
                this, __first, __last, __n,
            );
        }
        __exception_guard_noexceptions::<VectorDestroyVectorU8DictionaryEntry>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_u8_dictionary_entry(
        this: *mut Self,
        __first: RawHashSetIteratorU8,
        __last: RawHashSetIteratorU8,
        __n: usize,
    ) {
        rt::scoped!(
            VectorConstructTransactionU8DictionaryEntry,
            tx = VectorConstructTransactionU8DictionaryEntry::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy_u8(
            VectorLayoutU8DictionaryEntry::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline]
    pub unsafe fn __insert_with_size_u8_vector(
        this: *mut Self,
        __position: WrapIterU8Vector,
        __first: WrapIterU8Vector,
        __last: WrapIterU8Vector,
        __n: isize,
    ) -> WrapIterU8Vector_2 {
        let mut p = VectorLayoutU8DictionaryEntry::__begin_ptr_mut(&raw mut (*this).__layout).offset(
            sub_wrap_iter_ptr_wrap_iter::<DictionaryEntry<vector<u8, allocator<u8>>>>(
                __position,
                Self::begin_mut(this),
            ),
        );
        if __n > 0 {
            if __n <= VectorLayoutU8DictionaryEntry::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end = VectorLayoutU8DictionaryEntry::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<WrapIterU8Vector>(__first, dx);
                    Self::__construct_at_end_first_8::<WrapIterU8Vector>(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__move_range(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_ptr___wrap_iter(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_ptr___wrap_iter(this, __first, __n, p);
                }
            } else {
                rt::scoped!(
                    SplitBufferU8,
                    v = SplitBufferU8::new(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, VectorLayoutU8DictionaryEntry::__begin_ptr_mut(&raw mut (*this).__layout))
                            as usize,
                        *VectorLayoutU8DictionaryEntry::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                SplitBufferU8::__construct_at_end_with_size_u8(&raw mut v, __first, __n as usize);
                p = VectorLayoutU8DictionaryEntry::__relocate_with_pivot_split_buffer_ref_3(
                    &raw mut (*this).__layout,
                    &raw mut v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector<i32, allocator<i32>> {
    #[inline]
    pub unsafe fn with_first_first_raw_hash_set_iterator_i32(
        __first: raw_hash_set_iterator<FlatHashSetPolicy<u32>, u32>,
        __last: raw_hash_set_iterator<FlatHashSetPolicy<u32>, u32>,
    ) -> Self {
        let mut this = Self { __layout: __vector_layout::<i32, allocator<i32>>::new(), _of: std::marker::PhantomData };
        let n = distance_3::<raw_hash_set_iterator<FlatHashSetPolicy<u32>, u32>>(__first, __last) as usize;
        Self::__init_with_size_i32(&raw mut this, __first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn with_first_first_sparse_bit_vector_iterator(
        __first: SparseBitVectorIterator,
        __last: SparseBitVectorIterator,
    ) -> Self {
        let mut this = Self { __layout: __vector_layout::<i32, allocator<i32>>::new(), _of: std::marker::PhantomData };
        let n = distance(__first, __last) as usize;
        Self::__init_with_size::<SparseBitVectorIterator, SparseBitVectorIterator>(&raw mut this, __first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn __init_with_size_i32(
        this: *mut Self,
        __first: raw_hash_set_iterator<FlatHashSetPolicy<u32>, u32>,
        __last: raw_hash_set_iterator<FlatHashSetPolicy<u32>, u32>,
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
        __first: raw_hash_set_iterator<FlatHashSetPolicy<u32>, u32>,
        __last: raw_hash_set_iterator<FlatHashSetPolicy<u32>, u32>,
        __n: usize,
    ) {
        rt::scoped!(
            VectorConstructTransactionI32Allocator,
            tx = VectorConstructTransactionI32Allocator::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy_i32_allocator(
            __vector_layout::<i32, allocator<i32>>::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }
}

impl VectorUseCounterFeature {
    #[inline]
    pub unsafe fn with_first_first_use_counter_feature(
        __first: *const pair<UseCounterFeature, i32>,
        __last: *const pair<UseCounterFeature, i32>,
    ) -> Self {
        let mut this = Self { __layout: VectorLayoutUseCounterFeature::new(), _of: std::marker::PhantomData };
        let n = iterator::distance::<*const pair<UseCounterFeature, i32>>(__first, __last) as usize;
        Self::__init_with_size_ptr_2(&raw mut this, __first, __last, n);
        this
    }
}

impl vector<u8, allocator<u8>> {
    #[inline]
    pub unsafe fn with_first_first_raw_hash_set_iterator_u8(
        __first: raw_hash_set_iterator<FlatHashSetPolicy<u8>, u8>,
        __last: raw_hash_set_iterator<FlatHashSetPolicy<u8>, u8>,
    ) -> Self {
        let mut this = Self { __layout: __vector_layout::<u8, allocator<u8>>::new(), _of: std::marker::PhantomData };
        let n = distance_3::<raw_hash_set_iterator<FlatHashSetPolicy<u8>, u8>>(__first, __last) as usize;
        Self::__init_with_size_6::<
            raw_hash_set_iterator<FlatHashSetPolicy<u8>, u8>,
            raw_hash_set_iterator<FlatHashSetPolicy<u8>, u8>,
        >(&raw mut this, __first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn with_first_first_i8(__first: __wrap_iter<*mut i8>, __last: __wrap_iter<*mut i8>) -> Self {
        let mut this = Self { __layout: __vector_layout::<u8, allocator<u8>>::new(), _of: std::marker::PhantomData };
        let n = distance_2::<__wrap_iter<*mut i8>, *mut i8>(__first, __last) as usize;
        Self::__init_with_size_6::<__wrap_iter<*mut i8>, *mut i8>(&raw mut this, __first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn insert_copy_u8(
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
        let p = __vector_layout::<u8, allocator<u8>>::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<u8>(__first, Self::begin_mut(this)));
        if !eq_wrap_iter_wrap_iter::<u8>(__first, __last) {
            Self::__destruct_at_end(
                this,
                move__4::<u8>(
                    p.offset(sub_wrap_iter::<u8>(__last, __first)),
                    __vector_layout::<u8, allocator<u8>>::__end_ptr_mut(&raw mut (*this).__layout),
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
        let mut p = __vector_layout::<u8, allocator<u8>>::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<u8>(__position, Self::begin_mut(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout::<u8, allocator<u8>>::__end_ptr_mut(&raw mut (*this).__layout);
            if p == end {
                Self::__emplace_back_assume_capacity_2(this, __args);
            } else {
                rt::local!(
                    tmp = __temp_value::<u8>::construct(
                        __vector_layout::<u8, allocator<u8>>::__alloc_mut(&raw mut (*this).__layout),
                        *__args
                    )
                );
                Self::__move_range_2(this, p, end, p.add(1));
                *p = *__temp_value::<u8>::get(tmp);
            }
        } else {
            rt::scoped!(
                __split_buffer<u8>,
                v = __split_buffer::<u8>::new_usize_2(
                    Self::__recommend(this, Self::size(this).wrapping_add(1)),
                    rt::ptr_diff(p, __vector_layout::<u8, allocator<u8>>::__begin_ptr_mut(&raw mut (*this).__layout))
                        as usize,
                    *__vector_layout::<u8, allocator<u8>>::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __split_buffer::<u8>::emplace_back_u8(&raw mut v, __args);
            p = __vector_layout::<u8, allocator<u8>>::__relocate_with_pivot_split_buffer_ref(
                &raw mut (*this).__layout,
                &raw mut v,
                p,
            );
        }
        Self::__make_iter(this, p)
    }
}

impl vector<TestCaseData, allocator<TestCaseData>> {
    #[inline]
    pub unsafe fn with_first_first_test_case_data(__first: *const TestCaseData, __last: *const TestCaseData) -> Self {
        let mut this = Self {
            __layout: __vector_layout::<TestCaseData, allocator<TestCaseData>>::new(),
            _of: std::marker::PhantomData,
        };
        let n = iterator::distance::<*const TestCaseData>(__first, __last) as usize;
        Self::__init_with_size_ptr_3(&raw mut this, __first, __last, n);
        this
    }
}

impl vector<Value, allocator<Value>> {
    #[inline]
    pub unsafe fn destroy_value(this: *mut Self) {
        VectorDestroyVectorValueAllocator::call_value(&mut VectorDestroyVectorValueAllocator::new(this));
    }

    #[inline]
    pub unsafe fn new_copy_value(__x: *const Self) -> Self {
        let mut this = Self {
            __layout: __vector_layout::<Value, allocator<Value>>::with_a_allocator(
                allocator_traits::<allocator<Value>>::select_on_container_copy_construction(*__vector_layout::<
                    Value,
                    allocator<Value>,
                >::__alloc(
                    &raw const (*__x).__layout,
                )),
            ),
            _of: std::marker::PhantomData,
        };
        Self::__init_with_size_value(
            &raw mut this,
            __vector_layout::<Value, allocator<Value>>::__begin_ptr(&raw const (*__x).__layout),
            __vector_layout::<Value, allocator<Value>>::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[inline]
    pub unsafe fn from_initializer_list_value(__il: initializer_list<Value>) -> Self {
        let mut this =
            Self { __layout: __vector_layout::<Value, allocator<Value>>::new(), _of: std::marker::PhantomData };
        Self::__init_with_size_value(&raw mut this, __il.begin(), __il.end(), __il.size());
        this
    }

    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_value(this: *mut Self, __args: *mut Value) {
        rt::scoped!(
            VectorConstructTransactionValueAllocator,
            tx = VectorConstructTransactionValueAllocator::new(this, 1)
        );
        allocator_traits::<allocator<Value>>::construct_value_move(
            *__vector_layout::<Value, allocator<Value>>::__alloc_mut(&raw mut (*this).__layout),
            tx.__pos,
            __args,
        );
        tx.__pos = tx.__pos.add(1);
    }

    #[inline]
    pub unsafe fn insert_value(
        this: *mut Self,
        __position: __wrap_iter<*const Value>,
        __x: *mut Value,
    ) -> __wrap_iter<*mut Value> {
        Self::emplace_value(this, __position, __x)
    }

    #[inline]
    pub unsafe fn clear_value(this: *mut Self) {
        Self::__base_destruct_at_end_value(
            this,
            __vector_layout::<Value, allocator<Value>>::__begin_ptr_mut(&raw mut (*this).__layout),
        );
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
        let mut soon_to_be_end = __vector_layout::<Value, allocator<Value>>::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<Value>>::destroy_value(
                *__vector_layout::<Value, allocator<Value>>::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        __vector_layout::<Value, allocator<Value>>::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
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
            __vector_layout::<Value, allocator<Value>>::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline]
    pub unsafe fn __move_range_value(this: *mut Self, __from_s: *mut Value, __from_e: *mut Value, __to: *mut Value) {
        let old_last = __vector_layout::<Value, allocator<Value>>::__end_ptr_mut(&raw mut (*this).__layout);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            rt::scoped!(
                VectorConstructTransactionValueAllocator,
                tx = VectorConstructTransactionValueAllocator::new(this, rt::ptr_diff(__from_e, i) as usize)
            );
            let mut pos = tx.__pos;
            while i < __from_e {
                allocator_traits::<allocator<Value>>::construct_value_move(
                    *__vector_layout::<Value, allocator<Value>>::__alloc_mut(&raw mut (*this).__layout),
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
        let mut p = __vector_layout::<Value, allocator<Value>>::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<Value>(__position, Self::begin_mut(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout::<Value, allocator<Value>>::__end_ptr_mut(&raw mut (*this).__layout);
            if p == end {
                Self::__emplace_back_assume_capacity_value(this, __args);
            } else {
                rt::object!(
                    tmp = __temp_value::<Value>::construct_value(
                        __vector_layout::<Value, allocator<Value>>::__alloc_mut(&raw mut (*this).__layout),
                        __args
                    )
                );
                Self::__move_range_value(this, p, end, p.add(1));
                assign_move_value(p, __temp_value::<Value>::get(tmp));
            }
        } else {
            rt::scoped!(
                __split_buffer<Value>,
                v = __split_buffer::<Value>::new(
                    Self::__recommend(this, Self::size(this).wrapping_add(1)),
                    rt::ptr_diff(
                        p,
                        __vector_layout::<Value, allocator<Value>>::__begin_ptr_mut(&raw mut (*this).__layout)
                    ) as usize,
                    *__vector_layout::<Value, allocator<Value>>::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __split_buffer::<Value>::emplace_back_value(&raw mut v, __args);
            p = __vector_layout::<Value, allocator<Value>>::__relocate_with_pivot_value(
                &raw mut (*this).__layout,
                &raw mut v,
                p,
            );
        }
        Self::__make_iter(this, p)
    }
}

impl vector_2<i32, ZoneIntAllocator> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        VectorDestroyVectorZoneIntAllocator::call_i32(&mut VectorDestroyVectorZoneIntAllocator::new(this));
    }
}

impl vector<MapI32I32Allocator, allocator<MapI32I32Allocator>> {
    #[inline]
    pub unsafe fn destroy_i32_map(this: *mut Self) {
        VectorDestroyVectorI32Map::call_i32_map(&mut VectorDestroyVectorI32Map::new(this));
    }

    #[inline]
    pub unsafe fn clear_i32_map(this: *mut Self) {
        Self::__base_destruct_at_end::<TreeNodeI32I32ValueType>(
            this,
            __vector_layout::<MapI32I32Allocator, allocator<MapI32I32Allocator>>::__begin_ptr_mut(
                &raw mut (*this).__layout,
            ),
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i32_map(this: *mut Self) -> *mut MapI32I32Allocator {
        rt::scoped!(
            __split_buffer<MapI32I32Allocator>,
            v = __split_buffer::<MapI32I32Allocator>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<MapI32I32Allocator, allocator<MapI32I32Allocator>>::__alloc_mut(
                    &raw mut (*this).__layout
                )
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __split_buffer_size_layout::<__split_buffer<MapI32I32Allocator>, MapI32I32Allocator>::end(&raw mut v.base);
        allocator_traits::<allocator<MapI32I32Allocator>>::construct_allocator_3(
            *__vector_layout::<MapI32I32Allocator, allocator<MapI32I32Allocator>>::__alloc_mut(
                &raw mut (*this).__layout,
            ),
            end,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<MapI32I32Allocator>, MapI32I32Allocator>::__set_sentinel(
            &raw mut v.base,
            end,
        );
        __vector_layout::<MapI32I32Allocator, allocator<MapI32I32Allocator>>::__relocate_i32(
            &raw mut (*this).__layout,
            &raw mut v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i32_map(this: *mut Self) -> *mut MapI32I32Allocator {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<MapI32I32Allocator>>::construct_allocator_3(
                *__vector_layout::<MapI32I32Allocator, allocator<MapI32I32Allocator>>::__alloc_mut(
                    &raw mut (*this).__layout,
                ),
                __vector_layout::<MapI32I32Allocator, allocator<MapI32I32Allocator>>::__end_ptr_mut(
                    &raw mut (*this).__layout,
                ),
            );
            __vector_layout::<MapI32I32Allocator, allocator<MapI32I32Allocator>>::__change_size(
                &raw mut (*this).__layout,
                1,
            );
        } else {
            Self::__emplace_back_slow_path_i32_map(this);
        }
        __vector_layout::<MapI32I32Allocator, allocator<MapI32I32Allocator>>::__end_ptr_mut(&raw mut (*this).__layout)
            .sub(1)
    }
}

impl vector<MapValueString, allocator<MapValueString>> {
    #[inline]
    pub unsafe fn destroy_string_map(this: *mut Self) {
        VectorDestroyVectorStringMap::call_string_map(&mut VectorDestroyVectorStringMap::new(this));
    }

    #[inline]
    pub unsafe fn clear_string_map(this: *mut Self) {
        Self::__base_destruct_at_end_string_map(
            this,
            __vector_layout::<MapValueString, allocator<MapValueString>>::__begin_ptr_mut(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_string_map(this: *mut Self, __new_last: *mut MapValueString) {
        let mut soon_to_be_end =
            __vector_layout::<MapValueString, allocator<MapValueString>>::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<MapValueString>>::destroy_string_map(
                *__vector_layout::<MapValueString, allocator<MapValueString>>::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        __vector_layout::<MapValueString, allocator<MapValueString>>::__set_bound_using_pointer(
            &raw mut (*this).__layout,
            __new_last,
        );
    }
}

impl vector<PairU8SpanTestObject, allocator<PairU8SpanTestObject>> {
    #[inline]
    pub unsafe fn destroy_u8_span(this: *mut Self) {
        VectorDestroyVectorU8PairTestObject::call_u8_span(&mut VectorDestroyVectorU8PairTestObject::new(this));
    }

    #[inline]
    pub unsafe fn clear_u8_span(this: *mut Self) {
        Self::__base_destruct_at_end_u8_span(
            this,
            __vector_layout::<PairU8SpanTestObject, allocator<PairU8SpanTestObject>>::__begin_ptr_mut(
                &raw mut (*this).__layout,
            ),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_u8_span(this: *mut Self, __new_last: *mut PairU8SpanTestObject) {
        let mut soon_to_be_end =
            __vector_layout::<PairU8SpanTestObject, allocator<PairU8SpanTestObject>>::__end_ptr_mut(
                &raw mut (*this).__layout,
            );
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<PairU8SpanTestObject>>::destroy_pair_3::<span<u8, *const u8>, TestObject>(
                *__vector_layout::<PairU8SpanTestObject, allocator<PairU8SpanTestObject>>::__alloc_mut(
                    &raw mut (*this).__layout,
                ),
                soon_to_be_end,
            );
        }
        __vector_layout::<PairU8SpanTestObject, allocator<PairU8SpanTestObject>>::__set_bound_using_pointer(
            &raw mut (*this).__layout,
            __new_last,
        );
    }
}

impl VectorStringPairValue {
    #[inline]
    pub unsafe fn destroy_string_pair(this: *mut Self) {
        VectorDestroyVectorStringPairPairValue::call_string_pair(&mut VectorDestroyVectorStringPairPairValue::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn clear_string_pair(this: *mut Self) {
        Self::__base_destruct_at_end_string_pair(
            this,
            VectorLayoutStringPairValue::__begin_ptr_mut(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_string_pair(this: *mut Self, __new_last: *mut pair<string, Value>) {
        let mut soon_to_be_end = VectorLayoutStringPairValue::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<pair<string, Value>>>::destroy_string_pair_ptr_2(
                *VectorLayoutStringPairValue::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutStringPairValue::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }
}

impl vector<SetI32Allocator, allocator<SetI32Allocator>> {
    #[inline]
    pub unsafe fn destroy_i32_set(this: *mut Self) {
        VectorDestroyVectorI32SetAllocator::call_i32_set(&mut VectorDestroyVectorI32SetAllocator::new(this));
    }

    #[inline]
    pub unsafe fn clear_i32_set(this: *mut Self) {
        Self::__base_destruct_at_end::<()>(
            this,
            __vector_layout::<SetI32Allocator, allocator<SetI32Allocator>>::__begin_ptr_mut(&raw mut (*this).__layout),
        );
    }
}

impl VectorCopyableAnyTuple {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        VectorDestroyVectorCopyableAnyTupleAllocatorCopyableAny::call_copyable_any(
            &mut VectorDestroyVectorCopyableAnyTupleAllocatorCopyableAny::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_copyable_any(
        this: *mut Self,
        __x: *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
    ) {
        Self::emplace_back_copyable_any(this, __x);
    }

    #[inline]
    pub unsafe fn clear_copyable_any(this: *mut Self) {
        Self::__base_destruct_at_end_copyable_any(
            this,
            VectorLayoutCopyableAnyTuple::__begin_ptr_mut(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_copyable_any(
        this: *mut Self,
        __new_last: *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
    ) {
        let mut soon_to_be_end = VectorLayoutCopyableAnyTuple::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<AllocatorCopyableAnyTuple>::destroy_copyable_any(
                *VectorLayoutCopyableAnyTuple::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutCopyableAnyTuple::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline]
    pub unsafe fn reserve_copyable_any_allocator(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::scoped!(
                SplitBufferCopyableAnyTuple,
                v = SplitBufferCopyableAnyTuple::new(
                    __n,
                    Self::size(this),
                    *VectorLayoutCopyableAnyTuple::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            VectorLayoutCopyableAnyTuple::__relocate_copyable_any(&raw mut (*this).__layout, &raw mut v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_copyable_any(
        this: *mut Self,
        __args: *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
    ) -> *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny> {
        rt::scoped!(
            SplitBufferCopyableAnyTuple,
            v = SplitBufferCopyableAnyTuple::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutCopyableAnyTuple::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutCopyableAnyTupleAllocator::end(&raw mut v.base);
        allocator_traits::<AllocatorCopyableAnyTuple>::construct::<
            tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
            *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
            (),
            false,
            (),
            (),
            false,
        >(*VectorLayoutCopyableAnyTuple::__alloc_mut(&raw mut (*this).__layout), end, __args);
        end = end.add(1);
        SplitBufferSizeLayoutCopyableAnyTupleAllocator::__set_sentinel(&raw mut v.base, end);
        VectorLayoutCopyableAnyTuple::__relocate_copyable_any(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_copyable_any(
        this: *mut Self,
        __args: *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
    ) -> *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<AllocatorCopyableAnyTuple>::construct::<
                tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                (),
                false,
                (),
                (),
                false,
            >(
                *VectorLayoutCopyableAnyTuple::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutCopyableAnyTuple::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutCopyableAnyTuple::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_copyable_any(this, __args);
        }
        VectorLayoutCopyableAnyTuple::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorElementOfImplCorpusTypeTupleCopyableAny {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny::call_element_of_impl_corpus_type(&mut VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny::new(this));
    }

    #[inline]
    pub unsafe fn new_copy_element_of_impl_corpus_type(__x: *const Self) -> Self {
        let mut this = Self {
            __layout: VectorLayoutElementOfImplCorpusTypeTupleCopyableAny::with_a_allocator(
                AllocatorTraitsElementOfImplCorpusTypeTupleCopyableAny::select_on_container_copy_construction(
                    *VectorLayoutElementOfImplCorpusTypeTupleCopyableAny::__alloc(&raw const (*__x).__layout),
                ),
            ),
            _of: std::marker::PhantomData,
        };
        Self::__init_with_size_element_of_impl_corpus_type(
            &raw mut this,
            VectorLayoutElementOfImplCorpusTypeTupleCopyableAny::__begin_ptr(&raw const (*__x).__layout),
            VectorLayoutElementOfImplCorpusTypeTupleCopyableAny::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[inline]
    pub unsafe fn push_back_element_of_impl_corpus_type(
        this: *mut Self,
        __x: *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    ) {
        Self::emplace_back_element_of_impl_corpus_type(this, __x);
    }

    #[inline]
    pub unsafe fn clear_element_of_impl_corpus_type(this: *mut Self) {
        Self::__base_destruct_at_end_element_of_impl_corpus_type(
            this,
            VectorLayoutElementOfImplCorpusTypeTupleCopyableAny::__begin_ptr_mut(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_element_of_impl_corpus_type(
        this: *mut Self,
        __first: *const tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
        __last: *const tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
        __n: usize,
    ) {
        let mut guard = rt::room!(
            __exception_guard_noexceptions<
                VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny,
            >
        );
        __make_exception_guard::<
            __exception_guard_noexceptions<
                VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny,
            >,
            VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny,
        >(
            &raw mut guard,
            VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_element_of_impl_corpus_type(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<
            VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny,
        >::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_element_of_impl_corpus_type(
        this: *mut Self,
        __new_last: *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    ) {
        let mut soon_to_be_end =
            VectorLayoutElementOfImplCorpusTypeTupleCopyableAny::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            AllocatorTraitsElementOfImplCorpusTypeTupleCopyableAny::destroy_element_of_impl_corpus_type(
                *VectorLayoutElementOfImplCorpusTypeTupleCopyableAny::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutElementOfImplCorpusTypeTupleCopyableAny::__set_bound_using_pointer(
            &raw mut (*this).__layout,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_element_of_impl_corpus_type(
        this: *mut Self,
        __first: *const tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
        __last: *const tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
        __n: usize,
    ) {
        rt::scoped!(VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny, tx = VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny::new(this, __n));
        tx.__pos = __uninitialized_allocator_copy_element_of_impl_corpus_type(
            VectorLayoutElementOfImplCorpusTypeTupleCopyableAny::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline]
    pub unsafe fn reserve_element_of_impl_corpus_type(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::scoped!(
                __split_buffer<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>,
                v = __split_buffer::<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>::new(
                    __n,
                    Self::size(this),
                    *VectorLayoutElementOfImplCorpusTypeTupleCopyableAny::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            VectorLayoutElementOfImplCorpusTypeTupleCopyableAny::__relocate_element_of_impl_corpus_type(
                &raw mut (*this).__layout,
                &raw mut v,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_element_of_impl_corpus_type(
        this: *mut Self,
        __args: *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    ) -> *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny> {
        rt::scoped!(
            __split_buffer<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>,
            v = __split_buffer::<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutElementOfImplCorpusTypeTupleCopyableAny::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny::end(
                &raw mut v.base,
            );
        AllocatorTraitsElementOfImplCorpusTypeTupleCopyableAny::construct::<
            tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
            *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
            (),
            false,
            (),
            (),
            false,
        >(
            *VectorLayoutElementOfImplCorpusTypeTupleCopyableAny::__alloc_mut(&raw mut (*this).__layout), end, __args
        );
        end = end.add(1);
        SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny::__set_sentinel(&raw mut v.base, end);
        VectorLayoutElementOfImplCorpusTypeTupleCopyableAny::__relocate_element_of_impl_corpus_type(
            &raw mut (*this).__layout,
            &raw mut v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_element_of_impl_corpus_type(
        this: *mut Self,
        __args: *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    ) -> *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny> {
        if Self::size(this) != Self::capacity(this) {
            AllocatorTraitsElementOfImplCorpusTypeTupleCopyableAny::construct::<
                tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
                *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
                (),
                false,
                (),
                (),
                false,
            >(
                *VectorLayoutElementOfImplCorpusTypeTupleCopyableAny::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutElementOfImplCorpusTypeTupleCopyableAny::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutElementOfImplCorpusTypeTupleCopyableAny::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_element_of_impl_corpus_type(this, __args);
        }
        VectorLayoutElementOfImplCorpusTypeTupleCopyableAny::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorElementOfImplCorpusTypeTupleCopyableAny_2 {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleCopyableAny::call_element_of_impl_corpus_type(
            &mut VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleCopyableAny::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_element_of_impl_corpus_type(
        this: *mut Self,
        __x: *mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    ) {
        Self::emplace_back_element_of_impl_corpus_type(this, __x);
    }

    #[inline]
    pub unsafe fn clear_element_of_impl_corpus_type(this: *mut Self) {
        Self::__base_destruct_at_end_element_of_impl_corpus_type(
            this,
            VectorLayoutElementOfImplCorpusTypeTupleCopyableAny_2::__begin_ptr_mut(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_element_of_impl_corpus_type(
        this: *mut Self,
        __new_last: *mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    ) {
        let mut soon_to_be_end =
            VectorLayoutElementOfImplCorpusTypeTupleCopyableAny_2::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<AllocatorElementOfImplCorpusTypeTupleCopyableAny>::destroy_element_of_impl_corpus_type(
                *VectorLayoutElementOfImplCorpusTypeTupleCopyableAny_2::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutElementOfImplCorpusTypeTupleCopyableAny_2::__set_bound_using_pointer(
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
            rt::scoped!(
                SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny,
                v = SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny::new(
                    __n,
                    Self::size(this),
                    *VectorLayoutElementOfImplCorpusTypeTupleCopyableAny_2::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            VectorLayoutElementOfImplCorpusTypeTupleCopyableAny_2::__relocate_element_of_impl_corpus_type(
                &raw mut (*this).__layout,
                &raw mut v,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_element_of_impl_corpus_type(
        this: *mut Self,
        __args: *mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    ) -> *mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny> {
        rt::scoped!(
            SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny,
            v = SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutElementOfImplCorpusTypeTupleCopyableAny_2::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleCopyableAny::end(&raw mut v.base);
        allocator_traits::<AllocatorElementOfImplCorpusTypeTupleCopyableAny>::construct::<
            tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
            *mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
            (),
            false,
            (),
            (),
            false,
        >(
            *VectorLayoutElementOfImplCorpusTypeTupleCopyableAny_2::__alloc_mut(&raw mut (*this).__layout), end, __args
        );
        end = end.add(1);
        SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleCopyableAny::__set_sentinel(&raw mut v.base, end);
        VectorLayoutElementOfImplCorpusTypeTupleCopyableAny_2::__relocate_element_of_impl_corpus_type(
            &raw mut (*this).__layout,
            &raw mut v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_element_of_impl_corpus_type(
        this: *mut Self,
        __args: *mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    ) -> *mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<AllocatorElementOfImplCorpusTypeTupleCopyableAny>::construct::<
                tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
                *mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
                (),
                false,
                (),
                (),
                false,
            >(
                *VectorLayoutElementOfImplCorpusTypeTupleCopyableAny_2::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutElementOfImplCorpusTypeTupleCopyableAny_2::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutElementOfImplCorpusTypeTupleCopyableAny_2::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_element_of_impl_corpus_type(this, __args);
        }
        VectorLayoutElementOfImplCorpusTypeTupleCopyableAny_2::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl
    vector<
        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
    >
{
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleBool::call_element_of_impl_corpus_type(
            &mut VectorDestroyVectorElementOfImplCorpusTypeAllocatorTupleBool::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_element_of_impl_corpus_type(
        this: *mut Self,
        __x: *mut TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    ) {
        Self::emplace_back_element_of_impl_corpus_type(this, __x);
    }

    #[inline]
    pub unsafe fn clear_element_of_impl_corpus_type(this: *mut Self) {
        Self::__base_destruct_at_end_element_of_impl_corpus_type(
            this,
            __vector_layout::<
                TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
            >::__begin_ptr_mut(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_element_of_impl_corpus_type(
        this: *mut Self,
        __new_last: *mut TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    ) {
        let mut soon_to_be_end = __vector_layout::<
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
        >::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>>::destroy_element_of_impl_corpus_type(*__vector_layout::<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny, allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>>::__alloc_mut(&raw mut (*this).__layout), soon_to_be_end);
        }
        __vector_layout::<
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
        >::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline]
    pub unsafe fn reserve_element_of_impl_corpus_type(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::scoped!(
                __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
                v = __split_buffer::<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>::new(
                    __n,
                    Self::size(this),
                    *__vector_layout::<
                        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                        allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
                    >::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __vector_layout::<
                TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
            >::__relocate_element_of_impl_corpus_type(&raw mut (*this).__layout, &raw mut v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_element_of_impl_corpus_type(
        this: *mut Self,
        __args: *mut TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    ) -> *mut TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny {
        rt::scoped!(
            __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
            v = __split_buffer::<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<
                    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                    allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
                >::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<
            __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        >::end(&raw mut v.base);
        allocator_traits::<allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>>::construct::<
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            *mut TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            (),
            false,
            (),
            (),
            false,
        >(
            *__vector_layout::<
                TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
            >::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<
            __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        >::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
        >::__relocate_element_of_impl_corpus_type(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_element_of_impl_corpus_type(
        this: *mut Self,
        __args: *mut TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    ) -> *mut TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>>::construct::<
                TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                *mut TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                (),
                false,
                (),
                (),
                false,
            >(
                *__vector_layout::<
                    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                    allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
                >::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::<
                    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                    allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
                >::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::<
                TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
            >::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_element_of_impl_corpus_type(this, __args);
        }
        __vector_layout::<
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
        >::__end_ptr_mut(&raw mut (*this).__layout)
        .sub(1)
    }
}

impl vector<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>> {
    #[inline]
    pub unsafe fn destroy_i32_tuple(this: *mut Self) {
        VectorDestroyVectorI32TupleI32Tuple::call_i32_tuple(&mut VectorDestroyVectorI32TupleI32Tuple::new(this));
    }

    #[inline]
    pub unsafe fn clear_i32_tuple(this: *mut Self) {
        Self::__base_destruct_at_end_i32(
            this,
            __vector_layout::<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>::__begin_ptr_mut(
                &raw mut (*this).__layout,
            ),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_i32(this: *mut Self, __new_last: *mut TupleI32I32U8Allocator) {
        let mut soon_to_be_end =
            __vector_layout::<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>::__end_ptr_mut(
                &raw mut (*this).__layout,
            );
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<TupleI32I32U8Allocator>>::destroy_i32_tuple(
                *__vector_layout::<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>::__alloc_mut(
                    &raw mut (*this).__layout,
                ),
                soon_to_be_end,
            );
        }
        __vector_layout::<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>::__set_bound_using_pointer(
            &raw mut (*this).__layout,
            __new_last,
        );
    }
}

impl vector<TupleI32I32U8, allocator<TupleI32I32U8>> {
    #[inline]
    pub unsafe fn destroy_i32_tuple(this: *mut Self) {
        VectorDestroyVectorI32TupleU8::call_i32_tuple(&mut VectorDestroyVectorI32TupleU8::new(this));
    }

    #[inline]
    pub unsafe fn new_copy_i32(__x: *const Self) -> Self {
        let mut this = Self {
            __layout: __vector_layout::<TupleI32I32U8, allocator<TupleI32I32U8>>::with_a_allocator(
                allocator_traits::<allocator<TupleI32I32U8>>::select_on_container_copy_construction(
                    *__vector_layout::<TupleI32I32U8, allocator<TupleI32I32U8>>::__alloc(&raw const (*__x).__layout),
                ),
            ),
            _of: std::marker::PhantomData,
        };
        Self::__init_with_size_i32_tuple(
            &raw mut this,
            __vector_layout::<TupleI32I32U8, allocator<TupleI32I32U8>>::__begin_ptr(&raw const (*__x).__layout),
            __vector_layout::<TupleI32I32U8, allocator<TupleI32I32U8>>::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[inline]
    pub unsafe fn clear_i32_tuple(this: *mut Self) {
        Self::__base_destruct_at_end_i32(
            this,
            __vector_layout::<TupleI32I32U8, allocator<TupleI32I32U8>>::__begin_ptr_mut(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_i32_tuple(
        this: *mut Self,
        __first: *const TupleI32I32U8,
        __last: *const TupleI32I32U8,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<VectorDestroyVectorI32TupleU8>);
        __make_exception_guard::<
            __exception_guard_noexceptions<VectorDestroyVectorI32TupleU8>,
            VectorDestroyVectorI32TupleU8,
        >(&raw mut guard, VectorDestroyVectorI32TupleU8::new(this));
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_i32_tuple(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<VectorDestroyVectorI32TupleU8>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_i32(this: *mut Self, __new_last: *mut TupleI32I32U8) {
        let mut soon_to_be_end =
            __vector_layout::<TupleI32I32U8, allocator<TupleI32I32U8>>::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<TupleI32I32U8>>::destroy_i32_tuple(
                *__vector_layout::<TupleI32I32U8, allocator<TupleI32I32U8>>::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        __vector_layout::<TupleI32I32U8, allocator<TupleI32I32U8>>::__set_bound_using_pointer(
            &raw mut (*this).__layout,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_i32_tuple(
        this: *mut Self,
        __first: *const TupleI32I32U8,
        __last: *const TupleI32I32U8,
        __n: usize,
    ) {
        rt::scoped!(VectorConstructTransactionI32TupleU8, tx = VectorConstructTransactionI32TupleU8::new(this, __n));
        tx.__pos = __uninitialized_allocator_copy_i32_tuple(
            __vector_layout::<TupleI32I32U8, allocator<TupleI32I32U8>>::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }
}

impl vector<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>> {
    #[inline]
    pub unsafe fn destroy_u8_tuple(this: *mut Self) {
        VectorDestroyVectorU8TupleList::call_u8_tuple(&mut VectorDestroyVectorU8TupleList::new(this));
    }

    #[inline]
    pub unsafe fn push_back_u8(this: *mut Self, __x: *mut TupleU8ListTupleU8) { Self::emplace_back_u8(this, __x); }

    #[inline]
    pub unsafe fn clear_u8_tuple(this: *mut Self) {
        Self::__base_destruct_at_end_u8_tuple(
            this,
            __vector_layout::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::__begin_ptr_mut(
                &raw mut (*this).__layout,
            ),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_u8_tuple(this: *mut Self, __new_last: *mut TupleU8ListTupleU8) {
        let mut soon_to_be_end = __vector_layout::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::__end_ptr_mut(
            &raw mut (*this).__layout,
        );
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<TupleU8ListTupleU8>>::destroy_u8(
                *__vector_layout::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::__alloc_mut(
                    &raw mut (*this).__layout,
                ),
                soon_to_be_end,
            );
        }
        __vector_layout::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::__set_bound_using_pointer(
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
            rt::scoped!(
                __split_buffer<TupleU8ListTupleU8>,
                v = __split_buffer::<TupleU8ListTupleU8>::new(
                    __n,
                    Self::size(this),
                    *__vector_layout::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::__alloc_mut(
                        &raw mut (*this).__layout
                    )
                )
            );
            __vector_layout::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::__relocate_u8(
                &raw mut (*this).__layout,
                &raw mut v,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_u8(
        this: *mut Self,
        __args: *mut TupleU8ListTupleU8,
    ) -> *mut TupleU8ListTupleU8 {
        rt::scoped!(
            __split_buffer<TupleU8ListTupleU8>,
            v = __split_buffer::<TupleU8ListTupleU8>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::__alloc_mut(
                    &raw mut (*this).__layout
                )
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __split_buffer_size_layout::<__split_buffer<TupleU8ListTupleU8>, TupleU8ListTupleU8>::end(&raw mut v.base);
        allocator_traits::<allocator<TupleU8ListTupleU8>>::construct_ref_5::<
            allocator<TupleU8ListTupleU8>,
            TupleU8ListTupleU8,
            *mut TupleU8ListTupleU8,
            0,
        >(
            *__vector_layout::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::__alloc_mut(
                &raw mut (*this).__layout,
            ),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<TupleU8ListTupleU8>, TupleU8ListTupleU8>::__set_sentinel(
            &raw mut v.base,
            end,
        );
        __vector_layout::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::__relocate_u8(
            &raw mut (*this).__layout,
            &raw mut v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_u8(this: *mut Self, __args: *mut TupleU8ListTupleU8) -> *mut TupleU8ListTupleU8 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<TupleU8ListTupleU8>>::construct_ref_5::<
                allocator<TupleU8ListTupleU8>,
                TupleU8ListTupleU8,
                *mut TupleU8ListTupleU8,
                0,
            >(
                *__vector_layout::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::__alloc_mut(
                    &raw mut (*this).__layout,
                ),
                __vector_layout::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::__end_ptr_mut(
                    &raw mut (*this).__layout,
                ),
                __args,
            );
            __vector_layout::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::__change_size(
                &raw mut (*this).__layout,
                1,
            );
        } else {
            Self::__emplace_back_slow_path_u8(this, __args);
        }
        __vector_layout::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::__end_ptr_mut(&raw mut (*this).__layout)
            .sub(1)
    }
}

impl VectorTupleVariant {
    #[inline]
    pub unsafe fn destroy_tuple_variant(this: *mut Self) {
        VectorDestroyVectorVariantVariant::call_tuple_variant(&mut VectorDestroyVectorVariantVariant::new(this));
    }

    #[inline]
    pub unsafe fn push_back_tuple_variant(
        this: *mut Self,
        __x: *mut TupleList<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >,
    ) {
        Self::emplace_back_tuple_variant(this, __x);
    }

    #[inline]
    pub unsafe fn clear_tuple_variant(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_variant(
            this,
            VectorLayoutTupleVariant::__begin_ptr_mut(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_variant(
        this: *mut Self,
        __new_last: *mut TupleList<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >,
    ) {
        let mut soon_to_be_end = VectorLayoutTupleVariant::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<AllocatorTuple>::destroy_tuple(
                *VectorLayoutTupleVariant::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutTupleVariant::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline]
    pub unsafe fn reserve_variant_variant(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::scoped!(
                SplitBufferVariant,
                v = SplitBufferVariant::new(
                    __n,
                    Self::size(this),
                    *VectorLayoutTupleVariant::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            VectorLayoutTupleVariant::__relocate_tuple_variant(&raw mut (*this).__layout, &raw mut v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_tuple_variant(
        this: *mut Self,
        __args: *mut TupleList<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >,
    ) -> *mut TupleList<
        list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    > {
        rt::scoped!(
            SplitBufferVariant,
            v = SplitBufferVariant::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutTupleVariant::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutVariantVariant::end(&raw mut v.base);
        allocator_traits::<AllocatorTuple>::construct_ref_5::<
            AllocatorTuple,
            TupleList<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >,
            *mut TupleList<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >,
            0,
        >(*VectorLayoutTupleVariant::__alloc_mut(&raw mut (*this).__layout), end, __args);
        end = end.add(1);
        SplitBufferSizeLayoutVariantVariant::__set_sentinel(&raw mut v.base, end);
        VectorLayoutTupleVariant::__relocate_tuple_variant(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_tuple_variant(
        this: *mut Self,
        __args: *mut TupleList<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >,
    ) -> *mut TupleList<
        list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    > {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<AllocatorTuple>::construct_ref_5::<
                AllocatorTuple,
                TupleList<
                    list<
                        TupleElementOfImplCorpusTypeVariantVariant,
                        allocator<TupleElementOfImplCorpusTypeVariantVariant>,
                    >,
                >,
                *mut TupleList<
                    list<
                        TupleElementOfImplCorpusTypeVariantVariant,
                        allocator<TupleElementOfImplCorpusTypeVariantVariant>,
                    >,
                >,
                0,
            >(
                *VectorLayoutTupleVariant::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutTupleVariant::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutTupleVariant::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_tuple_variant(this, __args);
        }
        VectorLayoutTupleVariant::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>> {
    #[inline]
    pub unsafe fn destroy_copyable_any_tuple(this: *mut Self) {
        VectorDestroyVectorCopyableAnyTupleTuple::call_copyable_any_tuple(
            &mut VectorDestroyVectorCopyableAnyTupleTuple::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_copyable_any_tuple(this: *mut Self, __x: *mut TupleCopyableAnyTupleCopyableAny) {
        Self::emplace_back_copyable_any_tuple(this, __x);
    }

    #[inline]
    pub unsafe fn clear_copyable_any_tuple(this: *mut Self) {
        Self::__base_destruct_at_end_copyable_any_tuple(this, __vector_layout::<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>>::__begin_ptr_mut(&raw mut (*this).__layout));
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_copyable_any_tuple(
        this: *mut Self,
        __new_last: *mut TupleCopyableAnyTupleCopyableAny,
    ) {
        let mut soon_to_be_end = __vector_layout::<
            TupleCopyableAnyTupleCopyableAny,
            allocator<TupleCopyableAnyTupleCopyableAny>,
        >::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<TupleCopyableAnyTupleCopyableAny>>::destroy_copyable_any_tuple(*__vector_layout::<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>>::__alloc_mut(&raw mut (*this).__layout), soon_to_be_end);
        }
        __vector_layout::<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>>::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline]
    pub unsafe fn reserve_copyable_any_tuple(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::scoped!(__split_buffer<TupleCopyableAnyTupleCopyableAny>, v = __split_buffer::<TupleCopyableAnyTupleCopyableAny>::new(__n, Self::size(this), *__vector_layout::<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>>::__alloc_mut(&raw mut (*this).__layout)));
            __vector_layout::<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>>::__relocate_copyable_any_tuple(&raw mut (*this).__layout, &raw mut v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_copyable_any_tuple(
        this: *mut Self,
        __args: *mut TupleCopyableAnyTupleCopyableAny,
    ) -> *mut TupleCopyableAnyTupleCopyableAny {
        rt::scoped!(__split_buffer<TupleCopyableAnyTupleCopyableAny>, v = __split_buffer::<TupleCopyableAnyTupleCopyableAny>::new(Self::__recommend(this, Self::size(this).wrapping_add(1)), Self::size(this), *__vector_layout::<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>>::__alloc_mut(&raw mut (*this).__layout)));
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<
            __split_buffer<TupleCopyableAnyTupleCopyableAny>,
            TupleCopyableAnyTupleCopyableAny,
        >::end(&raw mut v.base);
        allocator_traits::<allocator<TupleCopyableAnyTupleCopyableAny>>::construct::<TupleCopyableAnyTupleCopyableAny, *mut TupleCopyableAnyTupleCopyableAny, (), false, (), (), false>(*__vector_layout::<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>>::__alloc_mut(&raw mut (*this).__layout), end, __args);
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<TupleCopyableAnyTupleCopyableAny>, TupleCopyableAnyTupleCopyableAny>::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>>::__relocate_copyable_any_tuple(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_copyable_any_tuple(
        this: *mut Self,
        __args: *mut TupleCopyableAnyTupleCopyableAny,
    ) -> *mut TupleCopyableAnyTupleCopyableAny {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<TupleCopyableAnyTupleCopyableAny>>::construct::<TupleCopyableAnyTupleCopyableAny, *mut TupleCopyableAnyTupleCopyableAny, (), false, (), (), false>(*__vector_layout::<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>>::__alloc_mut(&raw mut (*this).__layout), __vector_layout::<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>>::__end_ptr_mut(&raw mut (*this).__layout), __args);
            __vector_layout::<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_copyable_any_tuple(this, __args);
        }
        __vector_layout::<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>>::__end_ptr_mut(
            &raw mut (*this).__layout,
        )
        .sub(1)
    }
}

impl vector<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>> {
    #[inline]
    pub unsafe fn destroy_tuple_list(this: *mut Self) {
        VectorDestroyVectorVariantListTuple::call_tuple_list(&mut VectorDestroyVectorVariantListTuple::new(this));
    }

    #[inline]
    pub unsafe fn push_back_tuple_list(this: *mut Self, __x: *mut TupleElementOfImplCorpusTypeVariantList) {
        Self::emplace_back_tuple_list(this, __x);
    }

    #[inline]
    pub unsafe fn clear_tuple_list(this: *mut Self) {
        Self::__base_destruct_at_end_tuple_list(
            this,
            __vector_layout::<
                TupleElementOfImplCorpusTypeVariantList,
                allocator<TupleElementOfImplCorpusTypeVariantList>,
            >::__begin_ptr_mut(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_tuple_list(
        this: *mut Self,
        __new_last: *mut TupleElementOfImplCorpusTypeVariantList,
    ) {
        let mut soon_to_be_end = __vector_layout::<
            TupleElementOfImplCorpusTypeVariantList,
            allocator<TupleElementOfImplCorpusTypeVariantList>,
        >::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<TupleElementOfImplCorpusTypeVariantList>>::destroy_variant(
                *__vector_layout::<
                    TupleElementOfImplCorpusTypeVariantList,
                    allocator<TupleElementOfImplCorpusTypeVariantList>,
                >::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        __vector_layout::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }

    #[inline]
    pub unsafe fn reserve_variant_list(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::scoped!(
                __split_buffer<TupleElementOfImplCorpusTypeVariantList>,
                v = __split_buffer::<TupleElementOfImplCorpusTypeVariantList>::new(
                    __n,
                    Self::size(this),
                    *__vector_layout::<
                        TupleElementOfImplCorpusTypeVariantList,
                        allocator<TupleElementOfImplCorpusTypeVariantList>,
                    >::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __vector_layout::<
                TupleElementOfImplCorpusTypeVariantList,
                allocator<TupleElementOfImplCorpusTypeVariantList>,
            >::__relocate_tuple_list(&raw mut (*this).__layout, &raw mut v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_tuple_list(
        this: *mut Self,
        __args: *mut TupleElementOfImplCorpusTypeVariantList,
    ) -> *mut TupleElementOfImplCorpusTypeVariantList {
        rt::scoped!(
            __split_buffer<TupleElementOfImplCorpusTypeVariantList>,
            v = __split_buffer::<TupleElementOfImplCorpusTypeVariantList>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<
                    TupleElementOfImplCorpusTypeVariantList,
                    allocator<TupleElementOfImplCorpusTypeVariantList>,
                >::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<
            __split_buffer<TupleElementOfImplCorpusTypeVariantList>,
            TupleElementOfImplCorpusTypeVariantList,
        >::end(&raw mut v.base);
        allocator_traits::<allocator<TupleElementOfImplCorpusTypeVariantList>>::construct_ref_5::<
            allocator<TupleElementOfImplCorpusTypeVariantList>,
            TupleElementOfImplCorpusTypeVariantList,
            *mut TupleElementOfImplCorpusTypeVariantList,
            0,
        >(
            *__vector_layout::<
                TupleElementOfImplCorpusTypeVariantList,
                allocator<TupleElementOfImplCorpusTypeVariantList>,
            >::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<
            __split_buffer<TupleElementOfImplCorpusTypeVariantList>,
            TupleElementOfImplCorpusTypeVariantList,
        >::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::__relocate_tuple_list(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_tuple_list(
        this: *mut Self,
        __args: *mut TupleElementOfImplCorpusTypeVariantList,
    ) -> *mut TupleElementOfImplCorpusTypeVariantList {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<TupleElementOfImplCorpusTypeVariantList>>::construct_ref_5::<
                allocator<TupleElementOfImplCorpusTypeVariantList>,
                TupleElementOfImplCorpusTypeVariantList,
                *mut TupleElementOfImplCorpusTypeVariantList,
                0,
            >(
                *__vector_layout::<
                    TupleElementOfImplCorpusTypeVariantList,
                    allocator<TupleElementOfImplCorpusTypeVariantList>,
                >::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::<
                    TupleElementOfImplCorpusTypeVariantList,
                    allocator<TupleElementOfImplCorpusTypeVariantList>,
                >::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::<
                TupleElementOfImplCorpusTypeVariantList,
                allocator<TupleElementOfImplCorpusTypeVariantList>,
            >::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_tuple_list(this, __args);
        }
        __vector_layout::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>> {
    #[inline]
    pub unsafe fn destroy_wasm_opcode(this: *mut Self) {
        VectorDestroyVectorWasmOpcodeFuzzBinopOp::call_wasm_opcode(&mut VectorDestroyVectorWasmOpcodeFuzzBinopOp::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn clear_wasm_opcode(this: *mut Self) {
        Self::__base_destruct_at_end_wasm_opcode(this, __vector_layout::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>::__begin_ptr_mut(&raw mut (*this).__layout));
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_wasm_opcode(
        this: *mut Self,
        __new_last: *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    ) {
        let mut soon_to_be_end = __vector_layout::<
            TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
            allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        >::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>::destroy_wasm_opcode(
                *__vector_layout::<
                    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
                    allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
                >::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        __vector_layout::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }
}

impl VectorValueVector {
    #[inline]
    pub unsafe fn destroy_value_vector(this: *mut Self) {
        VectorDestroyVectorValueVector::call_value_vector(&mut VectorDestroyVectorValueVector::new(this));
    }

    #[inline]
    pub unsafe fn clear_value_vector(this: *mut Self) {
        Self::__base_destruct_at_end_value_vector(
            this,
            VectorLayoutValueVector::__begin_ptr_mut(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_value_vector(
        this: *mut Self,
        __new_last: *mut vector<Value, allocator<Value>>,
    ) {
        let mut soon_to_be_end = VectorLayoutValueVector::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            AllocatorTraitsValueVector::destroy_value_vector(
                *VectorLayoutValueVector::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutValueVector::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }
}

impl VectorU8Vector {
    #[inline]
    pub unsafe fn new_copy_u8(__x: *const Self) -> Self {
        let mut this = Self {
            __layout: VectorLayoutU8Vector::with_a_allocator(
                AllocatorTraitsU8Vector::select_on_container_copy_construction(*VectorLayoutU8Vector::__alloc(
                    &raw const (*__x).__layout,
                )),
            ),
            _of: std::marker::PhantomData,
        };
        Self::__init_with_size_u8(
            &raw mut this,
            VectorLayoutU8Vector::__begin_ptr(&raw const (*__x).__layout),
            VectorLayoutU8Vector::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }
}

impl vector<ASTNode, allocator<ASTNode>> {
    #[inline]
    pub unsafe fn from_initializer_list_ast_node(__il: initializer_list<ASTNode>) -> Self {
        let mut this =
            Self { __layout: __vector_layout::<ASTNode, allocator<ASTNode>>::new(), _of: std::marker::PhantomData };
        Self::__init_with_size_ptr_4(&raw mut this, __il.begin(), __il.end(), __il.size());
        this
    }

    #[inline]
    pub unsafe fn assign_first_ast_node(this: *mut Self, __first: *const ASTNode, __last: *const ASTNode) {
        Self::__assign_with_size_ast_node(this, __first, __last, iterator::distance::<*const ASTNode>(__first, __last));
    }

    #[inline]
    pub unsafe fn assign_x_ast_node(this: *mut Self, __x: *const Self) -> *mut Self {
        if this as *const Self != __x {
            Self::assign_first_ast_node(
                this,
                __vector_layout::<ASTNode, allocator<ASTNode>>::__begin_ptr(&raw const (*__x).__layout),
                __vector_layout::<ASTNode, allocator<ASTNode>>::__end_ptr(&raw const (*__x).__layout),
            );
        }
        this
    }

    // The `_Iterator` in `*_with_size` functions can be input-only only if called from `*_range` (since C++23).
    // Otherwise, `_Iterator` is a forward iterator.

    #[inline]
    pub unsafe fn __assign_with_size_ast_node(
        this: *mut Self,
        __first: *const ASTNode,
        __last: *const ASTNode,
        __n: isize,
    ) {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size = Self::size(this);
            if new_size > size {
                let mid = __copy_n::<ASTNode>(
                    __first,
                    size as isize,
                    __vector_layout::<ASTNode, allocator<ASTNode>>::__begin_ptr_mut(&raw mut (*this).__layout),
                )
                .__in;
                Self::__construct_at_end_first_ptr_2(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy_3::<*const ASTNode, ASTNode>(
                    __first,
                    __last,
                    __vector_layout::<ASTNode, allocator<ASTNode>>::__begin_ptr_mut(&raw mut (*this).__layout),
                )
                .__out;
                Self::__destruct_at_end_ptr(this, m);
            }
        } else {
            Self::__vdeallocate_2(this);
            Self::__vallocate(this, Self::__recommend(this, new_size));
            Self::__construct_at_end_first_ptr_2(this, __first, __last, new_size);
        }
    }
}

impl VectorStringPairString {
    #[inline]
    pub unsafe fn from_initializer_list_string_2(__il: initializer_list<pair<string, string>>) -> Self {
        let mut this = Self { __layout: VectorLayoutStringPairString::new(), _of: std::marker::PhantomData };
        Self::__init_with_size_string_ptr(&raw mut this, __il.begin(), __il.end(), __il.size());
        this
    }
}

impl vector<PairI32Vector, allocator<PairI32Vector>> {
    #[inline]
    pub unsafe fn from_initializer_list_i32(__il: initializer_list<PairI32Vector>) -> Self {
        let mut this = Self {
            __layout: __vector_layout::<PairI32Vector, allocator<PairI32Vector>>::new(),
            _of: std::marker::PhantomData,
        };
        Self::__init_with_size_i32_vector(&raw mut this, __il.begin(), __il.end(), __il.size());
        this
    }

    #[inline]
    pub unsafe fn __init_with_size_i32_vector(
        this: *mut Self,
        __first: *const PairI32Vector,
        __last: *const PairI32Vector,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions<VectorDestroyVectorI32VectorPair>);
        __make_exception_guard::<
            __exception_guard_noexceptions<VectorDestroyVectorI32VectorPair>,
            VectorDestroyVectorI32VectorPair,
        >(&raw mut guard, VectorDestroyVectorI32VectorPair::new(this));
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_first_i32_vector(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<VectorDestroyVectorI32VectorPair>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_i32_vector(
        this: *mut Self,
        __first: *const PairI32Vector,
        __last: *const PairI32Vector,
        __n: usize,
    ) {
        rt::scoped!(
            VectorConstructTransactionI32VectorPair,
            tx = VectorConstructTransactionI32VectorPair::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy_i32_vector(
            __vector_layout::<PairI32Vector, allocator<PairI32Vector>>::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }
}

impl VectorGCedBasicMember {
    #[inline]
    pub unsafe fn push_back_g_ced(
        this: *mut Self,
        __x: *mut BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>,
    ) {
        Self::emplace_back_g_ced(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_g_ced(
        this: *mut Self,
        __args: *mut BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>,
    ) -> *mut BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy> {
        rt::scoped!(
            __split_buffer<BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>,
            v = __split_buffer::<BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutGCedBasicMember::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutGCedBasicMember::end(&raw mut v.base);
        AllocatorTraitsGCedBasicMember::construct_move_allocator(
            *VectorLayoutGCedBasicMember::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutGCedBasicMember::__set_sentinel(&raw mut v.base, end);
        VectorLayoutGCedBasicMember::__relocate_split_buffer_8(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_g_ced(
        this: *mut Self,
        __args: *mut BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>,
    ) -> *mut BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy> {
        if Self::size(this) != Self::capacity(this) {
            AllocatorTraitsGCedBasicMember::construct_move_allocator(
                *VectorLayoutGCedBasicMember::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutGCedBasicMember::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutGCedBasicMember::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_g_ced(this, __args);
        }
        VectorLayoutGCedBasicMember::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorCopyableAnyTupleTuple {
    #[inline]
    pub unsafe fn push_back_copyable_any(this: *mut Self, __x: *mut tuple<CopyableAny, CopyableAny, CopyableAny>) {
        Self::emplace_back_copyable_any(this, __x);
    }

    #[inline]
    pub unsafe fn reserve_copyable_any_allocator(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::scoped!(
                __split_buffer<tuple<CopyableAny, CopyableAny, CopyableAny>>,
                v = __split_buffer::<tuple<CopyableAny, CopyableAny, CopyableAny>>::new(
                    __n,
                    Self::size(this),
                    *VectorLayoutCopyableAnyTupleTuple::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            VectorLayoutCopyableAnyTupleTuple::__relocate_copyable_any(&raw mut (*this).__layout, &raw mut v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_copyable_any(
        this: *mut Self,
        __args: *mut tuple<CopyableAny, CopyableAny, CopyableAny>,
    ) -> *mut tuple<CopyableAny, CopyableAny, CopyableAny> {
        rt::scoped!(
            __split_buffer<tuple<CopyableAny, CopyableAny, CopyableAny>>,
            v = __split_buffer::<tuple<CopyableAny, CopyableAny, CopyableAny>>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutCopyableAnyTupleTuple::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutCopyableAnyTupleAllocatorTuple::end(&raw mut v.base);
        AllocatorTraitsCopyableAnyTuple::construct::<
            tuple<CopyableAny, CopyableAny, CopyableAny>,
            *mut tuple<CopyableAny, CopyableAny, CopyableAny>,
            (),
            false,
            (),
            (),
            false,
        >(*VectorLayoutCopyableAnyTupleTuple::__alloc_mut(&raw mut (*this).__layout), end, __args);
        end = end.add(1);
        SplitBufferSizeLayoutCopyableAnyTupleAllocatorTuple::__set_sentinel(&raw mut v.base, end);
        VectorLayoutCopyableAnyTupleTuple::__relocate_copyable_any(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_copyable_any(
        this: *mut Self,
        __args: *mut tuple<CopyableAny, CopyableAny, CopyableAny>,
    ) -> *mut tuple<CopyableAny, CopyableAny, CopyableAny> {
        if Self::size(this) != Self::capacity(this) {
            AllocatorTraitsCopyableAnyTuple::construct::<
                tuple<CopyableAny, CopyableAny, CopyableAny>,
                *mut tuple<CopyableAny, CopyableAny, CopyableAny>,
                (),
                false,
                (),
                (),
                false,
            >(
                *VectorLayoutCopyableAnyTupleTuple::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutCopyableAnyTupleTuple::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutCopyableAnyTupleTuple::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_copyable_any(this, __args);
        }
        VectorLayoutCopyableAnyTupleTuple::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<ValType, allocator<ValType>> {
    #[inline]
    pub unsafe fn insert_val_type(
        this: *mut Self,
        __position: __wrap_iter<*const ValType>,
        __x: *mut ValType,
    ) -> __wrap_iter<*mut ValType> {
        Self::emplace_val_type(this, __position, __x)
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_val_type(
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
            distance_2::<__wrap_iter<*const ValType>, *const ValType>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn emplace_val_type(
        this: *mut Self,
        __position: __wrap_iter<*const ValType>,
        __args: *mut ValType,
    ) -> __wrap_iter<*mut ValType> {
        let mut p = __vector_layout::<ValType, allocator<ValType>>::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<ValType>(__position, Self::begin_mut(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout::<ValType, allocator<ValType>>::__end_ptr_mut(&raw mut (*this).__layout);
            if p == end {
                Self::__emplace_back_assume_capacity_move_2(this, __args);
            } else {
                rt::local!(
                    tmp = __temp_value::<ValType>::construct_allocator_2(
                        __vector_layout::<ValType, allocator<ValType>>::__alloc_mut(&raw mut (*this).__layout),
                        __args
                    )
                );
                Self::__move_range_6(this, p, end, p.add(1));
                *p = *__temp_value::<ValType>::get(tmp);
            }
        } else {
            rt::scoped!(
                __split_buffer<ValType>,
                v = __split_buffer::<ValType>::new(
                    Self::__recommend(this, Self::size(this).wrapping_add(1)),
                    rt::ptr_diff(
                        p,
                        __vector_layout::<ValType, allocator<ValType>>::__begin_ptr_mut(&raw mut (*this).__layout)
                    ) as usize,
                    *__vector_layout::<ValType, allocator<ValType>>::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __split_buffer::<ValType>::emplace_back_val_type(&raw mut v, __args);
            p = __vector_layout::<ValType, allocator<ValType>>::__relocate_with_pivot::<__split_buffer<ValType>>(
                &raw mut (*this).__layout,
                &raw mut v,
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
        let mut p = __vector_layout::<ValType, allocator<ValType>>::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<ValType>(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n
                <= __vector_layout::<ValType, allocator<ValType>>::__remaining_capacity(&raw const (*this).__layout)
                    as isize
            {
                let end = __vector_layout::<ValType, allocator<ValType>>::__end_ptr_mut(&raw mut (*this).__layout);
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
                        Self::__move_range_6(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_2::<__wrap_iter<*const ValType>, *const ValType>(
                            this, __first, dx, p,
                        );
                    }
                } else {
                    Self::__move_range_6(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_2::<__wrap_iter<*const ValType>, *const ValType>(
                        this, __first, __n, p,
                    );
                }
            } else {
                rt::scoped!(
                    __split_buffer<ValType>,
                    v = __split_buffer::<ValType>::new(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(
                            p,
                            __vector_layout::<ValType, allocator<ValType>>::__begin_ptr_mut(&raw mut (*this).__layout)
                        ) as usize,
                        *__vector_layout::<ValType, allocator<ValType>>::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<ValType>::__construct_at_end_with_size_wrap_iter_2(&raw mut v, __first, __n as usize);
                p = __vector_layout::<ValType, allocator<ValType>>::__relocate_with_pivot::<__split_buffer<ValType>>(
                    &raw mut (*this).__layout,
                    &raw mut v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector<string_view, allocator<string_view>> {
    #[inline]
    pub unsafe fn insert_copy_with_last_raw_view(
        this: *mut Self,
        __position: __wrap_iter<*const string_view>,
        __first: __wrap_iter<*mut raw_view>,
        __last: __wrap_iter<*mut raw_view>,
    ) -> __wrap_iter<*mut string_view> {
        Self::__insert_with_size_raw_view(
            this,
            __position,
            __first,
            __last,
            distance_2::<__wrap_iter<*mut raw_view>, *mut raw_view>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_raw_view(
        this: *mut Self,
        mut __first: __wrap_iter<*mut raw_view>,
        __n: isize,
        mut __position: *mut string_view,
    ) {
        let end_position = __position.offset(__n);
        while __position != end_position {
            {
                rt::local!(
                    tmp = __temp_value::<string_view>::construct_string_view(
                        __vector_layout::<string_view, allocator<string_view>>::__alloc_mut(&raw mut (*this).__layout),
                        *__first.deref()
                    )
                );
                *__position = *__temp_value::<string_view>::get(tmp);
            }
            __position = __position.add(1);
            __wrap_iter::<*mut raw_view>::inc(&raw mut __first);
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
            __vector_layout::<string_view, allocator<string_view>>::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline]
    pub unsafe fn __insert_with_size_raw_view(
        this: *mut Self,
        __position: __wrap_iter<*const string_view>,
        __first: __wrap_iter<*mut raw_view>,
        __last: __wrap_iter<*mut raw_view>,
        __n: isize,
    ) -> __wrap_iter<*mut string_view> {
        let mut p = __vector_layout::<string_view, allocator<string_view>>::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<string_view>(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n
                <= __vector_layout::<string_view, allocator<string_view>>::__remaining_capacity(
                    &raw const (*this).__layout,
                ) as isize
            {
                let end =
                    __vector_layout::<string_view, allocator<string_view>>::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<__wrap_iter<*mut raw_view>>(__first, dx);
                    Self::__construct_at_end_first_string_view(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_3(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_raw_view(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_3(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_raw_view(this, __first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<string_view>,
                    v = __split_buffer::<string_view>::new(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(
                            p,
                            __vector_layout::<string_view, allocator<string_view>>::__begin_ptr_mut(
                                &raw mut (*this).__layout
                            )
                        ) as usize,
                        *__vector_layout::<string_view, allocator<string_view>>::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<string_view>::__construct_at_end_with_size_raw_view(&raw mut v, __first, __n as usize);
                p = __vector_layout::<string_view, allocator<string_view>>::__relocate_with_pivot::<
                    __split_buffer<string_view>,
                >(&raw mut (*this).__layout, &raw mut v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector<FieldType, allocator<FieldType>> {
    #[inline]
    pub unsafe fn insert_copy_with_last_field_type(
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
            distance_2::<__wrap_iter<*const FieldType>, *const FieldType>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_field_type(
        this: *mut Self,
        __first: __wrap_iter<*const FieldType>,
        __n: isize,
        __position: *mut FieldType,
    ) {
        algorithm::__copy_n(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __insert_with_size_field_type(
        this: *mut Self,
        __position: __wrap_iter<*const FieldType>,
        __first: __wrap_iter<*const FieldType>,
        __last: __wrap_iter<*const FieldType>,
        __n: isize,
    ) -> __wrap_iter<*mut FieldType> {
        let mut p = __vector_layout::<FieldType, allocator<FieldType>>::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<FieldType>(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n
                <= __vector_layout::<FieldType, allocator<FieldType>>::__remaining_capacity(&raw const (*this).__layout)
                    as isize
            {
                let end = __vector_layout::<FieldType, allocator<FieldType>>::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next::<__wrap_iter<*const FieldType>>(__first, dx);
                    Self::__construct_at_end_first_7::<__wrap_iter<*const FieldType>, 29>(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__move_range_7::<29>(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_field_type(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_7::<29>(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_field_type(this, __first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<FieldType>,
                    v = __split_buffer::<FieldType>::new(
                        Self::__recommend(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(
                            p,
                            __vector_layout::<FieldType, allocator<FieldType>>::__begin_ptr_mut(
                                &raw mut (*this).__layout
                            )
                        ) as usize,
                        *__vector_layout::<FieldType, allocator<FieldType>>::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<FieldType>::__construct_at_end_with_size_wrap_iter_2(
                    &raw mut v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout::<FieldType, allocator<FieldType>>::__relocate_with_pivot::<
                    __split_buffer<FieldType>,
                >(&raw mut (*this).__layout, &raw mut v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

impl
    vector<
        StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped,
        StrongRootAllocator<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped>,
    >
{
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
        let allocation = __allocate_at_least(
            __vector_layout::<
                StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped,
                StrongRootAllocator<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped>,
            >::__alloc_mut(&raw mut (*this).__layout),
            __n,
        );
        __vector_layout::<
            StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped,
            StrongRootAllocator<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped>,
        >::__set_layout(&raw mut (*this).__layout, allocation.ptr, 0, allocation.count);
    }
}

impl rt::Destroy for vector<GenerationLimit, allocator<GenerationLimit>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<GenerationLimit, allocator<GenerationLimit>>) {
        vector::<GenerationLimit, allocator<GenerationLimit>>::destroy(this)
    }
}

impl rt::Destroy for vector<Value, allocator<Value>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Value, allocator<Value>>) {
        vector::<Value, allocator<Value>>::destroy_value(this)
    }
}

impl rt::Destroy for vector<LastEdgeAndCounter, allocator<LastEdgeAndCounter>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<LastEdgeAndCounter, allocator<LastEdgeAndCounter>>) {
        vector::<LastEdgeAndCounter, allocator<LastEdgeAndCounter>>::destroy(this)
    }
}

impl rt::Destroy for vector<OldLimit, allocator<OldLimit>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<OldLimit, allocator<OldLimit>>) {
        vector::<OldLimit, allocator<OldLimit>>::destroy(this)
    }
}

impl rt::Destroy
    for vector<
        EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase,
        allocator<EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut vector<
            EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase,
            allocator<EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase>,
        >,
    ) {
        vector::<
            EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase,
            allocator<EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase>,
        >::destroy_2(this)
    }
}

impl rt::Destroy
    for vector<
        EncodeDecodeString8TestErrorCasesTestTestBodyTestCase,
        allocator<EncodeDecodeString8TestErrorCasesTestTestBodyTestCase>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut vector<
            EncodeDecodeString8TestErrorCasesTestTestBodyTestCase,
            allocator<EncodeDecodeString8TestErrorCasesTestTestBodyTestCase>,
        >,
    ) {
        vector::<
            EncodeDecodeString8TestErrorCasesTestTestBodyTestCase,
            allocator<EncodeDecodeString8TestErrorCasesTestTestBodyTestCase>,
        >::destroy_2(this)
    }
}

impl rt::Destroy
    for vector<
        EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase,
        allocator<EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut vector<
            EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase,
            allocator<EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase>,
        >,
    ) {
        vector::<
            EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase,
            allocator<EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase>,
        >::destroy_2(this)
    }
}

impl rt::Destroy
    for vector<
        EncodeDecodeString16TestErrorCasesTestTestBodyTestCase,
        allocator<EncodeDecodeString16TestErrorCasesTestTestBodyTestCase>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut vector<
            EncodeDecodeString16TestErrorCasesTestTestBodyTestCase,
            allocator<EncodeDecodeString16TestErrorCasesTestTestBodyTestCase>,
        >,
    ) {
        vector::<
            EncodeDecodeString16TestErrorCasesTestTestBodyTestCase,
            allocator<EncodeDecodeString16TestErrorCasesTestTestBodyTestCase>,
        >::destroy_2(this)
    }
}

impl rt::Destroy
    for vector<
        StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped,
        StrongRootAllocator<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut vector<
            StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped,
            StrongRootAllocator<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped>,
        >,
    ) {
        vector::<
            StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped,
            StrongRootAllocator<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped>,
        >::destroy(this)
    }
}

impl rt::Destroy for vector<YoungLimit, allocator<YoungLimit>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<YoungLimit, allocator<YoungLimit>>) {
        vector::<YoungLimit, allocator<YoungLimit>>::destroy(this)
    }
}

impl rt::Destroy for vector<UnrecognizedFlag, allocator<UnrecognizedFlag>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<UnrecognizedFlag, allocator<UnrecognizedFlag>>) {
        vector::<UnrecognizedFlag, allocator<UnrecognizedFlag>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<*const string, allocator<*const string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const string, allocator<*const string>>) {
        vector::<*const string, allocator<*const string>>::destroy(this)
    }
}

impl rt::Destroy for vector<*const TestInfo, allocator<*const TestInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const TestInfo, allocator<*const TestInfo>>) {
        vector::<*const TestInfo, allocator<*const TestInfo>>::destroy(this)
    }
}

impl rt::Destroy for vector<*const HeapGraphEdge, allocator<*const HeapGraphEdge>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const HeapGraphEdge, allocator<*const HeapGraphEdge>>) {
        vector::<*const HeapGraphEdge, allocator<*const HeapGraphEdge>>::destroy(this)
    }
}

impl rt::Destroy for vector<*const Operator, allocator<*const Operator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const Operator, allocator<*const Operator>>) {
        vector::<*const Operator, allocator<*const Operator>>::destroy(this)
    }
}

impl rt::Destroy for vector<*const SubType, allocator<*const SubType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const SubType, allocator<*const SubType>>) {
        vector::<*const SubType, allocator<*const SubType>>::destroy(this)
    }
}

impl rt::Destroy for vector<*const rt::c_void, allocator<*const rt::c_void>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const rt::c_void, allocator<*const rt::c_void>>) {
        vector::<*const rt::c_void, allocator<*const rt::c_void>>::destroy(this)
    }
}

impl rt::Destroy for vector<Block, allocator<Block>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Block, allocator<Block>>) { vector::<Block, allocator<Block>>::destroy_2(this) }
}

impl rt::Destroy for VectorGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy) {
        VectorGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy::destroy_2(this)
    }
}

impl rt::Destroy for VectorGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy) {
        VectorGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy::destroy_2(this)
    }
}

impl rt::Destroy for VectorGCedBasicMember {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGCedBasicMember) { VectorGCedBasicMember::destroy(this) }
}

impl rt::Destroy for VectorGCedBasicPersistentGCedStrongPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGCedBasicPersistentGCedStrongPersistentPolicy) {
        VectorGCedBasicPersistentGCedStrongPersistentPolicy::destroy_2(this)
    }
}

impl rt::Destroy for VectorGCedBasicPersistentGCedWeakPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGCedBasicPersistentGCedWeakPersistentPolicy) {
        VectorGCedBasicPersistentGCedWeakPersistentPolicy::destroy_2(this)
    }
}

impl rt::Destroy for VectorGCedBasicPersistent131072 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGCedBasicPersistent131072) { VectorGCedBasicPersistent131072::destroy_2(this) }
}

impl rt::Destroy for VectorGCedBasicPersistent240 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGCedBasicPersistent240) { VectorGCedBasicPersistent240::destroy_2(this) }
}

impl rt::Destroy for VectorGCedBasicPersistent8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGCedBasicPersistent8) { VectorGCedBasicPersistent8::destroy_2(this) }
}

impl rt::Destroy for VectorEphemeronKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorEphemeronKey) { VectorEphemeronKey::destroy_2(this) }
}

impl rt::Destroy for vector<CopyableAny, allocator<CopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<CopyableAny, allocator<CopyableAny>>) {
        vector::<CopyableAny, allocator<CopyableAny>>::destroy_2(this)
    }
}

impl rt::Destroy for VectorStringDictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringDictionaryEntry) { VectorStringDictionaryEntry::destroy_2(this) }
}

impl rt::Destroy for VectorI32DictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32DictionaryEntry) { VectorI32DictionaryEntry::destroy_2(this) }
}

impl rt::Destroy for VectorU8DictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU8DictionaryEntry) { VectorU8DictionaryEntry::destroy_2(this) }
}

impl rt::Destroy for VectorU16DictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU16DictionaryEntry) { VectorU16DictionaryEntry::destroy_2(this) }
}

impl rt::Destroy for vector<FilePathAndData, allocator<FilePathAndData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<FilePathAndData, allocator<FilePathAndData>>) {
        vector::<FilePathAndData, allocator<FilePathAndData>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<FuzzTestFuzzerImplInput, allocator<FuzzTestFuzzerImplInput>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<FuzzTestFuzzerImplInput, allocator<FuzzTestFuzzerImplInput>>) {
        vector::<FuzzTestFuzzerImplInput, allocator<FuzzTestFuzzerImplInput>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<RegexpDFAEdge, allocator<RegexpDFAEdge>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>) {
        vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::destroy(this)
    }
}

impl rt::Destroy for vector<ASTNode, allocator<ASTNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ASTNode, allocator<ASTNode>>) {
        vector::<ASTNode, allocator<ASTNode>>::destroy_2(this)
    }
}

impl rt::Destroy for vector_2<i32, RecyclingZoneAllocator<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_2<i32, RecyclingZoneAllocator<i32>>) {
        vector_2::<i32, RecyclingZoneAllocator<i32>>::destroy(this)
    }
}

impl rt::Destroy for vector_2<i32, ZoneIntAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_2<i32, ZoneIntAllocator>) {
        vector_2::<i32, ZoneIntAllocator>::destroy_i32(this)
    }
}

impl rt::Destroy for vector<Frame, allocator<Frame>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Frame, allocator<Frame>>) { vector::<Frame, allocator<Frame>>::destroy_2(this) }
}

impl rt::Destroy for vector<*mut Prefilter, allocator<*mut Prefilter>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Prefilter, allocator<*mut Prefilter>>) {
        vector::<*mut Prefilter, allocator<*mut Prefilter>>::destroy(this)
    }
}

impl rt::Destroy for vector<ProgInst, allocator<ProgInst>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ProgInst, allocator<ProgInst>>) {
        vector::<ProgInst, allocator<ProgInst>>::destroy(this)
    }
}

impl rt::Destroy for vector<*mut Regexp, allocator<*mut Regexp>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Regexp, allocator<*mut Regexp>>) {
        vector::<*mut Regexp, allocator<*mut Regexp>>::destroy(this)
    }
}

impl rt::Destroy for vector<RuneRange, allocator<RuneRange>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<RuneRange, allocator<RuneRange>>) {
        vector::<RuneRange, allocator<RuneRange>>::destroy(this)
    }
}

impl rt::Destroy for VectorF64Array {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorF64Array) { VectorF64Array::destroy(this) }
}

impl rt::Destroy for VectorF32_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorF32_16) { VectorF32_16::destroy(this) }
}

impl rt::Destroy for VectorF32_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorF32_8) { VectorF32_8::destroy(this) }
}

impl rt::Destroy for VectorI32Array {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32Array) { VectorI32Array::destroy(this) }
}

impl rt::Destroy for VectorI16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI16) { VectorI16::destroy(this) }
}

impl rt::Destroy for VectorI8Array32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI8Array32) { VectorI8Array32::destroy(this) }
}

impl rt::Destroy for VectorU8Array16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU8Array16) { VectorU8Array16::destroy(this) }
}

impl rt::Destroy for VectorU8Array32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU8Array32) { VectorU8Array32::destroy(this) }
}

impl rt::Destroy for VectorUsizeArray12 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUsizeArray12) { VectorUsizeArray12::destroy(this) }
}

impl rt::Destroy for VectorUsizeArray4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUsizeArray4) { VectorUsizeArray4::destroy(this) }
}

impl rt::Destroy for VectorUsizeArray8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUsizeArray8) { VectorUsizeArray8::destroy(this) }
}

impl rt::Destroy for VectorU16Array {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU16Array) { VectorU16Array::destroy(this) }
}

impl rt::Destroy for VectorSimd128_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSimd128_2) { VectorSimd128_2::destroy(this) }
}

impl rt::Destroy for VectorSimd128_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSimd128_3) { VectorSimd128_3::destroy(this) }
}

impl rt::Destroy for VectorSimd128_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSimd128_4) { VectorSimd128_4::destroy(this) }
}

impl rt::Destroy for vector<MapI32I32Allocator, allocator<MapI32I32Allocator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MapI32I32Allocator, allocator<MapI32I32Allocator>>) {
        vector::<MapI32I32Allocator, allocator<MapI32I32Allocator>>::destroy_i32_map(this)
    }
}

impl rt::Destroy for vector<MapValueString, allocator<MapValueString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MapValueString, allocator<MapValueString>>) {
        vector::<MapValueString, allocator<MapValueString>>::destroy_string_map(this)
    }
}

impl rt::Destroy for vector<OptionalASTNode, allocator<OptionalASTNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<OptionalASTNode, allocator<OptionalASTNode>>) {
        vector::<OptionalASTNode, allocator<OptionalASTNode>>::destroy_2(this)
    }
}

impl rt::Destroy for VectorI32Optional {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32Optional) { VectorI32Optional::destroy(this) }
}

impl rt::Destroy for VectorF64Pair {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorF64Pair) { VectorF64Pair::destroy(this) }
}

impl rt::Destroy for vector<PairU8SpanU8, allocator<PairU8SpanU8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PairU8SpanU8, allocator<PairU8SpanU8>>) {
        vector::<PairU8SpanU8, allocator<PairU8SpanU8>>::destroy(this)
    }
}

impl rt::Destroy for vector<PairU8SpanTestObject, allocator<PairU8SpanTestObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PairU8SpanTestObject, allocator<PairU8SpanTestObject>>) {
        vector::<PairU8SpanTestObject, allocator<PairU8SpanTestObject>>::destroy_u8_span(this)
    }
}

impl rt::Destroy for VectorStringPairValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringPairValue) { VectorStringPairValue::destroy_string_pair(this) }
}

impl rt::Destroy for VectorStringPairUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringPairUsize) { VectorStringPairUsize::destroy_5(this) }
}

impl rt::Destroy for VectorStringPairByteSize {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringPairByteSize) { VectorStringPairByteSize::destroy_5(this) }
}

impl rt::Destroy for vector<PairI32Vector, allocator<PairI32Vector>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PairI32Vector, allocator<PairI32Vector>>) {
        vector::<PairI32Vector, allocator<PairI32Vector>>::destroy_6(this)
    }
}

impl rt::Destroy for VectorStringHasSubstrMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringHasSubstrMatcher) { VectorStringHasSubstrMatcher::destroy_5(this) }
}

impl rt::Destroy for VectorUsizePairI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUsizePairI32) { VectorUsizePairI32::destroy(this) }
}

impl rt::Destroy for vector<SetI32Allocator, allocator<SetI32Allocator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SetI32Allocator, allocator<SetI32Allocator>>) {
        vector::<SetI32Allocator, allocator<SetI32Allocator>>::destroy_i32_set(this)
    }
}

impl rt::Destroy for vector<TupleStr, allocator<TupleStr>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleStr, allocator<TupleStr>>) {
        vector::<TupleStr, allocator<TupleStr>>::destroy(this)
    }
}

impl rt::Destroy for vector<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>) {
        vector::<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>::destroy_i32_tuple(this)
    }
}

impl rt::Destroy for vector<TupleI32I32U8, allocator<TupleI32I32U8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleI32I32U8, allocator<TupleI32I32U8>>) {
        vector::<TupleI32I32U8, allocator<TupleI32I32U8>>::destroy_i32_tuple(this)
    }
}

impl rt::Destroy for vector<tuple_1_3, allocator<tuple_1_3>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<tuple_1_3, allocator<tuple_1_3>>) {
        vector::<tuple_1_3, allocator<tuple_1_3>>::destroy(this)
    }
}

impl rt::Destroy for vector<TupleSimd128ArraySimd128, allocator<TupleSimd128ArraySimd128>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleSimd128ArraySimd128, allocator<TupleSimd128ArraySimd128>>) {
        vector::<TupleSimd128ArraySimd128, allocator<TupleSimd128ArraySimd128>>::destroy(this)
    }
}

impl rt::Destroy for vector<TupleI32Set, allocator<TupleI32Set>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleI32Set, allocator<TupleI32Set>>) {
        vector::<TupleI32Set, allocator<TupleI32Set>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<TupleStringBasicStringString, allocator<TupleStringBasicStringString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleStringBasicStringString, allocator<TupleStringBasicStringString>>) {
        vector::<TupleStringBasicStringString, allocator<TupleStringBasicStringString>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<TupleStringBasicStringFlagsU8, allocator<TupleStringBasicStringFlagsU8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleStringBasicStringFlagsU8, allocator<TupleStringBasicStringFlagsU8>>) {
        vector::<TupleStringBasicStringFlagsU8, allocator<TupleStringBasicStringFlagsU8>>::destroy_6(this)
    }
}

impl rt::Destroy for vector<TupleStringBasicStringFlagsU16, allocator<TupleStringBasicStringFlagsU16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleStringBasicStringFlagsU16, allocator<TupleStringBasicStringFlagsU16>>) {
        vector::<TupleStringBasicStringFlagsU16, allocator<TupleStringBasicStringFlagsU16>>::destroy_6(this)
    }
}

impl rt::Destroy for vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>) {
        vector::<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<TupleI32VectorI32, allocator<TupleI32VectorI32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleI32VectorI32, allocator<TupleI32VectorI32>>) {
        vector::<TupleI32VectorI32, allocator<TupleI32VectorI32>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<TupleModule, allocator<TupleModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleModule, allocator<TupleModule>>) {
        vector::<TupleModule, allocator<TupleModule>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<TupleModuleGraphSpec, allocator<TupleModuleGraphSpec>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleModuleGraphSpec, allocator<TupleModuleGraphSpec>>) {
        vector::<TupleModuleGraphSpec, allocator<TupleModuleGraphSpec>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<TupleWasmOpcodeBoolSimd128, allocator<TupleWasmOpcodeBoolSimd128>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleWasmOpcodeBoolSimd128, allocator<TupleWasmOpcodeBoolSimd128>>) {
        vector::<TupleWasmOpcodeBoolSimd128, allocator<TupleWasmOpcodeBoolSimd128>>::destroy(this)
    }
}

impl rt::Destroy for VectorWasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmOpcode) { VectorWasmOpcode::destroy(this) }
}

impl rt::Destroy for vector<TupleWasmOpcode, allocator<TupleWasmOpcode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleWasmOpcode, allocator<TupleWasmOpcode>>) {
        vector::<TupleWasmOpcode, allocator<TupleWasmOpcode>>::destroy(this)
    }
}

impl rt::Destroy for vector<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut vector<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>,
    ) {
        vector::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>::destroy_wasm_opcode(this)
    }
}

impl rt::Destroy for vector<TupleWasmOpcodeSimd128Simd128, allocator<TupleWasmOpcodeSimd128Simd128>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleWasmOpcodeSimd128Simd128, allocator<TupleWasmOpcodeSimd128Simd128>>) {
        vector::<TupleWasmOpcodeSimd128Simd128, allocator<TupleWasmOpcodeSimd128Simd128>>::destroy(this)
    }
}

impl rt::Destroy for vector<TupleWasmOpcodeWasmOpcodeSimd128, allocator<TupleWasmOpcodeWasmOpcodeSimd128>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut vector<TupleWasmOpcodeWasmOpcodeSimd128, allocator<TupleWasmOpcodeWasmOpcodeSimd128>>,
    ) {
        vector::<TupleWasmOpcodeWasmOpcodeSimd128, allocator<TupleWasmOpcodeWasmOpcodeSimd128>>::destroy(this)
    }
}

impl rt::Destroy for VectorMutexTestThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorMutexTestThread) { VectorMutexTestThread::destroy_2(this) }
}

impl rt::Destroy for VectorU8UniquePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU8UniquePtr) { VectorU8UniquePtr::destroy_2(this) }
}

impl rt::Destroy for VectorU32UniquePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU32UniquePtr) { VectorU32UniquePtr::destroy_8(this) }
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
    unsafe fn destroy(this: *mut VectorCachedData) { VectorCachedData::destroy_5(this) }
}

impl rt::Destroy for VectorConsumeCodeCacheTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConsumeCodeCacheTask) { VectorConsumeCodeCacheTask::destroy_5(this) }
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

impl rt::Destroy for VectorFunctionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFunctionType) { VectorFunctionType::destroy_2(this) }
}

impl rt::Destroy for vector<VariantNumType, allocator<VariantNumType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<VariantNumType, allocator<VariantNumType>>) {
        vector::<VariantNumType, allocator<VariantNumType>>::destroy(this)
    }
}

impl rt::Destroy for VectorValueVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorValueVector) { VectorValueVector::destroy_value_vector(this) }
}

impl rt::Destroy for VectorLastEdgeAndCounter {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorLastEdgeAndCounter) { VectorLastEdgeAndCounter::destroy_2(this) }
}

impl rt::Destroy for vector<VectorBool, allocator<VectorBool>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<VectorBool, allocator<VectorBool>>) {
        vector::<VectorBool, allocator<VectorBool>>::destroy_2(this)
    }
}

impl rt::Destroy for VectorU8Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU8Vector) { VectorU8Vector::destroy_2(this) }
}

impl rt::Destroy for VectorDriverActionSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDriverActionSpec) { VectorDriverActionSpec::destroy_2(this) }
}

impl rt::Destroy for VectorEdgeSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorEdgeSpec) { VectorEdgeSpec::destroy_2(this) }
}

impl rt::Destroy for VectorSourceModuleSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSourceModuleSpec) { VectorSourceModuleSpec::destroy_5(this) }
}

impl rt::Destroy for VectorStmtSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStmtSpec) { VectorStmtSpec::destroy_2(this) }
}

impl rt::Destroy for VectorSyntheticModuleKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSyntheticModuleKind) { VectorSyntheticModuleKind::destroy_2(this) }
}

impl rt::Destroy for VectorFuzzBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFuzzBinopOp) { VectorFuzzBinopOp::destroy_2(this) }
}

impl rt::Destroy for VectorFieldType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFieldType) { VectorFieldType::destroy_2(this) }
}

impl rt::Destroy for VectorModuleVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorModuleVector) { VectorModuleVector::destroy_5(this) }
}

impl rt::Destroy for VectorRecursionGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorRecursionGroup) { VectorRecursionGroup::destroy_5(this) }
}

impl rt::Destroy for VectorSubType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSubType) { VectorSubType::destroy_5(this) }
}

impl rt::Destroy for VectorValType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorValType) { VectorValType::destroy_2(this) }
}

impl rt::Destroy for VectorI32Matcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32Matcher) { VectorI32Matcher::destroy_2(this) }
}

impl rt::Destroy for vector<MatcherString, allocator<MatcherString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MatcherString, allocator<MatcherString>>) {
        vector::<MatcherString, allocator<MatcherString>>::destroy_2(this)
    }
}

impl rt::Destroy for VectorU8Matcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU8Matcher) { VectorU8Matcher::destroy_2(this) }
}

impl rt::Destroy for VectorU32Matcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU32Matcher) { VectorU32Matcher::destroy_2(this) }
}

impl rt::Destroy for VectorTryAbortResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTryAbortResult) { VectorTryAbortResult::destroy_2(this) }
}

impl rt::Destroy for VectorBasicBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBasicBlock) { VectorBasicBlock::destroy_2(this) }
}

impl rt::Destroy for VectorNodeMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNodeMatcher) { VectorNodeMatcher::destroy_2(this) }
}

impl rt::Destroy for VectorNodeMatcher_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNodeMatcher_2) { VectorNodeMatcher_2::destroy_2(this) }
}

impl rt::Destroy for vector_2<usize, StrongRootAllocatorUsize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_2<usize, StrongRootAllocatorUsize>) {
        vector_2::<usize, StrongRootAllocatorUsize>::destroy(this)
    }
}

impl rt::Destroy for vector<DefaultExportKind, allocator<DefaultExportKind>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<DefaultExportKind, allocator<DefaultExportKind>>) {
        vector::<DefaultExportKind, allocator<DefaultExportKind>>::destroy(this)
    }
}

impl rt::Destroy for vector<DriverActionKind, allocator<DriverActionKind>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<DriverActionKind, allocator<DriverActionKind>>) {
        vector::<DriverActionKind, allocator<DriverActionKind>>::destroy(this)
    }
}

impl rt::Destroy for vector<DriverActionSpec, allocator<DriverActionSpec>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<DriverActionSpec, allocator<DriverActionSpec>>) {
        vector::<DriverActionSpec, allocator<DriverActionSpec>>::destroy(this)
    }
}

impl rt::Destroy for vector<EdgeKind, allocator<EdgeKind>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<EdgeKind, allocator<EdgeKind>>) {
        vector::<EdgeKind, allocator<EdgeKind>>::destroy(this)
    }
}

impl rt::Destroy for vector<EdgeSpec, allocator<EdgeSpec>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<EdgeSpec, allocator<EdgeSpec>>) {
        vector::<EdgeSpec, allocator<EdgeSpec>>::destroy(this)
    }
}

impl rt::Destroy for vector<ModuleGraphSpec, allocator<ModuleGraphSpec>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ModuleGraphSpec, allocator<ModuleGraphSpec>>) {
        vector::<ModuleGraphSpec, allocator<ModuleGraphSpec>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<OpKind, allocator<OpKind>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<OpKind, allocator<OpKind>>) {
        vector::<OpKind, allocator<OpKind>>::destroy(this)
    }
}

impl rt::Destroy for vector<SourceModuleSpec, allocator<SourceModuleSpec>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SourceModuleSpec, allocator<SourceModuleSpec>>) {
        vector::<SourceModuleSpec, allocator<SourceModuleSpec>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<StmtSpec, allocator<StmtSpec>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<StmtSpec, allocator<StmtSpec>>) {
        vector::<StmtSpec, allocator<StmtSpec>>::destroy(this)
    }
}

impl rt::Destroy for vector<SyntheticModuleKind, allocator<SyntheticModuleKind>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>) {
        vector::<SyntheticModuleKind, allocator<SyntheticModuleKind>>::destroy(this)
    }
}

impl rt::Destroy for vector<ThenExportSpec, allocator<ThenExportSpec>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ThenExportSpec, allocator<ThenExportSpec>>) {
        vector::<ThenExportSpec, allocator<ThenExportSpec>>::destroy(this)
    }
}

impl rt::Destroy for vector<ThenSettleKind, allocator<ThenSettleKind>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ThenSettleKind, allocator<ThenSettleKind>>) {
        vector::<ThenSettleKind, allocator<ThenSettleKind>>::destroy(this)
    }
}

impl rt::Destroy for vector<WrapperKind, allocator<WrapperKind>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<WrapperKind, allocator<WrapperKind>>) {
        vector::<WrapperKind, allocator<WrapperKind>>::destroy(this)
    }
}

impl rt::Destroy for vector<CompiledWasmModule, allocator<CompiledWasmModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<CompiledWasmModule, allocator<CompiledWasmModule>>) {
        vector::<CompiledWasmModule, allocator<CompiledWasmModule>>::destroy_2(this)
    }
}

impl rt::Destroy for VectorFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFunction) { VectorFunction::destroy_2(this) }
}

impl rt::Destroy for VectorModuleGlobal {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorModuleGlobal) { VectorModuleGlobal::destroy_2(this) }
}

impl rt::Destroy for vector<*mut Isolate, allocator<*mut Isolate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Isolate, allocator<*mut Isolate>>) {
        vector::<*mut Isolate, allocator<*mut Isolate>>::destroy(this)
    }
}

impl rt::Destroy for VectorStringLocal {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringLocal) { VectorStringLocal::destroy(this) }
}

impl rt::Destroy for vector<MemoryRange, allocator<MemoryRange>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MemoryRange, allocator<MemoryRange>>) {
        vector::<MemoryRange, allocator<MemoryRange>>::destroy(this)
    }
}

impl rt::Destroy for vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>,
    ) {
        vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::destroy(this)
    }
}

impl rt::Destroy for VectorObjectTracedReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorObjectTracedReference) { VectorObjectTracedReference::destroy(this) }
}

impl rt::Destroy for vector<Flags<i32, i32, i32>, allocator<Flags<i32, i32, i32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Flags<i32, i32, i32>, allocator<Flags<i32, i32, i32>>>) {
        vector::<Flags<i32, i32, i32>, allocator<Flags<i32, i32, i32>>>::destroy(this)
    }
}

impl rt::Destroy for vector<SharedFlag, allocator<SharedFlag>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SharedFlag, allocator<SharedFlag>>) {
        vector::<SharedFlag, allocator<SharedFlag>>::destroy(this)
    }
}

impl rt::Destroy for vector<ThreadId, allocator<ThreadId>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ThreadId, allocator<ThreadId>>) {
        vector::<ThreadId, allocator<ThreadId>>::destroy(this)
    }
}

impl rt::Destroy for vector<TestClass1, allocator<TestClass1>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TestClass1, allocator<TestClass1>>) {
        vector::<TestClass1, allocator<TestClass1>>::destroy(this)
    }
}

impl rt::Destroy for vector<Location, allocator<Location>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Location, allocator<Location>>) {
        vector::<Location, allocator<Location>>::destroy(this)
    }
}

impl rt::Destroy for vector<ScopeIteratorScopeType, allocator<ScopeIteratorScopeType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ScopeIteratorScopeType, allocator<ScopeIteratorScopeType>>) {
        vector::<ScopeIteratorScopeType, allocator<ScopeIteratorScopeType>>::destroy(this)
    }
}

impl rt::Destroy for vector<ObjectRequest, allocator<ObjectRequest>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ObjectRequest, allocator<ObjectRequest>>) {
        vector::<ObjectRequest, allocator<ObjectRequest>>::destroy(this)
    }
}

impl rt::Destroy for vector<SnapshotScopeId, allocator<SnapshotScopeId>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SnapshotScopeId, allocator<SnapshotScopeId>>) {
        vector::<SnapshotScopeId, allocator<SnapshotScopeId>>::destroy(this)
    }
}

impl rt::Destroy for vector<*mut SnapshotSourceScopeData, allocator<*mut SnapshotSourceScopeData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut SnapshotSourceScopeData, allocator<*mut SnapshotSourceScopeData>>) {
        vector::<*mut SnapshotSourceScopeData, allocator<*mut SnapshotSourceScopeData>>::destroy(this)
    }
}

impl rt::Destroy for vector<SnapshotSourceScopeData, allocator<SnapshotSourceScopeData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SnapshotSourceScopeData, allocator<SnapshotSourceScopeData>>) {
        vector::<SnapshotSourceScopeData, allocator<SnapshotSourceScopeData>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<FlagAndName, allocator<FlagAndName>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<FlagAndName, allocator<FlagAndName>>) {
        vector::<FlagAndName, allocator<FlagAndName>>::destroy(this)
    }
}

impl rt::Destroy for vector<Float32, allocator<Float32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Float32, allocator<Float32>>) {
        vector::<Float32, allocator<Float32>>::destroy(this)
    }
}

impl rt::Destroy for VectorFixedArrayHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFixedArrayHandle) { VectorFixedArrayHandle::destroy(this) }
}

impl rt::Destroy for VectorHeapNumberHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorHeapNumberHandle) { VectorHeapNumberHandle::destroy(this) }
}

impl rt::Destroy for VectorJSArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorJSArray) { VectorJSArray::destroy(this) }
}

impl rt::Destroy for VectorMapHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorMapHandle) { VectorMapHandle::destroy(this) }
}

impl rt::Destroy for VectorStringHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringHandle) { VectorStringHandle::destroy(this) }
}

impl rt::Destroy for VectorWasmExportedFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmExportedFunction) { VectorWasmExportedFunction::destroy(this) }
}

impl rt::Destroy for vector<MicrotaskQueueTestConfig, allocator<MicrotaskQueueTestConfig>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MicrotaskQueueTestConfig, allocator<MicrotaskQueueTestConfig>>) {
        vector::<MicrotaskQueueTestConfig, allocator<MicrotaskQueueTestConfig>>::destroy(this)
    }
}

impl rt::Destroy for vector<*mut ParkedThread, allocator<*mut ParkedThread>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut ParkedThread, allocator<*mut ParkedThread>>) {
        vector::<*mut ParkedThread, allocator<*mut ParkedThread>>::destroy(this)
    }
}

impl rt::Destroy for vector<PositionTableEntry, allocator<PositionTableEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PositionTableEntry, allocator<PositionTableEntry>>) {
        vector::<PositionTableEntry, allocator<PositionTableEntry>>::destroy(this)
    }
}

impl rt::Destroy for vector<PropertyDetails, allocator<PropertyDetails>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PropertyDetails, allocator<PropertyDetails>>) {
        vector::<PropertyDetails, allocator<PropertyDetails>>::destroy(this)
    }
}

impl rt::Destroy for vector<*mut RunningThread, allocator<*mut RunningThread>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut RunningThread, allocator<*mut RunningThread>>) {
        vector::<*mut RunningThread, allocator<*mut RunningThread>>::destroy(this)
    }
}

impl rt::Destroy for vector<FunctionId, allocator<FunctionId>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<FunctionId, allocator<FunctionId>>) {
        vector::<FunctionId, allocator<FunctionId>>::destroy(this)
    }
}

impl rt::Destroy for vector<*mut Segment, allocator<*mut Segment>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Segment, allocator<*mut Segment>>) {
        vector::<*mut Segment, allocator<*mut Segment>>::destroy(this)
    }
}

impl rt::Destroy for vector<SegmentedTableBaseSegmentBase, allocator<SegmentedTableBaseSegmentBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SegmentedTableBaseSegmentBase, allocator<SegmentedTableBaseSegmentBase>>) {
        vector::<SegmentedTableBaseSegmentBase, allocator<SegmentedTableBaseSegmentBase>>::destroy(this)
    }
}

impl rt::Destroy for vector<Simd128, allocator<Simd128>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Simd128, allocator<Simd128>>) {
        vector::<Simd128, allocator<Simd128>>::destroy(this)
    }
}

impl rt::Destroy for VectorFixedArrayTagged {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFixedArrayTagged) { VectorFixedArrayTagged::destroy(this) }
}

impl rt::Destroy for vector<TaggedObject, allocator<TaggedObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TaggedObject, allocator<TaggedObject>>) {
        vector::<TaggedObject, allocator<TaggedObject>>::destroy(this)
    }
}

impl rt::Destroy for vector<TokenValue, allocator<TokenValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TokenValue, allocator<TokenValue>>) {
        vector::<TokenValue, allocator<TokenValue>>::destroy(this)
    }
}

impl rt::Destroy for vector<WasmCodePointer, allocator<WasmCodePointer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<WasmCodePointer, allocator<WasmCodePointer>>) {
        vector::<WasmCodePointer, allocator<WasmCodePointer>>::destroy(this)
    }
}

impl rt::Destroy for vector<AllocatedOperand, allocator<AllocatedOperand>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<AllocatedOperand, allocator<AllocatedOperand>>) {
        vector::<AllocatedOperand, allocator<AllocatedOperand>>::destroy(this)
    }
}

impl rt::Destroy for vector<ConstantOperand, allocator<ConstantOperand>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ConstantOperand, allocator<ConstantOperand>>) {
        vector::<ConstantOperand, allocator<ConstantOperand>>::destroy(this)
    }
}

impl rt::Destroy for vector<InstructionOperand, allocator<InstructionOperand>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<InstructionOperand, allocator<InstructionOperand>>) {
        vector::<InstructionOperand, allocator<InstructionOperand>>::destroy(this)
    }
}

impl rt::Destroy for VectorI32PersistentMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32PersistentMap) { VectorI32PersistentMap::destroy(this) }
}

impl rt::Destroy for vector<WriteBarrierKind, allocator<WriteBarrierKind>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<WriteBarrierKind, allocator<WriteBarrierKind>>) {
        vector::<WriteBarrierKind, allocator<WriteBarrierKind>>::destroy(this)
    }
}

impl rt::Destroy for vector<*mut graph::Block, allocator<*mut graph::Block>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut graph::Block, allocator<*mut graph::Block>>) {
        vector::<*mut graph::Block, allocator<*mut graph::Block>>::destroy(this)
    }
}

impl rt::Destroy for vector<*mut Node, allocator<*mut Node>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Node, allocator<*mut Node>>) {
        vector::<*mut Node, allocator<*mut Node>>::destroy(this)
    }
}

impl rt::Destroy for vector<*mut InternalFieldData, allocator<*mut InternalFieldData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut InternalFieldData, allocator<*mut InternalFieldData>>) {
        vector::<*mut InternalFieldData, allocator<*mut InternalFieldData>>::destroy(this)
    }
}

impl rt::Destroy for vector<DebugSideTableEntry, allocator<DebugSideTableEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<DebugSideTableEntry, allocator<DebugSideTableEntry>>) {
        vector::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<AddressType, allocator<AddressType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<AddressType, allocator<AddressType>>) {
        vector::<AddressType, allocator<AddressType>>::destroy(this)
    }
}

impl rt::Destroy for vector<CompileType, allocator<CompileType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<CompileType, allocator<CompileType>>) {
        vector::<CompileType, allocator<CompileType>>::destroy(this)
    }
}

impl rt::Destroy for vector<FuzzBinopOp, allocator<FuzzBinopOp>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>) {
        vector::<FuzzBinopOp, allocator<FuzzBinopOp>>::destroy(this)
    }
}

impl rt::Destroy for vector<FuzzExtMulPairwiseTree, allocator<FuzzExtMulPairwiseTree>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<FuzzExtMulPairwiseTree, allocator<FuzzExtMulPairwiseTree>>) {
        vector::<FuzzExtMulPairwiseTree, allocator<FuzzExtMulPairwiseTree>>::destroy(this)
    }
}

impl rt::Destroy for vector<Nullability, allocator<Nullability>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Nullability, allocator<Nullability>>) {
        vector::<Nullability, allocator<Nullability>>::destroy(this)
    }
}

impl rt::Destroy for vector<RefTypeKind, allocator<RefTypeKind>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<RefTypeKind, allocator<RefTypeKind>>) {
        vector::<RefTypeKind, allocator<RefTypeKind>>::destroy(this)
    }
}

impl rt::Destroy for vector<TrapHandlerStyle, allocator<TrapHandlerStyle>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TrapHandlerStyle, allocator<TrapHandlerStyle>>) {
        vector::<TrapHandlerStyle, allocator<TrapHandlerStyle>>::destroy(this)
    }
}

impl rt::Destroy for vector<WasmCodeRange, allocator<WasmCodeRange>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<WasmCodeRange, allocator<WasmCodeRange>>) {
        vector::<WasmCodeRange, allocator<WasmCodeRange>>::destroy(this)
    }
}

impl rt::Destroy for vector<ArrayType, allocator<ArrayType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ArrayType, allocator<ArrayType>>) {
        vector::<ArrayType, allocator<ArrayType>>::destroy(this)
    }
}

impl rt::Destroy for vector<FieldType, allocator<FieldType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<FieldType, allocator<FieldType>>) {
        vector::<FieldType, allocator<FieldType>>::destroy(this)
    }
}

impl rt::Destroy for vector<FunctionType, allocator<FunctionType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<FunctionType, allocator<FunctionType>>) {
        vector::<FunctionType, allocator<FunctionType>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<Module, allocator<Module>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Module, allocator<Module>>) {
        vector::<Module, allocator<Module>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<NumType, allocator<NumType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<NumType, allocator<NumType>>) {
        vector::<NumType, allocator<NumType>>::destroy(this)
    }
}

impl rt::Destroy for vector<RecursionGroup, allocator<RecursionGroup>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<RecursionGroup, allocator<RecursionGroup>>) {
        vector::<RecursionGroup, allocator<RecursionGroup>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<RefType, allocator<RefType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<RefType, allocator<RefType>>) {
        vector::<RefType, allocator<RefType>>::destroy(this)
    }
}

impl rt::Destroy for vector<StructType, allocator<StructType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<StructType, allocator<StructType>>) {
        vector::<StructType, allocator<StructType>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<SubType, allocator<SubType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SubType, allocator<SubType>>) {
        vector::<SubType, allocator<SubType>>::destroy_2(this)
    }
}

impl rt::Destroy for vector<ValType, allocator<ValType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ValType, allocator<ValType>>) {
        vector::<ValType, allocator<ValType>>::destroy(this)
    }
}

impl rt::Destroy for vector<EnvelopeEncoder, allocator<EnvelopeEncoder>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<EnvelopeEncoder, allocator<EnvelopeEncoder>>) {
        vector::<EnvelopeEncoder, allocator<EnvelopeEncoder>>::destroy(this)
    }
}

impl rt::Destroy for vector<*mut rt::c_void, allocator<*mut rt::c_void>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut rt::c_void, allocator<*mut rt::c_void>>) {
        vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::destroy(this)
    }
}

impl VectorObjectTracedReference {
    #[inline]
    pub unsafe fn reserve_object(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::scoped!(
                __split_buffer<TracedReference<Object>>,
                v = __split_buffer::<TracedReference<Object>>::new(
                    __n,
                    Self::size(this),
                    *VectorLayoutObjectTracedReference::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            VectorLayoutObjectTracedReference::__relocate_split_buffer_8(&raw mut (*this).__layout, &raw mut v);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_isolate(
        this: *mut Self,
        __args: *mut Isolate,
        __args_2: Local<Object>,
    ) -> *mut TracedReference<Object> {
        rt::scoped!(
            __split_buffer<TracedReference<Object>>,
            v = __split_buffer::<TracedReference<Object>>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutObjectTracedReference::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutObjectTracedReference::end(&raw mut v.base);
        allocator_traits::<allocator<TracedReference<Object>>>::construct_ptr_ref::<
            allocator<TracedReference<Object>>,
            TracedReference<Object>,
            *mut Isolate,
            Local<Object>,
            *mut Isolate,
            *mut Local<Object>,
        >(*VectorLayoutObjectTracedReference::__alloc_mut(&raw mut (*this).__layout), end, __args, __args_2);
        end = end.add(1);
        SplitBufferSizeLayoutObjectTracedReference::__set_sentinel(&raw mut v.base, end);
        VectorLayoutObjectTracedReference::__relocate_split_buffer_8(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_isolate(
        this: *mut Self,
        __args: *mut Isolate,
        __args_2: Local<Object>,
    ) -> *mut TracedReference<Object> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<TracedReference<Object>>>::construct_ptr_ref::<
                allocator<TracedReference<Object>>,
                TracedReference<Object>,
                *mut Isolate,
                Local<Object>,
                *mut Isolate,
                *mut Local<Object>,
            >(
                *VectorLayoutObjectTracedReference::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutObjectTracedReference::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
                __args_2,
            );
            VectorLayoutObjectTracedReference::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_isolate(this, __args, __args_2);
        }
        VectorLayoutObjectTracedReference::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorEphemeronKey {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ephemeron_key(
        this: *mut Self,
        __args: *mut *mut EphemeronKey,
    ) -> *mut BasicPersistent<EphemeronKey, StrongPersistentPolicy> {
        rt::scoped!(
            __split_buffer<BasicPersistent<EphemeronKey, StrongPersistentPolicy>>,
            v = __split_buffer::<BasicPersistent<EphemeronKey, StrongPersistentPolicy>>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutEphemeronKey::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutEphemeronKey::end(&raw mut v.base);
        allocator_traits::<allocator<BasicPersistent<EphemeronKey, StrongPersistentPolicy>>>::construct_allocator_14::<
            *mut EphemeronKey,
            *mut *mut EphemeronKey,
        >(*VectorLayoutEphemeronKey::__alloc_mut(&raw mut (*this).__layout), end, *__args);
        end = end.add(1);
        SplitBufferSizeLayoutEphemeronKey::__set_sentinel(&raw mut v.base, end);
        VectorLayoutEphemeronKey::__relocate_split_buffer_5(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_ephemeron_key(
        this: *mut Self,
        __args: *mut *mut EphemeronKey,
    ) -> *mut BasicPersistent<EphemeronKey, StrongPersistentPolicy> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<BasicPersistent<EphemeronKey, StrongPersistentPolicy>>>::construct_allocator_14::<*mut EphemeronKey, *mut *mut EphemeronKey>(*VectorLayoutEphemeronKey::__alloc_mut(&raw mut (*this).__layout), VectorLayoutEphemeronKey::__end_ptr_mut(&raw mut (*this).__layout), *__args);
            VectorLayoutEphemeronKey::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_ephemeron_key(this, __args);
        }
        VectorLayoutEphemeronKey::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<IRObject, allocator<IRObject>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ir_object(this: *mut Self, __args: *mut IRObject) -> *mut IRObject {
        rt::scoped!(
            __split_buffer<IRObject>,
            v = __split_buffer::<IRObject>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<IRObject, allocator<IRObject>>::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<__split_buffer<IRObject>, IRObject>::end(&raw mut v.base);
        allocator_traits::<allocator<IRObject>>::construct_allocator_11(
            *__vector_layout::<IRObject, allocator<IRObject>>::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<IRObject>, IRObject>::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<IRObject, allocator<IRObject>>::__relocate_split_buffer_2(
            &raw mut (*this).__layout,
            &raw mut v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_ir_object(this: *mut Self, __args: *mut IRObject) -> *mut IRObject {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<IRObject>>::construct_allocator_11(
                *__vector_layout::<IRObject, allocator<IRObject>>::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::<IRObject, allocator<IRObject>>::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::<IRObject, allocator<IRObject>>::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_ir_object(this, __args);
        }
        __vector_layout::<IRObject, allocator<IRObject>>::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_basic_string(
        this: *mut Self,
        __args: *mut string,
    ) -> *mut TupleStringBasicStringI8 {
        rt::scoped!(
            __split_buffer<TupleStringBasicStringI8>,
            v = __split_buffer::<TupleStringBasicStringI8>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>::__alloc_mut(
                    &raw mut (*this).__layout
                )
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end =
            __split_buffer_size_layout::<__split_buffer<TupleStringBasicStringI8>, TupleStringBasicStringI8>::end(
                &raw mut v.base,
            );
        allocator_traits::<allocator<TupleStringBasicStringI8>>::construct_allocator_13::<string, string, (), ()>(
            *__vector_layout::<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>::__alloc_mut(
                &raw mut (*this).__layout,
            ),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<TupleStringBasicStringI8>, TupleStringBasicStringI8>::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>::__relocate(
            &raw mut (*this).__layout,
            &raw mut v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_basic_string(
        this: *mut Self,
        __args: *mut string,
    ) -> *mut TupleStringBasicStringI8 {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<TupleStringBasicStringI8>>::construct_allocator_13::<string, string, (), ()>(
                *__vector_layout::<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>::__alloc_mut(
                    &raw mut (*this).__layout,
                ),
                __vector_layout::<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>::__end_ptr_mut(
                    &raw mut (*this).__layout,
                ),
                __args,
            );
            __vector_layout::<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>::__change_size(
                &raw mut (*this).__layout,
                1,
            );
        } else {
            Self::__emplace_back_slow_path_string_basic_string(this, __args);
        }
        __vector_layout::<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>::__end_ptr_mut(
            &raw mut (*this).__layout,
        )
        .sub(1)
    }
}

impl VectorCustomSpaceBase {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_compactable_custom_space_3(
        this: *mut Self,
        __args: *mut unique_ptr<CompactableCustomSpace, default_delete<CompactableCustomSpace>>,
    ) -> *mut unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>> {
        rt::scoped!(
            __split_buffer<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>,
            v = __split_buffer::<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutCustomSpaceBase::end(&raw mut v.base);
        AllocatorTraitsCustomSpaceBase::construct_custom_space_base_compactable_custom_space_2(
            *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutCustomSpaceBase::__set_sentinel(&raw mut v.base, end);
        VectorLayoutCustomSpaceBase::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_compactable_custom_space(
        this: *mut Self,
        __args: *mut unique_ptr<
            compactor_unittest::CompactableCustomSpace,
            default_delete<compactor_unittest::CompactableCustomSpace>,
        >,
    ) -> *mut unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>> {
        rt::scoped!(
            __split_buffer<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>,
            v = __split_buffer::<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutCustomSpaceBase::end(&raw mut v.base);
        AllocatorTraitsCustomSpaceBase::construct_custom_space_base_compactable_custom_space(
            *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutCustomSpaceBase::__set_sentinel(&raw mut v.base, end);
        VectorLayoutCustomSpaceBase::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_compactable_custom_space_2(
        this: *mut Self,
        __args: *mut unique_ptr<
            custom_spaces_unittest::CompactableCustomSpace,
            default_delete<custom_spaces_unittest::CompactableCustomSpace>,
        >,
    ) -> *mut unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>> {
        rt::scoped!(
            __split_buffer<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>,
            v = __split_buffer::<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutCustomSpaceBase::end(&raw mut v.base);
        AllocatorTraitsCustomSpaceBase::construct_custom_space_base_compactable_custom_space_3(
            *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutCustomSpaceBase::__set_sentinel(&raw mut v.base, end);
        VectorLayoutCustomSpaceBase::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_compactable_custom_space_for_sampler(
        this: *mut Self,
        __args: *mut unique_ptr<CompactableCustomSpaceForSampler, default_delete<CompactableCustomSpaceForSampler>>,
    ) -> *mut unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>> {
        rt::scoped!(
            __split_buffer<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>,
            v = __split_buffer::<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutCustomSpaceBase::end(&raw mut v.base);
        AllocatorTraitsCustomSpaceBase::construct_custom_space_base_compactable_custom_space_for_sampler(
            *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutCustomSpaceBase::__set_sentinel(&raw mut v.base, end);
        VectorLayoutCustomSpaceBase::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_custom_space1(
        this: *mut Self,
        __args: *mut unique_ptr<CustomSpace1, default_delete<CustomSpace1>>,
    ) -> *mut unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>> {
        rt::scoped!(
            __split_buffer<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>,
            v = __split_buffer::<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutCustomSpaceBase::end(&raw mut v.base);
        AllocatorTraitsCustomSpaceBase::construct_custom_space_base_custom_space1(
            *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutCustomSpaceBase::__set_sentinel(&raw mut v.base, end);
        VectorLayoutCustomSpaceBase::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_custom_space2(
        this: *mut Self,
        __args: *mut unique_ptr<CustomSpace2, default_delete<CustomSpace2>>,
    ) -> *mut unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>> {
        rt::scoped!(
            __split_buffer<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>,
            v = __split_buffer::<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutCustomSpaceBase::end(&raw mut v.base);
        AllocatorTraitsCustomSpaceBase::construct_custom_space_base_custom_space2(
            *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutCustomSpaceBase::__set_sentinel(&raw mut v.base, end);
        VectorLayoutCustomSpaceBase::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_custom_space_for_test(
        this: *mut Self,
        __args: *mut unique_ptr<CustomSpaceForTest, default_delete<CustomSpaceForTest>>,
    ) -> *mut unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>> {
        rt::scoped!(
            __split_buffer<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>,
            v = __split_buffer::<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutCustomSpaceBase::end(&raw mut v.base);
        AllocatorTraitsCustomSpaceBase::construct_custom_space_base_custom_space_for_test(
            *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutCustomSpaceBase::__set_sentinel(&raw mut v.base, end);
        VectorLayoutCustomSpaceBase::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_default_compactable_custom_space(
        this: *mut Self,
        __args: *mut unique_ptr<DefaultCompactableCustomSpace, default_delete<DefaultCompactableCustomSpace>>,
    ) -> *mut unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>> {
        rt::scoped!(
            __split_buffer<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>,
            v = __split_buffer::<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutCustomSpaceBase::end(&raw mut v.base);
        AllocatorTraitsCustomSpaceBase::construct_custom_space_base_default_compactable_custom_space(
            *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutCustomSpaceBase::__set_sentinel(&raw mut v.base, end);
        VectorLayoutCustomSpaceBase::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_not_compactable_custom_space(
        this: *mut Self,
        __args: *mut unique_ptr<NotCompactableCustomSpace, default_delete<NotCompactableCustomSpace>>,
    ) -> *mut unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>> {
        rt::scoped!(
            __split_buffer<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>,
            v = __split_buffer::<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutCustomSpaceBase::end(&raw mut v.base);
        AllocatorTraitsCustomSpaceBase::construct_custom_space_base_not_compactable_custom_space(
            *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutCustomSpaceBase::__set_sentinel(&raw mut v.base, end);
        VectorLayoutCustomSpaceBase::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_compactable_custom_space(
        this: *mut Self,
        __args: *mut unique_ptr<CompactableCustomSpace, default_delete<CompactableCustomSpace>>,
    ) -> *mut unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>> {
        if Self::size(this) != Self::capacity(this) {
            AllocatorTraitsCustomSpaceBase::construct_custom_space_base_compactable_custom_space_2(
                *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutCustomSpaceBase::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutCustomSpaceBase::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_compactable_custom_space_3(this, __args);
        }
        VectorLayoutCustomSpaceBase::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_compactable_custom_space_3(
        this: *mut Self,
        __args: *mut unique_ptr<
            compactor_unittest::CompactableCustomSpace,
            default_delete<compactor_unittest::CompactableCustomSpace>,
        >,
    ) -> *mut unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>> {
        if Self::size(this) != Self::capacity(this) {
            AllocatorTraitsCustomSpaceBase::construct_custom_space_base_compactable_custom_space(
                *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutCustomSpaceBase::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutCustomSpaceBase::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_compactable_custom_space(this, __args);
        }
        VectorLayoutCustomSpaceBase::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_compactable_custom_space_2(
        this: *mut Self,
        __args: *mut unique_ptr<
            custom_spaces_unittest::CompactableCustomSpace,
            default_delete<custom_spaces_unittest::CompactableCustomSpace>,
        >,
    ) -> *mut unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>> {
        if Self::size(this) != Self::capacity(this) {
            AllocatorTraitsCustomSpaceBase::construct_custom_space_base_compactable_custom_space_3(
                *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutCustomSpaceBase::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutCustomSpaceBase::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_compactable_custom_space_2(this, __args);
        }
        VectorLayoutCustomSpaceBase::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_compactable_custom_space_for_sampler(
        this: *mut Self,
        __args: *mut unique_ptr<CompactableCustomSpaceForSampler, default_delete<CompactableCustomSpaceForSampler>>,
    ) -> *mut unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>> {
        if Self::size(this) != Self::capacity(this) {
            AllocatorTraitsCustomSpaceBase::construct_custom_space_base_compactable_custom_space_for_sampler(
                *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutCustomSpaceBase::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutCustomSpaceBase::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_compactable_custom_space_for_sampler(this, __args);
        }
        VectorLayoutCustomSpaceBase::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_custom_space1(
        this: *mut Self,
        __args: *mut unique_ptr<CustomSpace1, default_delete<CustomSpace1>>,
    ) -> *mut unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>> {
        if Self::size(this) != Self::capacity(this) {
            AllocatorTraitsCustomSpaceBase::construct_custom_space_base_custom_space1(
                *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutCustomSpaceBase::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutCustomSpaceBase::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_custom_space1(this, __args);
        }
        VectorLayoutCustomSpaceBase::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_custom_space2(
        this: *mut Self,
        __args: *mut unique_ptr<CustomSpace2, default_delete<CustomSpace2>>,
    ) -> *mut unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>> {
        if Self::size(this) != Self::capacity(this) {
            AllocatorTraitsCustomSpaceBase::construct_custom_space_base_custom_space2(
                *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutCustomSpaceBase::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutCustomSpaceBase::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_custom_space2(this, __args);
        }
        VectorLayoutCustomSpaceBase::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_custom_space_for_test(
        this: *mut Self,
        __args: *mut unique_ptr<CustomSpaceForTest, default_delete<CustomSpaceForTest>>,
    ) -> *mut unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>> {
        if Self::size(this) != Self::capacity(this) {
            AllocatorTraitsCustomSpaceBase::construct_custom_space_base_custom_space_for_test(
                *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutCustomSpaceBase::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutCustomSpaceBase::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_custom_space_for_test(this, __args);
        }
        VectorLayoutCustomSpaceBase::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_default_compactable_custom_space(
        this: *mut Self,
        __args: *mut unique_ptr<DefaultCompactableCustomSpace, default_delete<DefaultCompactableCustomSpace>>,
    ) -> *mut unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>> {
        if Self::size(this) != Self::capacity(this) {
            AllocatorTraitsCustomSpaceBase::construct_custom_space_base_default_compactable_custom_space(
                *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutCustomSpaceBase::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutCustomSpaceBase::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_default_compactable_custom_space(this, __args);
        }
        VectorLayoutCustomSpaceBase::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_not_compactable_custom_space(
        this: *mut Self,
        __args: *mut unique_ptr<NotCompactableCustomSpace, default_delete<NotCompactableCustomSpace>>,
    ) -> *mut unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>> {
        if Self::size(this) != Self::capacity(this) {
            AllocatorTraitsCustomSpaceBase::construct_custom_space_base_not_compactable_custom_space(
                *VectorLayoutCustomSpaceBase::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutCustomSpaceBase::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutCustomSpaceBase::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_not_compactable_custom_space(this, __args);
        }
        VectorLayoutCustomSpaceBase::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorI32PersistentMap {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_zone(this: *mut Self, __args: *mut Zone) -> *mut PersistentMapI32<i32> {
        rt::scoped!(
            __split_buffer<PersistentMapI32<i32>>,
            v = __split_buffer::<PersistentMapI32<i32>>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutI32PersistentMap::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = SplitBufferSizeLayoutI32PersistentMap::end(&raw mut v.base);
        allocator_traits::<allocator<PersistentMapI32<i32>>>::construct_i32_2(
            *VectorLayoutI32PersistentMap::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutI32PersistentMap::__set_sentinel(&raw mut v.base, end);
        VectorLayoutI32PersistentMap::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_zone(this: *mut Self, __args: *mut Zone) -> *mut PersistentMapI32<i32> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<PersistentMapI32<i32>>>::construct_i32_2(
                *VectorLayoutI32PersistentMap::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutI32PersistentMap::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutI32PersistentMap::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_zone(this, __args);
        }
        VectorLayoutI32PersistentMap::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<DebugSideTableEntry, allocator<DebugSideTableEntry>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i32(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut vector<EntryValue, allocator<EntryValue>>,
    ) -> *mut DebugSideTableEntry {
        rt::scoped!(
            __split_buffer<DebugSideTableEntry>,
            v = __split_buffer::<DebugSideTableEntry>::new(
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::__alloc_mut(
                    &raw mut (*this).__layout
                )
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout::<__split_buffer<DebugSideTableEntry>, DebugSideTableEntry>::end(
            &raw mut v.base,
        );
        allocator_traits::<allocator<DebugSideTableEntry>>::construct_ptr_allocator::<
            i32,
            vector<EntryValue, allocator<EntryValue>>,
            i32,
            vector<EntryValue, allocator<EntryValue>>,
        >(
            *__vector_layout::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::__alloc_mut(
                &raw mut (*this).__layout,
            ),
            end,
            *__args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<DebugSideTableEntry>, DebugSideTableEntry>::__set_sentinel(
            &raw mut v.base,
            end,
        );
        __vector_layout::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::__relocate_split_buffer(
            &raw mut (*this).__layout,
            &raw mut v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i32(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut vector<EntryValue, allocator<EntryValue>>,
    ) -> *mut DebugSideTableEntry {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<DebugSideTableEntry>>::construct_ptr_allocator::<
                i32,
                vector<EntryValue, allocator<EntryValue>>,
                i32,
                vector<EntryValue, allocator<EntryValue>>,
            >(
                *__vector_layout::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::__alloc_mut(
                    &raw mut (*this).__layout,
                ),
                __vector_layout::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::__end_ptr_mut(
                    &raw mut (*this).__layout,
                ),
                *__args,
                __args_2,
            );
            __vector_layout::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::__change_size(
                &raw mut (*this).__layout,
                1,
            );
        } else {
            Self::__emplace_back_slow_path_i32(this, __args, __args_2);
        }
        __vector_layout::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::__end_ptr_mut(&raw mut (*this).__layout)
            .sub(1)
    }
}

impl VectorBool {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __bit_iterator<Self, true> { Self::__make_iter(this, 0) }

    #[inline]
    pub unsafe fn end(this: *const Self) -> __bit_iterator<Self, true> { Self::__make_iter(this, (*this).__size) }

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
            Self::__construct_at_end_vector(this, __first, __last, __n);
        }
        __exception_guard_noexceptions::<vector_destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __make_iter(this: *const Self, __pos: usize) -> __bit_iterator<Self, true> {
        <__bit_iterator<Self, true>>::new((*this).__begin.add(__pos / 64), (__pos % 64) as u32)
    }

    #[inline]
    pub unsafe fn __construct_at_end_ptr(this: *mut Self, __first: *const bool, __last: *const bool, __n: usize) {
        __copy::<*const bool, __bit_iterator<Self, false, *mut usize>, ()>(__first, __last, Self::end_mut(this));
        (*this).__size = (*this).__size.wrapping_add(__n);
        // Ensure uninitialized leading bits in the last word are set to zero
        if Self::end_mut(this).__ctz != 0 {
            fill_n::<__bit_iterator<Self, false, *mut usize>, u32, i32>(
                Self::end_mut(this),
                64u32.wrapping_sub(Self::end_mut(this).__ctz),
                &0,
            );
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_vector(
        this: *mut Self,
        __first: __bit_iterator<Self, true>,
        __last: __bit_iterator<Self, true>,
        __n: usize,
    ) {
        __copy_2::<
            __bit_iterator<Self, true>,
            __bit_iterator<Self, false, *mut usize>,
            SpecializedAlgorithmCopy,
            UnwrapIterImplFalse<__bit_iterator<Self, true>>,
        >(__first, __last, Self::end_mut(this));
        (*this).__size = (*this).__size.wrapping_add(__n);
        // Ensure uninitialized leading bits in the last word are set to zero
        if Self::end_mut(this).__ctz != 0 {
            fill_n::<__bit_iterator<Self, false, *mut usize>, u32, i32>(
                Self::end_mut(this),
                64u32.wrapping_sub(Self::end_mut(this).__ctz),
                &0,
            );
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
            Self::__construct_at_end_ptr(this, __il.begin(), __il.end(), n);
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
