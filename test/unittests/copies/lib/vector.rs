//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/layout.h, third_party/libc++/src/include/__vector/vector.h, third_party/libc++/src/include/__vector/vector_bool.h

use std::marker::PhantomData;
use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec, OpKind,
    SourceModuleSpec, StmtSpec, SyntheticModuleKind, ThenExportSpec, ThenSettleKind, WrapperKind,
};
use crate::imports::{__libcpp_verbose_abort, assign_move_value};
use crate::include::cppgc::internal::pointer_policies::{NoWriteBarrierPolicy, StrongPersistentPolicy};
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_internal::StrongRootAllocator;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_script::FlexibleExternalSourceStreamChunk;
use crate::include::v8_traced_handle::TracedReference;
use crate::include::v8_unwinder::MemoryRange;
use crate::include::v8_wasm::CompiledWasmModule;
use crate::lib::absl::flags::parse::UnrecognizedFlag;
use crate::lib::absl::strings::internal::str_split_internal::raw_view;
use crate::lib::algorithm::{UnwrapIterImplFalse, __copy, __copy_3, copy_n_usize, fill_n, move_backward_ptr};
use crate::lib::bit_reference::{__bit_iterator, __specialized_algorithm_2};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, distance, next, sub_wrap_iter};
use crate::lib::json::value::Value;
use crate::lib::list::{__list_node, list};
use crate::lib::map::{MapI32I32Allocator, MapValueString};
use crate::lib::memory::{
    AllocatorTraitsElementOfImplCorpusTypeList, AllocatorTraitsU32UniquePtr, __temp_value, allocator, allocator_traits,
};
use crate::lib::optional::OptionalASTNode;
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::split_buffer::__split_buffer;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleI32I32U8, TupleI32I32U8Allocator, TupleSimd128ArraySimd128, TupleStringBasicStringFlagsU16,
    TupleStringBasicStringFlagsU8, TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128, tuple_1_2,
};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{
    PairI32Vector, PairU8SpanTestObject, __exception_guard_noexceptions, __exchange_ptr, __exchange_usize,
    __make_exception_guard,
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
    VectorConstructTransactionHeapEntry, VectorConstructTransactionI16Array,
    VectorConstructTransactionI32ArrayAllocator, VectorConstructTransactionI32ArrayTuple,
    VectorConstructTransactionI32ListAllocator, VectorConstructTransactionI32ListTuple,
    VectorConstructTransactionI32Map, VectorConstructTransactionI32Optional,
    VectorConstructTransactionI32PersistentMap, VectorConstructTransactionI32RecyclingZoneAllocator,
    VectorConstructTransactionI32Tuple, VectorConstructTransactionI32TupleI32,
    VectorConstructTransactionI32TupleI32Tuple, VectorConstructTransactionI32TupleU8,
    VectorConstructTransactionI32VectorAllocator, VectorConstructTransactionI32VectorDictionaryEntry,
    VectorConstructTransactionI32VectorPair, VectorConstructTransactionI32VectorTuple,
    VectorConstructTransactionI8Array, VectorConstructTransactionI8ListTuple, VectorConstructTransactionI8ListVariant,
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
    VectorConstructTransactionZoneIntAllocator, VectorConsumeCodeCacheTask, VectorDeserializeThread,
    VectorDestroyVectorElementOfImplCorpusTypeAllocatorList, VectorDestroyVectorI32Map, VectorDestroyVectorStringMap,
    VectorDestroyVectorUsizeStrongRootAllocator, VectorDestroyVectorZoneIntAllocator, VectorDriverActionSpec,
    VectorEdgeSpec, VectorElementOfImplCorpusTypeList, VectorEphemeronKey, VectorF32_16, VectorF32_8, VectorF64Array,
    VectorF64Pair, VectorFieldType, VectorFixedArrayHandle, VectorFixedArrayTagged, VectorFunction, VectorFunctionType,
    VectorFuzzBinopOp, VectorGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy,
    VectorGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy, VectorGCedBasicMember,
    VectorGCedBasicPersistent131072, VectorGCedBasicPersistent240, VectorGCedBasicPersistent8,
    VectorGCedBasicPersistentGCedStrongPersistentPolicy, VectorGCedBasicPersistentGCedWeakPersistentPolicy,
    VectorGenericKind, VectorHeapNumberHandle, VectorI16, VectorI32Array, VectorI32DictionaryEntry, VectorI32Matcher,
    VectorI32Optional, VectorI32PersistentMapBadHash, VectorI32PersistentMapI32, VectorI8Array32,
    VectorIdentityMapOnClientThread, VectorInfiniteLooperThread, VectorIsolateAllocatingThread, VectorJSArray,
    VectorLargeObjectConcurrentAllocationThread, VectorLastEdgeAndCounter, VectorLayoutElementOfImplCorpusTypeList,
    VectorMapHandle, VectorMergeThread, VectorModuleGlobal, VectorModuleVector, VectorMutexTestThread,
    VectorNodeMatcher, VectorNodeMatcher_2, VectorObjectTracedReference, VectorPostingThread, VectorRecursionGroup,
    VectorSharedFixedArrayAllocationThread, VectorSharedLargeOldSpaceAllocationThread,
    VectorSharedMapSpaceAllocationThread, VectorSharedOldSpaceAllocationThread,
    VectorSharedTrustedLargeObjectSpaceAllocationThread, VectorSharedTrustedSpaceAllocationThread, VectorSimd128_2,
    VectorSimd128_3, VectorSimd128_4, VectorSourceModuleSpec, VectorStmtSpec, VectorStrTupleI32,
    VectorStringDictionaryEntry, VectorStringHandle, VectorStringHasSubstrMatcher, VectorStringLocal,
    VectorStringPairByteSize, VectorStringPairUsize, VectorStringPairValue, VectorSubType, VectorSyntheticModuleKind,
    VectorTestingAssemblerBuffer, VectorTrustedToSharedTrustedPointerOnClient, VectorTryAbortResult, VectorU16Array,
    VectorU16DictionaryEntry, VectorU32Matcher, VectorU32UniquePtr, VectorU8Array16, VectorU8Array32,
    VectorU8DictionaryEntry, VectorU8Matcher, VectorU8PairU8, VectorU8UniquePtr, VectorU8Vector, VectorUsizeArray12,
    VectorUsizeArray4, VectorUsizeArray8, VectorUsizePairI32, VectorValType, VectorValueVector,
    VectorWasmExportedFunction, VectorWasmOpcode, __vector_layout, __vector_layout_2, vector, vector_2,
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
use crate::src::compiler::turboshaft::graph;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::vector::{VectorBool, vector_destroy_vector};
use crate::src::debug::debug_interface::ScopeIteratorScopeType;
use crate::src::debug::interface_types::Location;
use crate::src::heap::heap::StrongRootAllocatorUsize;
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::tagged::TaggedObject;
use crate::src::parsing::token::TokenValue;
use crate::src::profiler::heap_snapshot_generator::HeapGraphEdge;
use crate::src::regexp::regexp_nodes::Node;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::segmented_table::SegmentedTableBaseSegmentBase;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{Nullability, RefTypeKind};
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_debug::EntryValue;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::zone::zone_segment::Segment;
use crate::test_::unittests::base::logging_unittest::TestClass1;
use crate::test_::unittests::copies::lib::memory::__uninitialized_allocator_copy;
use crate::test_::unittests::copies::lib::tuple::{
    TupleI32Set, TupleI32VectorI32, TupleModule, TupleModuleGraphSpec, TupleStringBasicStringI8,
    TupleStringBasicStringString, TupleWasmOpcode,
};
use crate::test_::unittests::execution::microtask_queue_unittest::MicrotaskQueueTestConfig;
use crate::test_::unittests::flags::flag_definitions_unittest::FlagAndName;
use crate::test_::unittests::heap::cppgc::free_list_unittest::Block;
use crate::test_::unittests::heap::cppgc::member_unittest::GCed;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::EphemeronKey;
use crate::test_::unittests::heap::heap_unittest::{GenerationLimit, OldLimit, YoungLimit};
use crate::test_::unittests::heap::inner_pointer_resolution_unittest::ObjectRequest;
use crate::test_::unittests::heap::safepoint_unittest::{ParkedThread, RunningThread};
use crate::test_::unittests::heap::strong_root_allocator_unittest::StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
use crate::test_::unittests::snapshot::serialize_unittest::InternalFieldData;
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::trap_handler_native_unittest::TrapHandlerStyle;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
};
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    LastEdgeAndCounter, RegexpDFAEdge, RegexpDFAState,
};
use crate::third_party::fuzztest::src::fuzztest::internal::io::FilePathAndData;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTestFuzzerImplInput;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::inspector_protocol::crdtp::cbor::EnvelopeEncoder;
use crate::third_party::inspector_protocol::crdtp::cbor_test::{
    EncodeDecodeBinaryTestErrorCasesTestTestBodyTestCase, EncodeDecodeInt32TestDecodeErrorCasesTestTestBodyTestCase,
    EncodeDecodeString16TestErrorCasesTestTestBodyTestCase, EncodeDecodeString8TestErrorCasesTestTestBodyTestCase,
};
use crate::third_party::re2::src::re2::parse::Frame;
use crate::third_party::re2::src::re2::prefilter::Prefilter;
use crate::third_party::re2::src::re2::prog::ProgInst;
use crate::third_party::re2::src::re2::regexp::{Regexp, RuneRange};
use rt::{Place as _, Ptr, Text as _};

impl VectorLayoutElementOfImplCorpusTypeList {
    #[inline]
    pub unsafe fn __relocate_element_of_impl_corpus_type(
        &self,
        __buffer: Ptr<__split_buffer<list<ElementOfImplCorpusType, allocator<usize>>>>,
    ) {
        __buffer.__relocate_2::<allocator<__list_node<usize>>>(self.__begin.p(), self.__size.p(), self.__capacity.p());
    }
}

impl __vector_layout<Value, allocator<Value>> {
    #[inline]
    pub unsafe fn __relocate_with_pivot_value(
        &self,
        __buffer: Ptr<__split_buffer<Value>>,
        __pivot: Ptr<Value>,
    ) -> Ptr<Value> {
        let result =
            __buffer.__relocate_with_pivot_value(__pivot, self.__begin.p(), self.__size.p(), self.__capacity.p());
        result
    }
}

impl VectorDestroyVectorZoneIntAllocator {
    #[inline]
    pub unsafe fn call_i32(&self) {
        if !self.__vec.__layout.__begin_ptr().is_null() {
            self.__vec.clear();
        }
    }
}

impl VectorDestroyVectorElementOfImplCorpusTypeAllocatorList {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type(&self) {
        if !self.__vec.__layout.__begin_ptr_mut().is_null() {
            self.__vec.clear_element_of_impl_corpus_type();
            AllocatorTraitsElementOfImplCorpusTypeList::deallocate(
                self.__vec.__layout.__alloc_mut(),
                self.__vec.__layout.__begin_ptr_mut(),
                self.__vec.capacity(),
            );
        }
    }
}

impl VectorDestroyVectorI32Map {
    #[inline]
    pub unsafe fn call_i32_map(&self) {
        if !self.__vec.__layout.__begin_ptr_mut().is_null() {
            self.__vec.clear_i32();
            allocator_traits::<allocator<MapI32I32Allocator>>::deallocate(
                self.__vec.__layout.__alloc_mut(),
                self.__vec.__layout.__begin_ptr_mut(),
                self.__vec.capacity(),
            );
        }
    }
}

impl VectorDestroyVectorStringMap {
    #[inline]
    pub unsafe fn call_string(&self) {
        if !self.__vec.__layout.__begin_ptr_mut().is_null() {
            self.__vec.clear_string();
            allocator_traits::<allocator<MapValueString>>::deallocate(
                self.__vec.__layout.__alloc_mut(),
                self.__vec.__layout.__begin_ptr_mut(),
                self.__vec.capacity(),
            );
        }
    }
}

impl rt::Destroy for VectorConstructTransactionGenerationLimit {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionGenerationLimit) {
        VectorConstructTransactionGenerationLimit::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionValueAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionValueAllocator) {
        VectorConstructTransactionValueAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionLastEdgeAndCounterAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionLastEdgeAndCounterAllocator) {
        VectorConstructTransactionLastEdgeAndCounterAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionOldLimit {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionOldLimit) {
        VectorConstructTransactionOldLimit::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTestCase) {
        VectorConstructTransactionTestCase::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTestCase_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTestCase_2) {
        VectorConstructTransactionTestCase_2::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTestCase_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTestCase_3) {
        VectorConstructTransactionTestCase_3::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTestCase_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTestCase_4) {
        VectorConstructTransactionTestCase_4::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTestBodyWrapped {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTestBodyWrapped) {
        VectorConstructTransactionTestBodyWrapped::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionYoungLimit {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionYoungLimit) {
        VectorConstructTransactionYoungLimit::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionCustomSpaceIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCustomSpaceIndex) {
        VectorConstructTransactionCustomSpaceIndex::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy,
    ) {
        VectorConstructTransactionGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy,
    ) {
        VectorConstructTransactionGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionGCedBasicPersistentGCedStrongPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionGCedBasicPersistentGCedStrongPersistentPolicy) {
        VectorConstructTransactionGCedBasicPersistentGCedStrongPersistentPolicy::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionGCedBasicPersistentGCedWeakPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionGCedBasicPersistentGCedWeakPersistentPolicy) {
        VectorConstructTransactionGCedBasicPersistentGCedWeakPersistentPolicy::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionGCedBasicPersistent131072 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionGCedBasicPersistent131072) {
        VectorConstructTransactionGCedBasicPersistent131072::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionGCedBasicPersistent8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionGCedBasicPersistent8) {
        VectorConstructTransactionGCedBasicPersistent8::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyAllocator) {
        VectorConstructTransactionCopyableAnyAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringDictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringDictionaryEntry) {
        VectorConstructTransactionStringDictionaryEntry::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32VectorDictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32VectorDictionaryEntry) {
        VectorConstructTransactionI32VectorDictionaryEntry::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8DictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8DictionaryEntry) {
        VectorConstructTransactionU8DictionaryEntry::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionU16DictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU16DictionaryEntry) {
        VectorConstructTransactionU16DictionaryEntry::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionRegexpDFAEdgeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionRegexpDFAEdgeAllocator) {
        VectorConstructTransactionRegexpDFAEdgeAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionRegexpDFAState {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionRegexpDFAState) {
        VectorConstructTransactionRegexpDFAState::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStateTransition {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStateTransition) {
        VectorConstructTransactionStateTransition::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionASTNodeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionASTNodeAllocator) {
        VectorConstructTransactionASTNodeAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionIRObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionIRObject) {
        VectorConstructTransactionIRObject::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32RecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32RecyclingZoneAllocator) {
        VectorConstructTransactionI32RecyclingZoneAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionZoneIntAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionZoneIntAllocator) {
        VectorConstructTransactionZoneIntAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionPrefilter {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionPrefilter) {
        VectorConstructTransactionPrefilter::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionPrefilterTreeEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionPrefilterTreeEntry) {
        VectorConstructTransactionPrefilterTreeEntry::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionRegexp {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionRegexp) { VectorConstructTransactionRegexp::destroy(&*this) }
}

impl rt::Destroy for VectorConstructTransactionF64Array {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionF64Array) {
        VectorConstructTransactionF64Array::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionF32Array16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionF32Array16) {
        VectorConstructTransactionF32Array16::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionF32Array8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionF32Array8) {
        VectorConstructTransactionF32Array8::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32ArrayAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32ArrayAllocator) {
        VectorConstructTransactionI32ArrayAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI16Array {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI16Array) {
        VectorConstructTransactionI16Array::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI8Array {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8Array) {
        VectorConstructTransactionI8Array::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8Array16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8Array16) {
        VectorConstructTransactionU8Array16::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8Array32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8Array32) {
        VectorConstructTransactionU8Array32::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionUsizeArray12 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionUsizeArray12) {
        VectorConstructTransactionUsizeArray12::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionUsizeArray4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionUsizeArray4) {
        VectorConstructTransactionUsizeArray4::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionUsizeArray8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionUsizeArray8) {
        VectorConstructTransactionUsizeArray8::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionU16Array {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU16Array) {
        VectorConstructTransactionU16Array::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyListAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyListAllocator) {
        VectorConstructTransactionCopyableAnyListAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorList {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorList) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorList::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32ListAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32ListAllocator) {
        VectorConstructTransactionI32ListAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI8ListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8ListTuple) {
        VectorConstructTransactionI8ListTuple::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeListElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeListElementOfImplCorpusType) {
        VectorConstructTransactionElementOfImplCorpusTypeListElementOfImplCorpusType::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeListU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeListU8) {
        VectorConstructTransactionElementOfImplCorpusTypeListU8::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8ListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8ListTuple) {
        VectorConstructTransactionU8ListTuple::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringTupleAllocator) {
        VectorConstructTransactionStringTupleAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI8ListVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8ListVariant) {
        VectorConstructTransactionI8ListVariant::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeVariantList {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeVariantList) {
        VectorConstructTransactionElementOfImplCorpusTypeVariantList::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTupleListList {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTupleListList) {
        VectorConstructTransactionTupleListList::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTupleListVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTupleListVariant) {
        VectorConstructTransactionTupleListVariant::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8ListAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8ListAllocator) {
        VectorConstructTransactionU8ListAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionVariantListList {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionVariantListList) {
        VectorConstructTransactionVariantListList::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32Map {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32Map) { VectorConstructTransactionI32Map::destroy(&*this) }
}

impl rt::Destroy for VectorConstructTransactionI32Optional {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32Optional) {
        VectorConstructTransactionI32Optional::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStrPairStr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStrPairStr) {
        VectorConstructTransactionStrPairStr::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionUseCounterFeature {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionUseCounterFeature) {
        VectorConstructTransactionUseCounterFeature::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionF64Pair {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionF64Pair) {
        VectorConstructTransactionF64Pair::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringPairUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringPairUsize) {
        VectorConstructTransactionStringPairUsize::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringPairByteSize {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringPairByteSize) {
        VectorConstructTransactionStringPairByteSize::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32VectorPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32VectorPair) {
        VectorConstructTransactionI32VectorPair::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringHasSubstrMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringHasSubstrMatcher) {
        VectorConstructTransactionStringHasSubstrMatcher::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionBoolTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBoolTuple) {
        VectorConstructTransactionBoolTuple::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI8TupleTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8TupleTuple) {
        VectorConstructTransactionI8TupleTuple::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStrTupleI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStrTupleI32) {
        VectorConstructTransactionStrTupleI32::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionF64Tuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionF64Tuple) {
        VectorConstructTransactionF64Tuple::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAny) {
        VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAny::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyTuple) {
        VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyTuple::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyTuple_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyTuple_2) {
        VectorConstructTransactionCopyableAnyTupleAllocatorCopyableAnyTuple_2::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyTupleAllocator) {
        VectorConstructTransactionCopyableAnyTupleAllocator::destroy(&*this)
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
            &*this,
        )
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeCopyableAny {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeCopyableAny,
    ) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeCopyableAny::destroy(
            &*this,
        )
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleCopyableAny) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleCopyableAny::destroy(&*this)
    }
}

impl rt::Destroy
    for VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeElementOfImplCorpusType
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeElementOfImplCorpusType,
    ) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeElementOfImplCorpusType::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleCopyableAnyTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleCopyableAnyTuple) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleCopyableAnyTuple::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleU8ElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleU8ElementOfImplCorpusType,
    ) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleU8ElementOfImplCorpusType::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleU8U8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleU8U8) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleU8U8::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleElementOfImplCorpusType) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleElementOfImplCorpusType::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleBool) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleBool::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeU8 {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeU8,
    ) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeU8::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorTuple) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorTuple::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionASTNodeTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionASTNodeTuple) {
        VectorConstructTransactionASTNodeTuple::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32TupleI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32TupleI32) {
        VectorConstructTransactionI32TupleI32::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32TupleI32Tuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32TupleI32Tuple) {
        VectorConstructTransactionI32TupleI32Tuple::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32TupleU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32TupleU8) {
        VectorConstructTransactionI32TupleU8::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32Tuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32Tuple) {
        VectorConstructTransactionI32Tuple::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32ArrayTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32ArrayTuple) {
        VectorConstructTransactionI32ArrayTuple::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyListTuple) {
        VectorConstructTransactionCopyableAnyListTuple::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32ListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32ListTuple) {
        VectorConstructTransactionI32ListTuple::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8TupleList {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8TupleList) {
        VectorConstructTransactionU8TupleList::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringTupleTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringTupleTuple) {
        VectorConstructTransactionStringTupleTuple::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeVariantList_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeVariantList_2) {
        VectorConstructTransactionElementOfImplCorpusTypeVariantList_2::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionList {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionList) { VectorConstructTransactionList::destroy(&*this) }
}

impl rt::Destroy for VectorConstructTransactionVariantVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionVariantVariant) {
        VectorConstructTransactionVariantVariant::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8TupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8TupleAllocator) {
        VectorConstructTransactionU8TupleAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTupleTupleList {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTupleTupleList) {
        VectorConstructTransactionTupleTupleList::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringTupleCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringTupleCopyableAny) {
        VectorConstructTransactionStringTupleCopyableAny::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringTupleStringBasicString {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringTupleStringBasicString) {
        VectorConstructTransactionStringTupleStringBasicString::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringTupleStringTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringTupleStringTuple) {
        VectorConstructTransactionStringTupleStringTuple::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyTupleTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyTupleTuple) {
        VectorConstructTransactionCopyableAnyTupleTuple::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyTupleTupleTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyTupleTupleTuple) {
        VectorConstructTransactionCopyableAnyTupleTupleTuple::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeTupleTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeTupleTuple) {
        VectorConstructTransactionElementOfImplCorpusTypeTupleTuple::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTupleTupleList_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTupleTupleList_2) {
        VectorConstructTransactionTupleTupleList_2::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTupleTupleVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTupleTupleVariant) {
        VectorConstructTransactionTupleTupleVariant::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI8TupleVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8TupleVariant) {
        VectorConstructTransactionI8TupleVariant::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeTupleVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeTupleVariant) {
        VectorConstructTransactionElementOfImplCorpusTypeTupleVariant::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeVariantAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeVariantAllocator) {
        VectorConstructTransactionElementOfImplCorpusTypeVariantAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionVariantListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionVariantListTuple) {
        VectorConstructTransactionVariantListTuple::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeVariantVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeVariantVariant) {
        VectorConstructTransactionElementOfImplCorpusTypeVariantVariant::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionFlagTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFlagTuple) {
        VectorConstructTransactionFlagTuple::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32VectorTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32VectorTuple) {
        VectorConstructTransactionI32VectorTuple::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionU8Tuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU8Tuple) {
        VectorConstructTransactionU8Tuple::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionU32Tuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionU32Tuple) {
        VectorConstructTransactionU32Tuple::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionMutexTestThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionMutexTestThread) {
        VectorConstructTransactionMutexTestThread::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI8Variant {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI8Variant) {
        VectorConstructTransactionI8Variant::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyVariant) {
        VectorConstructTransactionCopyableAnyVariant::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionCopyableAnyVariantList {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCopyableAnyVariantList) {
        VectorConstructTransactionCopyableAnyVariantList::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantElementOfImplCorpusType,
    ) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantElementOfImplCorpusType::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantI32) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantI32::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantI8U8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantI8U8) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantI8U8::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantI8U16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantI8U16) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantI8U16::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantU32) {
        VectorConstructTransactionElementOfImplCorpusTypeAllocatorVariantU32::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeVariant) {
        VectorConstructTransactionElementOfImplCorpusTypeVariant::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTupleVariantElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTupleVariantElementOfImplCorpusType) {
        VectorConstructTransactionTupleVariantElementOfImplCorpusType::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTupleVariantList {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTupleVariantList) {
        VectorConstructTransactionTupleVariantList::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementOfImplCorpusTypeVariantVariant_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementOfImplCorpusTypeVariantVariant_2) {
        VectorConstructTransactionElementOfImplCorpusTypeVariantVariant_2::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionFlagAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFlagAllocator) {
        VectorConstructTransactionFlagAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionLastEdgeAndCounterVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionLastEdgeAndCounterVector) {
        VectorConstructTransactionLastEdgeAndCounterVector::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionBoolVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBoolVector) {
        VectorConstructTransactionBoolVector::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionRegexpDFAEdgeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionRegexpDFAEdgeVector) {
        VectorConstructTransactionRegexpDFAEdgeVector::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32VectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32VectorAllocator) {
        VectorConstructTransactionI32VectorAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringVector) {
        VectorConstructTransactionStringVector::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionNodeMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionNodeMatcher) {
        VectorConstructTransactionNodeMatcher::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionUsizeStrongRootAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionUsizeStrongRootAllocator) {
        VectorConstructTransactionUsizeStrongRootAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionDefaultExportKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionDefaultExportKind) {
        VectorConstructTransactionDefaultExportKind::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionDriverActionKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionDriverActionKind) {
        VectorConstructTransactionDriverActionKind::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionDriverActionSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionDriverActionSpec) {
        VectorConstructTransactionDriverActionSpec::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionEdgeKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionEdgeKind) {
        VectorConstructTransactionEdgeKind::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionEdgeSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionEdgeSpec) {
        VectorConstructTransactionEdgeSpec::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionOpKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionOpKind) { VectorConstructTransactionOpKind::destroy(&*this) }
}

impl rt::Destroy for VectorConstructTransactionSourceModuleSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSourceModuleSpec) {
        VectorConstructTransactionSourceModuleSpec::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStmtSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStmtSpec) {
        VectorConstructTransactionStmtSpec::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionSyntheticModuleKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSyntheticModuleKind) {
        VectorConstructTransactionSyntheticModuleKind::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionThenSettleKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionThenSettleKind) {
        VectorConstructTransactionThenSettleKind::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionWrapperKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWrapperKind) {
        VectorConstructTransactionWrapperKind::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFunction) {
        VectorConstructTransactionFunction::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringLocal {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringLocal) {
        VectorConstructTransactionStringLocal::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionMemoryRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionMemoryRange) {
        VectorConstructTransactionMemoryRange::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionFlexibleExternalSourceStreamChunk {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFlexibleExternalSourceStreamChunk) {
        VectorConstructTransactionFlexibleExternalSourceStreamChunk::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionObjectTracedReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionObjectTracedReference) {
        VectorConstructTransactionObjectTracedReference::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionSharedFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSharedFlag) {
        VectorConstructTransactionSharedFlag::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionThreadId {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionThreadId) {
        VectorConstructTransactionThreadId::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTestClass1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTestClass1) {
        VectorConstructTransactionTestClass1::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionScopeType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionScopeType) {
        VectorConstructTransactionScopeType::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionObjectRequest {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionObjectRequest) {
        VectorConstructTransactionObjectRequest::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionSnapshotScopeId {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSnapshotScopeId) {
        VectorConstructTransactionSnapshotScopeId::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStringDirectHandleUnchecked {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStringDirectHandleUnchecked) {
        VectorConstructTransactionStringDirectHandleUnchecked::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionFlagAndName {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFlagAndName) {
        VectorConstructTransactionFlagAndName::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionFixedArrayHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFixedArrayHandle) {
        VectorConstructTransactionFixedArrayHandle::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionJSArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionJSArray) {
        VectorConstructTransactionJSArray::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionHeapEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionHeapEntry) {
        VectorConstructTransactionHeapEntry::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionFixedArrayLocalUnchecked {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFixedArrayLocalUnchecked) {
        VectorConstructTransactionFixedArrayLocalUnchecked::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionMachineType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionMachineType) {
        VectorConstructTransactionMachineType::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionMicrotaskQueueTestConfig {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionMicrotaskQueueTestConfig) {
        VectorConstructTransactionMicrotaskQueueTestConfig::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionNumberFormatSpan {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionNumberFormatSpan) {
        VectorConstructTransactionNumberFormatSpan::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionPositionTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionPositionTableEntry) {
        VectorConstructTransactionPositionTableEntry::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionPropertyDetails {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionPropertyDetails) {
        VectorConstructTransactionPropertyDetails::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionFunctionId {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFunctionId) {
        VectorConstructTransactionFunctionId::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionObjectTagged {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionObjectTagged) {
        VectorConstructTransactionObjectTagged::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionParameterType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionParameterType) {
        VectorConstructTransactionParameterType::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionAllocatedOperand {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionAllocatedOperand) {
        VectorConstructTransactionAllocatedOperand::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionConstantOperand {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionConstantOperand) {
        VectorConstructTransactionConstantOperand::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionElementAccess {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionElementAccess) {
        VectorConstructTransactionElementAccess::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionInstructionOperand {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionInstructionOperand) {
        VectorConstructTransactionInstructionOperand::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionI32PersistentMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionI32PersistentMap) {
        VectorConstructTransactionI32PersistentMap::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionWriteBarrierKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWriteBarrierKind) {
        VectorConstructTransactionWriteBarrierKind::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionSharedOperator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSharedOperator) {
        VectorConstructTransactionSharedOperator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionSharedOperator_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSharedOperator_2) {
        VectorConstructTransactionSharedOperator_2::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionPureOperator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionPureOperator) {
        VectorConstructTransactionPureOperator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionBinaryOperation {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBinaryOperation) {
        VectorConstructTransactionBinaryOperation::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionLoadWithToInt64Extension {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionLoadWithToInt64Extension) {
        VectorConstructTransactionLoadWithToInt64Extension::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionMachInst2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionMachInst2) {
        VectorConstructTransactionMachInst2::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionMemoryAccess {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionMemoryAccess) {
        VectorConstructTransactionMemoryAccess::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionAddOrSub128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionAddOrSub128) {
        VectorConstructTransactionAddOrSub128::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionArchShuffle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionArchShuffle) {
        VectorConstructTransactionArchShuffle::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionBoundedLoop {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBoundedLoop) {
        VectorConstructTransactionBoundedLoop::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionBoundedPartialLoop {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBoundedPartialLoop) {
        VectorConstructTransactionBoundedPartialLoop::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionFloat32Type {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFloat32Type) {
        VectorConstructTransactionFloat32Type::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionFloat64Type {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFloat64Type) {
        VectorConstructTransactionFloat64Type::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionOverflowBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionOverflowBinopOp) {
        VectorConstructTransactionOverflowBinopOp::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionShuffleWithZeroInput {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionShuffleWithZeroInput) {
        VectorConstructTransactionShuffleWithZeroInput::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionSwizzleConstants {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSwizzleConstants) {
        VectorConstructTransactionSwizzleConstants::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionWord32Type {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWord32Type) {
        VectorConstructTransactionWord32Type::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionWord64Type {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWord64Type) {
        VectorConstructTransactionWord64Type::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTestCaseData {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTestCaseData) {
        VectorConstructTransactionTestCaseData::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionNodeAllocator_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionNodeAllocator_3) {
        VectorConstructTransactionNodeAllocator_3::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionBreakPoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBreakPoint) {
        VectorConstructTransactionBreakPoint::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionBreakpointValues {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBreakpointValues) {
        VectorConstructTransactionBreakpointValues::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionDebugSideTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionDebugSideTableEntry) {
        VectorConstructTransactionDebugSideTableEntry::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionAddressType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionAddressType) {
        VectorConstructTransactionAddressType::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionCompileType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionCompileType) {
        VectorConstructTransactionCompileType::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionFuzzBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFuzzBinopOp) {
        VectorConstructTransactionFuzzBinopOp::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionFuzzExtMulPairwiseTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFuzzExtMulPairwiseTree) {
        VectorConstructTransactionFuzzExtMulPairwiseTree::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionNullability {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionNullability) {
        VectorConstructTransactionNullability::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTrapHandlerStyle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTrapHandlerStyle) {
        VectorConstructTransactionTrapHandlerStyle::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionWasmCodeRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWasmCodeRange) {
        VectorConstructTransactionWasmCodeRange::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionWasmValueAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWasmValueAllocator) {
        VectorConstructTransactionWasmValueAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionFieldType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionFieldType) {
        VectorConstructTransactionFieldType::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionModuleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionModuleAllocator) {
        VectorConstructTransactionModuleAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionRecursionGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionRecursionGroup) {
        VectorConstructTransactionRecursionGroup::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionSubType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSubType) {
        VectorConstructTransactionSubType::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionValType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionValType) {
        VectorConstructTransactionValType::destroy(&*this)
    }
}

impl vector_2<usize, StrongRootAllocatorUsize> {
    #[inline]
    pub unsafe fn construct(&self, __n: usize, __a: StrongRootAllocatorUsize) {
        self.m().__layout = __vector_layout_2::<usize, StrongRootAllocatorUsize>::new(__a);
        rt::local!(__exception_guard_noexceptions<VectorDestroyVectorUsizeStrongRootAllocator>, mut guard = __make_exception_guard::<VectorDestroyVectorUsizeStrongRootAllocator, __exception_guard_noexceptions<VectorDestroyVectorUsizeStrongRootAllocator>>(VectorDestroyVectorUsizeStrongRootAllocator::new(self.p())));
        if __n > 0 {
            self.__vallocate(__n);
            self.__construct_at_end(__n);
        }
        guard.__complete();
    }

    ///
    /// element access
    #[inline]
    pub unsafe fn index(&self, __n: usize) -> Ptr<usize> {
        rt::check!(
            __n < self.size(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n".as_ptr()
                    as *mut i8
            )
        );
        self.__layout.__begin_ptr().add(__n)
    }
}

impl VectorElementOfImplCorpusTypeList {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(&self) {
        Ptr::to(&mut VectorDestroyVectorElementOfImplCorpusTypeAllocatorList::new(self.p()))
            .call_element_of_impl_corpus_type();
    }

    #[inline]
    pub unsafe fn push_back_element_of_impl_corpus_type(
        &self,
        __x: Ptr<list<ElementOfImplCorpusType, allocator<usize>>>,
    ) {
        self.emplace_back_element_of_impl_corpus_type(__x);
    }

    #[inline]
    pub unsafe fn clear_element_of_impl_corpus_type(&self) {
        self.__base_destruct_at_end::<allocator<__list_node<usize>>>(self.__layout.__begin_ptr_mut());
    }

    #[inline]
    pub unsafe fn reserve_element_of_impl_corpus_type(&self, __n: usize) {
        if __n > self.capacity() {
            if __n > self.max_size() {
                Self::__throw_length_error();
            }
            rt::scoped!(
                __split_buffer<list<ElementOfImplCorpusType, allocator<usize>>>,
                v = __split_buffer::new(__n, self.size(), *self.__layout.__alloc_mut())
            );
            self.__layout.__relocate_element_of_impl_corpus_type(v.p());
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_element_of_impl_corpus_type(
        &self,
        __args: Ptr<list<ElementOfImplCorpusType, allocator<usize>>>,
    ) -> Ptr<list<ElementOfImplCorpusType, allocator<usize>>> {
        rt::scoped!(
            __split_buffer<list<ElementOfImplCorpusType, allocator<usize>>>,
            v = __split_buffer::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        AllocatorTraitsElementOfImplCorpusTypeList::construct_with_arg::<
            _,
            list<ElementOfImplCorpusType, allocator<usize>>,
            _,
            _,
            0,
            0,
            false,
        >(*self.__layout.__alloc_mut(), end, __args);
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_element_of_impl_corpus_type(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_element_of_impl_corpus_type(
        &self,
        __args: Ptr<list<ElementOfImplCorpusType, allocator<usize>>>,
    ) -> Ptr<list<ElementOfImplCorpusType, allocator<usize>>> {
        if self.size() != self.capacity() {
            AllocatorTraitsElementOfImplCorpusTypeList::construct_with_arg::<
                _,
                list<ElementOfImplCorpusType, allocator<usize>>,
                _,
                _,
                0,
                0,
                false,
            >(*self.__layout.__alloc_mut(), self.__layout.__end_ptr_mut(), __args);
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_element_of_impl_corpus_type(__args);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }
}

impl vector<MapI32I32Allocator, allocator<MapI32I32Allocator>> {
    #[inline]
    pub unsafe fn destroy_i32(&self) { Ptr::to(&mut VectorDestroyVectorI32Map::new(self.p())).call_i32_map(); }

    #[inline]
    pub unsafe fn clear_i32(&self) { self.__base_destruct_at_end::<()>(self.__layout.__begin_ptr_mut()); }
}

impl vector<MapValueString, allocator<MapValueString>> {
    #[inline]
    pub unsafe fn destroy_string(&self) { Ptr::to(&mut VectorDestroyVectorStringMap::new(self.p())).call_string(); }

    #[inline]
    pub unsafe fn clear_string(&self) { self.__base_destruct_at_end::<()>(self.__layout.__begin_ptr_mut()); }
}

impl vector<Value, allocator<Value>> {
    #[inline]
    pub unsafe fn from_initializer_list_value(__il: initializer_list<Value>) -> Self {
        let this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        this.__init_with_size_ptr_2(__il.begin(), __il.end(), __il.size());
        this
    }

    #[inline]
    pub unsafe fn __move_range_value(&self, __from_s: Ptr<Value>, __from_e: Ptr<Value>, __to: Ptr<Value>) {
        let old_last = self.__layout.__end_ptr_mut();
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            rt::scoped!(
                VectorConstructTransactionValueAllocator,
                tx = VectorConstructTransactionValueAllocator::new(self.p(), rt::ptr_diff(__from_e, i) as usize)
            );
            let mut pos = tx.__pos;
            while i < __from_e {
                allocator_traits::<allocator<Value>>::construct_with_arg_2::<_, Value, _, _>(
                    *self.__layout.__alloc_mut(),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos = pos;
            }
        }
        move_backward_ptr::<Value>(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn emplace_value(
        &self,
        __position: __wrap_iter<Ptr<Value>>,
        __args: Ptr<Value>,
    ) -> __wrap_iter<Ptr<Value>> {
        let mut p = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if self.size() != self.capacity() {
            let end = self.__layout.__end_ptr_mut();
            if p == end {
                self.__emplace_back_assume_capacity_move(__args);
            } else {
                rt::object!(
                    __temp_value<Value>,
                    tmp = __temp_value::<Value>::construct_2::<Value, Ptr<Value>>(self.__layout.__alloc_mut(), __args)
                );
                self.__move_range_value(p, end, p.add(1));
                assign_move_value(p.raw(), tmp.get().raw());
            }
        } else {
            rt::scoped!(
                __split_buffer<Value>,
                v = __split_buffer::new(
                    self.__recommend(self.size().wrapping_add(1)),
                    rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                    *self.__layout.__alloc_mut()
                )
            );
            v.emplace_back_value(__args);
            p = self.__layout.__relocate_with_pivot_value(v.p(), p);
        }
        self.__make_iter(p)
    }
}

impl VectorU32UniquePtr {
    #[inline]
    pub unsafe fn assign_move_u32(&self, __x: Ptr<Self>) -> Ptr<Self> {
        self.__move_assign_u32(__x, rt::zeroed!(false_type));
        self.p()
    }

    #[inline]
    pub unsafe fn __vdeallocate_u32(&self) {
        if !self.__layout.__begin_ptr_mut().is_null() {
            self.clear_4();
            AllocatorTraitsU32UniquePtr::deallocate(
                self.__layout.__alloc_mut(),
                self.__layout.__begin_ptr_mut(),
                self.capacity(),
            );
            self.__layout.__reset_without_allocator();
        }
    }

    #[inline]
    pub unsafe fn __move_assign_u32(&self, __c: Ptr<Self>, p2: false_type) {
        self.__vdeallocate_u32();
        self.__move_assign_alloc(__c); // this can throw
        self.__layout.__move_assign_without_allocator(__c.__layout.p());
    }
}

impl VectorGCedBasicMember {
    #[inline]
    pub unsafe fn push_back_g_ced(&self, __x: Ptr<BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>) {
        self.emplace_back_with_arg_9::<BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>(__x);
    }
}

impl vector<string_view, allocator<string_view>> {
    #[inline]
    pub unsafe fn insert_copy_with_last_raw_view(
        &self,
        __position: __wrap_iter<Ptr<string_view>>,
        __first: __wrap_iter<Ptr<raw_view>>,
        __last: __wrap_iter<Ptr<raw_view>>,
    ) -> __wrap_iter<Ptr<string_view>> {
        self.__insert_with_size_raw_view(__position, __first, __last, distance(__first, __last))
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_raw_view(
        &self,
        __first: __wrap_iter<Ptr<raw_view>>,
        __n: isize,
        mut __position: Ptr<string_view>,
    ) {
        let end_position = __position.offset(__n);
        while __position != end_position {
            {
                rt::local!(
                    __temp_value<string_view>,
                    tmp = __temp_value::<string_view>::construct_2::<Ptr<raw_view>, raw_view>(
                        self.__layout.__alloc_mut(),
                        *__first.deref()
                    )
                );
                *__position.m() = *tmp.get();
            }
            __position = __position.add(1);
            __first.inc();
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_raw_view(
        &self,
        __first: __wrap_iter<Ptr<raw_view>>,
        __last: __wrap_iter<Ptr<raw_view>>,
        __n: usize,
    ) {
        rt::scoped!(
            VectorConstructTransactionStringViewAllocator,
            tx = VectorConstructTransactionStringViewAllocator::new(self.p(), __n)
        );
        tx.__pos = __uninitialized_allocator_copy(self.__layout.__alloc_mut(), __first, __last, tx.__pos);
    }

    #[inline]
    pub unsafe fn __insert_with_size_raw_view(
        &self,
        __position: __wrap_iter<Ptr<string_view>>,
        __first: __wrap_iter<Ptr<raw_view>>,
        __last: __wrap_iter<Ptr<raw_view>>,
        __n: isize,
    ) -> __wrap_iter<Ptr<string_view>> {
        let mut p = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if __n > 0 {
            if __n <= self.__layout.__remaining_capacity() as isize {
                let end = self.__layout.__end_ptr_mut();
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next(__first, dx);
                    self.__construct_at_end_first_raw_view(m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        self.__move_range_2(p, old_last, p.offset(__n));
                        self.__insert_assign_n_unchecked_raw_view(__first, dx, p);
                    }
                } else {
                    self.__move_range_2(p, old_last, p.offset(__n));
                    self.__insert_assign_n_unchecked_raw_view(__first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<string_view>,
                    v = __split_buffer::new(
                        self.__recommend(self.size().wrapping_add(__n as usize)),
                        rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                        *self.__layout.__alloc_mut()
                    )
                );
                v.__construct_at_end_with_size_wrap_iter_3(__first, __n as usize);
                p = self.__layout.__relocate_with_pivot(v.p(), p);
            }
        }
        self.__make_iter(p)
    }
}

impl vector<FieldType, allocator<FieldType>> {
    #[inline]
    pub unsafe fn insert_copy_with_last_field_type(
        &self,
        __position: __wrap_iter<Ptr<FieldType>>,
        __first: __wrap_iter<Ptr<FieldType>>,
        __last: __wrap_iter<Ptr<FieldType>>,
    ) -> __wrap_iter<Ptr<FieldType>> {
        self.__insert_with_size_field_type(__position, __first, __last, distance(__first, __last))
    }

    #[inline]
    pub unsafe fn emplace_field_type(
        &self,
        __position: __wrap_iter<Ptr<FieldType>>,
        __args: Ptr<FieldType>,
    ) -> __wrap_iter<Ptr<FieldType>> {
        let mut p = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if self.size() != self.capacity() {
            let end = self.__layout.__end_ptr_mut();
            if p == end {
                self.__emplace_back_assume_capacity(__args);
            } else {
                rt::local!(
                    __temp_value<FieldType>,
                    tmp = __temp_value::<FieldType>::construct::<FieldType, Ptr<FieldType>>(
                        self.__layout.__alloc_mut(),
                        __args
                    )
                );
                self.__move_range_3(p, end, p.add(1));
                p.assign_move(tmp.get());
            }
        } else {
            rt::scoped!(
                __split_buffer<FieldType>,
                v = __split_buffer::new(
                    self.__recommend(self.size().wrapping_add(1)),
                    rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                    *self.__layout.__alloc_mut()
                )
            );
            v.emplace_back_move::<29>(__args);
            p = self.__layout.__relocate_with_pivot(v.p(), p);
        }
        self.__make_iter(p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_field_type(
        &self,
        __position: __wrap_iter<Ptr<FieldType>>,
        __first: __wrap_iter<Ptr<FieldType>>,
        __last: __wrap_iter<Ptr<FieldType>>,
        __n: isize,
    ) -> __wrap_iter<Ptr<FieldType>> {
        let mut p = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if __n > 0 {
            if __n <= self.__layout.__remaining_capacity() as isize {
                let end = self.__layout.__end_ptr_mut();
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m = next(__first, dx);
                    self.__construct_at_end_first_4::<_, 29>(m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        self.__move_range_3(p, old_last, p.offset(__n));
                        self.__insert_assign_n_unchecked_2::<_, ()>(__first, dx, p);
                    }
                } else {
                    self.__move_range_3(p, old_last, p.offset(__n));
                    self.__insert_assign_n_unchecked_2::<_, ()>(__first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<FieldType>,
                    v = __split_buffer::new(
                        self.__recommend(self.size().wrapping_add(__n as usize)),
                        rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                        *self.__layout.__alloc_mut()
                    )
                );
                v.__construct_at_end_with_size_wrap_iter_2(__first, __n as usize);
                p = self.__layout.__relocate_with_pivot(v.p(), p);
            }
        }
        self.__make_iter(p)
    }
}

impl rt::Destroy for vector<GenerationLimit, allocator<GenerationLimit>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<GenerationLimit, allocator<GenerationLimit>>) {
        vector::<GenerationLimit, allocator<GenerationLimit>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Value, allocator<Value>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Value, allocator<Value>>) {
        vector::<Value, allocator<Value>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<LastEdgeAndCounter, allocator<LastEdgeAndCounter>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<LastEdgeAndCounter, allocator<LastEdgeAndCounter>>) {
        vector::<LastEdgeAndCounter, allocator<LastEdgeAndCounter>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<OldLimit, allocator<OldLimit>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<OldLimit, allocator<OldLimit>>) {
        vector::<OldLimit, allocator<OldLimit>>::destroy(&*this)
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
        >::destroy_2(&*this)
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
        >::destroy_2(&*this)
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
        >::destroy_2(&*this)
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
        >::destroy_2(&*this)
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
        >::destroy(&*this)
    }
}

impl rt::Destroy for vector<YoungLimit, allocator<YoungLimit>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<YoungLimit, allocator<YoungLimit>>) {
        vector::<YoungLimit, allocator<YoungLimit>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<UnrecognizedFlag, allocator<UnrecognizedFlag>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<UnrecognizedFlag, allocator<UnrecognizedFlag>>) {
        vector::<UnrecognizedFlag, allocator<UnrecognizedFlag>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<Ptr<string>, allocator<Ptr<string>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<string>, allocator<Ptr<string>>>) {
        vector::<Ptr<string>, allocator<Ptr<string>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<TestInfo>, allocator<Ptr<TestInfo>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<TestInfo>, allocator<Ptr<TestInfo>>>) {
        vector::<Ptr<TestInfo>, allocator<Ptr<TestInfo>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<HeapGraphEdge>, allocator<Ptr<HeapGraphEdge>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<HeapGraphEdge>, allocator<Ptr<HeapGraphEdge>>>) {
        vector::<Ptr<HeapGraphEdge>, allocator<Ptr<HeapGraphEdge>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Operator>, allocator<Ptr<Operator>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Operator>, allocator<Ptr<Operator>>>) {
        vector::<Ptr<Operator>, allocator<Ptr<Operator>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<SubType>, allocator<Ptr<SubType>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<SubType>, allocator<Ptr<SubType>>>) {
        vector::<Ptr<SubType>, allocator<Ptr<SubType>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>) {
        vector::<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Block, allocator<Block>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Block, allocator<Block>>) {
        vector::<Block, allocator<Block>>::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy) {
        VectorGCedBasicCrossThreadPersistentStrongCrossThreadPersistentPolicy::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy) {
        VectorGCedBasicCrossThreadPersistentWeakCrossThreadPersistentPolicy::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorGCedBasicMember {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGCedBasicMember) { VectorGCedBasicMember::destroy(&*this) }
}

impl rt::Destroy for VectorGCedBasicPersistentGCedStrongPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGCedBasicPersistentGCedStrongPersistentPolicy) {
        VectorGCedBasicPersistentGCedStrongPersistentPolicy::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorGCedBasicPersistentGCedWeakPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGCedBasicPersistentGCedWeakPersistentPolicy) {
        VectorGCedBasicPersistentGCedWeakPersistentPolicy::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorGCedBasicPersistent131072 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGCedBasicPersistent131072) { VectorGCedBasicPersistent131072::destroy_2(&*this) }
}

impl rt::Destroy for VectorGCedBasicPersistent240 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGCedBasicPersistent240) { VectorGCedBasicPersistent240::destroy_2(&*this) }
}

impl rt::Destroy for VectorGCedBasicPersistent8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGCedBasicPersistent8) { VectorGCedBasicPersistent8::destroy_2(&*this) }
}

impl rt::Destroy for VectorEphemeronKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorEphemeronKey) { VectorEphemeronKey::destroy_2(&*this) }
}

impl rt::Destroy for vector<CopyableAny, allocator<CopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<CopyableAny, allocator<CopyableAny>>) {
        vector::<CopyableAny, allocator<CopyableAny>>::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorStringDictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringDictionaryEntry) { VectorStringDictionaryEntry::destroy_2(&*this) }
}

impl rt::Destroy for VectorI32DictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32DictionaryEntry) { VectorI32DictionaryEntry::destroy_2(&*this) }
}

impl rt::Destroy for VectorU8DictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU8DictionaryEntry) { VectorU8DictionaryEntry::destroy_2(&*this) }
}

impl rt::Destroy for VectorU16DictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU16DictionaryEntry) { VectorU16DictionaryEntry::destroy_2(&*this) }
}

impl rt::Destroy for vector<FilePathAndData, allocator<FilePathAndData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<FilePathAndData, allocator<FilePathAndData>>) {
        vector::<FilePathAndData, allocator<FilePathAndData>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<FuzzTestFuzzerImplInput, allocator<FuzzTestFuzzerImplInput>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<FuzzTestFuzzerImplInput, allocator<FuzzTestFuzzerImplInput>>) {
        vector::<FuzzTestFuzzerImplInput, allocator<FuzzTestFuzzerImplInput>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<RegexpDFAEdge, allocator<RegexpDFAEdge>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>) {
        vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<ASTNode, allocator<ASTNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ASTNode, allocator<ASTNode>>) {
        vector::<ASTNode, allocator<ASTNode>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<Frame, allocator<Frame>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Frame, allocator<Frame>>) {
        vector::<Frame, allocator<Frame>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Prefilter>, allocator<Ptr<Prefilter>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Prefilter>, allocator<Ptr<Prefilter>>>) {
        vector::<Ptr<Prefilter>, allocator<Ptr<Prefilter>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<ProgInst, allocator<ProgInst>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ProgInst, allocator<ProgInst>>) {
        vector::<ProgInst, allocator<ProgInst>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Regexp>, allocator<Ptr<Regexp>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Regexp>, allocator<Ptr<Regexp>>>) {
        vector::<Ptr<Regexp>, allocator<Ptr<Regexp>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<RuneRange, allocator<RuneRange>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<RuneRange, allocator<RuneRange>>) {
        vector::<RuneRange, allocator<RuneRange>>::destroy(&*this)
    }
}

impl rt::Destroy for VectorF64Array {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorF64Array) { VectorF64Array::destroy(&*this) }
}

impl rt::Destroy for VectorF32_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorF32_16) { VectorF32_16::destroy(&*this) }
}

impl rt::Destroy for VectorF32_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorF32_8) { VectorF32_8::destroy(&*this) }
}

impl rt::Destroy for VectorI32Array {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32Array) { VectorI32Array::destroy(&*this) }
}

impl rt::Destroy for VectorI16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI16) { VectorI16::destroy(&*this) }
}

impl rt::Destroy for VectorI8Array32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI8Array32) { VectorI8Array32::destroy(&*this) }
}

impl rt::Destroy for VectorU8Array16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU8Array16) { VectorU8Array16::destroy(&*this) }
}

impl rt::Destroy for VectorU8Array32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU8Array32) { VectorU8Array32::destroy(&*this) }
}

impl rt::Destroy for VectorUsizeArray12 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUsizeArray12) { VectorUsizeArray12::destroy(&*this) }
}

impl rt::Destroy for VectorUsizeArray4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUsizeArray4) { VectorUsizeArray4::destroy(&*this) }
}

impl rt::Destroy for VectorUsizeArray8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUsizeArray8) { VectorUsizeArray8::destroy(&*this) }
}

impl rt::Destroy for VectorU16Array {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU16Array) { VectorU16Array::destroy(&*this) }
}

impl rt::Destroy for VectorSimd128_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSimd128_2) { VectorSimd128_2::destroy(&*this) }
}

impl rt::Destroy for VectorSimd128_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSimd128_3) { VectorSimd128_3::destroy(&*this) }
}

impl rt::Destroy for VectorSimd128_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSimd128_4) { VectorSimd128_4::destroy(&*this) }
}

impl rt::Destroy for vector<MapI32I32Allocator, allocator<MapI32I32Allocator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MapI32I32Allocator, allocator<MapI32I32Allocator>>) {
        vector::<MapI32I32Allocator, allocator<MapI32I32Allocator>>::destroy_i32(&*this)
    }
}

impl rt::Destroy for vector<MapValueString, allocator<MapValueString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MapValueString, allocator<MapValueString>>) {
        vector::<MapValueString, allocator<MapValueString>>::destroy_string(&*this)
    }
}

impl rt::Destroy for vector<OptionalASTNode, allocator<OptionalASTNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<OptionalASTNode, allocator<OptionalASTNode>>) {
        vector::<OptionalASTNode, allocator<OptionalASTNode>>::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorI32Optional {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32Optional) { VectorI32Optional::destroy(&*this) }
}

impl rt::Destroy for VectorF64Pair {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorF64Pair) { VectorF64Pair::destroy(&*this) }
}

impl rt::Destroy for VectorU8PairU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU8PairU8) { VectorU8PairU8::destroy(&*this) }
}

impl rt::Destroy for vector<PairU8SpanTestObject, allocator<PairU8SpanTestObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PairU8SpanTestObject, allocator<PairU8SpanTestObject>>) {
        vector::<PairU8SpanTestObject, allocator<PairU8SpanTestObject>>::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorStringPairValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringPairValue) { VectorStringPairValue::destroy_2(&*this) }
}

impl rt::Destroy for VectorStringPairUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringPairUsize) { VectorStringPairUsize::destroy_2(&*this) }
}

impl rt::Destroy for VectorStringPairByteSize {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringPairByteSize) { VectorStringPairByteSize::destroy_2(&*this) }
}

impl rt::Destroy for vector<PairI32Vector, allocator<PairI32Vector>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PairI32Vector, allocator<PairI32Vector>>) {
        vector::<PairI32Vector, allocator<PairI32Vector>>::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorStringHasSubstrMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringHasSubstrMatcher) { VectorStringHasSubstrMatcher::destroy_2(&*this) }
}

impl rt::Destroy for VectorUsizePairI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorUsizePairI32) { VectorUsizePairI32::destroy(&*this) }
}

impl rt::Destroy for vector<SetI32AllocatorI32, allocator<SetI32AllocatorI32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SetI32AllocatorI32, allocator<SetI32AllocatorI32>>) {
        vector::<SetI32AllocatorI32, allocator<SetI32AllocatorI32>>::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorStrTupleI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStrTupleI32) { VectorStrTupleI32::destroy(&*this) }
}

impl rt::Destroy for vector<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>) {
        vector::<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<TupleI32I32U8, allocator<TupleI32I32U8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleI32I32U8, allocator<TupleI32I32U8>>) {
        vector::<TupleI32I32U8, allocator<TupleI32I32U8>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<tuple_1_2, allocator<tuple_1_2>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<tuple_1_2, allocator<tuple_1_2>>) {
        vector::<tuple_1_2, allocator<tuple_1_2>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<TupleSimd128ArraySimd128, allocator<TupleSimd128ArraySimd128>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleSimd128ArraySimd128, allocator<TupleSimd128ArraySimd128>>) {
        vector::<TupleSimd128ArraySimd128, allocator<TupleSimd128ArraySimd128>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<TupleI32Set, allocator<TupleI32Set>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleI32Set, allocator<TupleI32Set>>) {
        vector::<TupleI32Set, allocator<TupleI32Set>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<TupleStringBasicStringString, allocator<TupleStringBasicStringString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleStringBasicStringString, allocator<TupleStringBasicStringString>>) {
        vector::<TupleStringBasicStringString, allocator<TupleStringBasicStringString>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<TupleStringBasicStringFlagsU8, allocator<TupleStringBasicStringFlagsU8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleStringBasicStringFlagsU8, allocator<TupleStringBasicStringFlagsU8>>) {
        vector::<TupleStringBasicStringFlagsU8, allocator<TupleStringBasicStringFlagsU8>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<TupleStringBasicStringFlagsU16, allocator<TupleStringBasicStringFlagsU16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleStringBasicStringFlagsU16, allocator<TupleStringBasicStringFlagsU16>>) {
        vector::<TupleStringBasicStringFlagsU16, allocator<TupleStringBasicStringFlagsU16>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>) {
        vector::<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<TupleI32VectorI32, allocator<TupleI32VectorI32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleI32VectorI32, allocator<TupleI32VectorI32>>) {
        vector::<TupleI32VectorI32, allocator<TupleI32VectorI32>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<TupleModule, allocator<TupleModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleModule, allocator<TupleModule>>) {
        vector::<TupleModule, allocator<TupleModule>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<TupleModuleGraphSpec, allocator<TupleModuleGraphSpec>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleModuleGraphSpec, allocator<TupleModuleGraphSpec>>) {
        vector::<TupleModuleGraphSpec, allocator<TupleModuleGraphSpec>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<TupleWasmOpcodeBoolSimd128, allocator<TupleWasmOpcodeBoolSimd128>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleWasmOpcodeBoolSimd128, allocator<TupleWasmOpcodeBoolSimd128>>) {
        vector::<TupleWasmOpcodeBoolSimd128, allocator<TupleWasmOpcodeBoolSimd128>>::destroy(&*this)
    }
}

impl rt::Destroy for VectorWasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmOpcode) { VectorWasmOpcode::destroy(&*this) }
}

impl rt::Destroy for vector<TupleWasmOpcode, allocator<TupleWasmOpcode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleWasmOpcode, allocator<TupleWasmOpcode>>) {
        vector::<TupleWasmOpcode, allocator<TupleWasmOpcode>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut vector<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>,
    ) {
        vector::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>::destroy_2(
            &*this,
        )
    }
}

impl rt::Destroy for vector<TupleWasmOpcodeSimd128Simd128, allocator<TupleWasmOpcodeSimd128Simd128>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TupleWasmOpcodeSimd128Simd128, allocator<TupleWasmOpcodeSimd128Simd128>>) {
        vector::<TupleWasmOpcodeSimd128Simd128, allocator<TupleWasmOpcodeSimd128Simd128>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<TupleWasmOpcodeWasmOpcodeSimd128, allocator<TupleWasmOpcodeWasmOpcodeSimd128>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut vector<TupleWasmOpcodeWasmOpcodeSimd128, allocator<TupleWasmOpcodeWasmOpcodeSimd128>>,
    ) {
        vector::<TupleWasmOpcodeWasmOpcodeSimd128, allocator<TupleWasmOpcodeWasmOpcodeSimd128>>::destroy(&*this)
    }
}

impl rt::Destroy for VectorMutexTestThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorMutexTestThread) { VectorMutexTestThread::destroy_2(&*this) }
}

impl rt::Destroy for VectorU8UniquePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU8UniquePtr) { VectorU8UniquePtr::destroy_2(&*this) }
}

impl rt::Destroy for VectorU32UniquePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU32UniquePtr) { VectorU32UniquePtr::destroy_5(&*this) }
}

impl rt::Destroy for VectorDeserializeThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDeserializeThread) { VectorDeserializeThread::destroy_2(&*this) }
}

impl rt::Destroy for VectorMergeThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorMergeThread) { VectorMergeThread::destroy_2(&*this) }
}

impl rt::Destroy for VectorCachedData {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorCachedData) { VectorCachedData::destroy_2(&*this) }
}

impl rt::Destroy for VectorConsumeCodeCacheTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConsumeCodeCacheTask) { VectorConsumeCodeCacheTask::destroy_2(&*this) }
}

impl rt::Destroy for VectorConcurrentAllocationThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConcurrentAllocationThread) {
        VectorConcurrentAllocationThread::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorIdentityMapOnClientThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorIdentityMapOnClientThread) { VectorIdentityMapOnClientThread::destroy_2(&*this) }
}

impl rt::Destroy for VectorInfiniteLooperThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorInfiniteLooperThread) { VectorInfiniteLooperThread::destroy_2(&*this) }
}

impl rt::Destroy for VectorLargeObjectConcurrentAllocationThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorLargeObjectConcurrentAllocationThread) {
        VectorLargeObjectConcurrentAllocationThread::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorSharedFixedArrayAllocationThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSharedFixedArrayAllocationThread) {
        VectorSharedFixedArrayAllocationThread::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorSharedLargeOldSpaceAllocationThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSharedLargeOldSpaceAllocationThread) {
        VectorSharedLargeOldSpaceAllocationThread::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorSharedMapSpaceAllocationThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSharedMapSpaceAllocationThread) {
        VectorSharedMapSpaceAllocationThread::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorSharedOldSpaceAllocationThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSharedOldSpaceAllocationThread) {
        VectorSharedOldSpaceAllocationThread::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorSharedTrustedLargeObjectSpaceAllocationThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSharedTrustedLargeObjectSpaceAllocationThread) {
        VectorSharedTrustedLargeObjectSpaceAllocationThread::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorSharedTrustedSpaceAllocationThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSharedTrustedSpaceAllocationThread) {
        VectorSharedTrustedSpaceAllocationThread::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorTrustedToSharedTrustedPointerOnClient {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTrustedToSharedTrustedPointerOnClient) {
        VectorTrustedToSharedTrustedPointerOnClient::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorTestingAssemblerBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTestingAssemblerBuffer) { VectorTestingAssemblerBuffer::destroy_2(&*this) }
}

impl rt::Destroy for VectorIsolateAllocatingThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorIsolateAllocatingThread) { VectorIsolateAllocatingThread::destroy_2(&*this) }
}

impl rt::Destroy for VectorPostingThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorPostingThread) { VectorPostingThread::destroy_2(&*this) }
}

impl rt::Destroy for VectorGenericKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGenericKind) { VectorGenericKind::destroy(&*this) }
}

impl rt::Destroy for VectorFunctionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFunctionType) { VectorFunctionType::destroy_2(&*this) }
}

impl rt::Destroy for vector<VariantNumType, allocator<VariantNumType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<VariantNumType, allocator<VariantNumType>>) {
        vector::<VariantNumType, allocator<VariantNumType>>::destroy(&*this)
    }
}

impl rt::Destroy for VectorValueVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorValueVector) { VectorValueVector::destroy_2(&*this) }
}

impl rt::Destroy for VectorLastEdgeAndCounter {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorLastEdgeAndCounter) { VectorLastEdgeAndCounter::destroy_2(&*this) }
}

impl rt::Destroy for vector<VectorBool, allocator<VectorBool>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<VectorBool, allocator<VectorBool>>) {
        vector::<VectorBool, allocator<VectorBool>>::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorU8Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU8Vector) { VectorU8Vector::destroy_2(&*this) }
}

impl rt::Destroy for VectorDriverActionSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDriverActionSpec) { VectorDriverActionSpec::destroy_2(&*this) }
}

impl rt::Destroy for VectorEdgeSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorEdgeSpec) { VectorEdgeSpec::destroy_2(&*this) }
}

impl rt::Destroy for VectorSourceModuleSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSourceModuleSpec) { VectorSourceModuleSpec::destroy_2(&*this) }
}

impl rt::Destroy for VectorStmtSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStmtSpec) { VectorStmtSpec::destroy_2(&*this) }
}

impl rt::Destroy for VectorSyntheticModuleKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSyntheticModuleKind) { VectorSyntheticModuleKind::destroy_2(&*this) }
}

impl rt::Destroy for VectorFuzzBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFuzzBinopOp) { VectorFuzzBinopOp::destroy_2(&*this) }
}

impl rt::Destroy for VectorFieldType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFieldType) { VectorFieldType::destroy_2(&*this) }
}

impl rt::Destroy for VectorModuleVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorModuleVector) { VectorModuleVector::destroy_2(&*this) }
}

impl rt::Destroy for VectorRecursionGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorRecursionGroup) { VectorRecursionGroup::destroy_2(&*this) }
}

impl rt::Destroy for VectorSubType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSubType) { VectorSubType::destroy_2(&*this) }
}

impl rt::Destroy for VectorValType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorValType) { VectorValType::destroy_2(&*this) }
}

impl rt::Destroy for VectorI32Matcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32Matcher) { VectorI32Matcher::destroy_2(&*this) }
}

impl rt::Destroy for vector<MatcherString, allocator<MatcherString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MatcherString, allocator<MatcherString>>) {
        vector::<MatcherString, allocator<MatcherString>>::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorU8Matcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU8Matcher) { VectorU8Matcher::destroy_2(&*this) }
}

impl rt::Destroy for VectorU32Matcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorU32Matcher) { VectorU32Matcher::destroy_2(&*this) }
}

impl rt::Destroy for VectorTryAbortResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTryAbortResult) { VectorTryAbortResult::destroy_2(&*this) }
}

impl rt::Destroy for VectorBasicBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBasicBlock) { VectorBasicBlock::destroy_2(&*this) }
}

impl rt::Destroy for VectorNodeMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNodeMatcher) { VectorNodeMatcher::destroy_2(&*this) }
}

impl rt::Destroy for VectorNodeMatcher_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNodeMatcher_2) { VectorNodeMatcher_2::destroy_2(&*this) }
}

impl rt::Destroy for vector<DefaultExportKind, allocator<DefaultExportKind>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<DefaultExportKind, allocator<DefaultExportKind>>) {
        vector::<DefaultExportKind, allocator<DefaultExportKind>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<DriverActionKind, allocator<DriverActionKind>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<DriverActionKind, allocator<DriverActionKind>>) {
        vector::<DriverActionKind, allocator<DriverActionKind>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<DriverActionSpec, allocator<DriverActionSpec>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<DriverActionSpec, allocator<DriverActionSpec>>) {
        vector::<DriverActionSpec, allocator<DriverActionSpec>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<EdgeKind, allocator<EdgeKind>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<EdgeKind, allocator<EdgeKind>>) {
        vector::<EdgeKind, allocator<EdgeKind>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<EdgeSpec, allocator<EdgeSpec>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<EdgeSpec, allocator<EdgeSpec>>) {
        vector::<EdgeSpec, allocator<EdgeSpec>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<ModuleGraphSpec, allocator<ModuleGraphSpec>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ModuleGraphSpec, allocator<ModuleGraphSpec>>) {
        vector::<ModuleGraphSpec, allocator<ModuleGraphSpec>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<OpKind, allocator<OpKind>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<OpKind, allocator<OpKind>>) {
        vector::<OpKind, allocator<OpKind>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<SourceModuleSpec, allocator<SourceModuleSpec>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SourceModuleSpec, allocator<SourceModuleSpec>>) {
        vector::<SourceModuleSpec, allocator<SourceModuleSpec>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<StmtSpec, allocator<StmtSpec>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<StmtSpec, allocator<StmtSpec>>) {
        vector::<StmtSpec, allocator<StmtSpec>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<SyntheticModuleKind, allocator<SyntheticModuleKind>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>) {
        vector::<SyntheticModuleKind, allocator<SyntheticModuleKind>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<ThenExportSpec, allocator<ThenExportSpec>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ThenExportSpec, allocator<ThenExportSpec>>) {
        vector::<ThenExportSpec, allocator<ThenExportSpec>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<ThenSettleKind, allocator<ThenSettleKind>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ThenSettleKind, allocator<ThenSettleKind>>) {
        vector::<ThenSettleKind, allocator<ThenSettleKind>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<WrapperKind, allocator<WrapperKind>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<WrapperKind, allocator<WrapperKind>>) {
        vector::<WrapperKind, allocator<WrapperKind>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<CompiledWasmModule, allocator<CompiledWasmModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<CompiledWasmModule, allocator<CompiledWasmModule>>) {
        vector::<CompiledWasmModule, allocator<CompiledWasmModule>>::destroy_2(&*this)
    }
}

impl rt::Destroy for VectorFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFunction) { VectorFunction::destroy_2(&*this) }
}

impl rt::Destroy for VectorModuleGlobal {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorModuleGlobal) { VectorModuleGlobal::destroy_2(&*this) }
}

impl rt::Destroy for vector<Ptr<Isolate>, allocator<Ptr<Isolate>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Isolate>, allocator<Ptr<Isolate>>>) {
        vector::<Ptr<Isolate>, allocator<Ptr<Isolate>>>::destroy(&*this)
    }
}

impl rt::Destroy for VectorStringLocal {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringLocal) { VectorStringLocal::destroy(&*this) }
}

impl rt::Destroy for vector<MemoryRange, allocator<MemoryRange>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MemoryRange, allocator<MemoryRange>>) {
        vector::<MemoryRange, allocator<MemoryRange>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut vector<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>,
    ) {
        vector::<FlexibleExternalSourceStreamChunk, allocator<FlexibleExternalSourceStreamChunk>>::destroy(&*this)
    }
}

impl rt::Destroy for VectorObjectTracedReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorObjectTracedReference) { VectorObjectTracedReference::destroy(&*this) }
}

impl rt::Destroy for vector<Flags<i32, i32, i32>, allocator<Flags<i32, i32, i32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Flags<i32, i32, i32>, allocator<Flags<i32, i32, i32>>>) {
        vector::<Flags<i32, i32, i32>, allocator<Flags<i32, i32, i32>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<SharedFlag, allocator<SharedFlag>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SharedFlag, allocator<SharedFlag>>) {
        vector::<SharedFlag, allocator<SharedFlag>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<ThreadId, allocator<ThreadId>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ThreadId, allocator<ThreadId>>) {
        vector::<ThreadId, allocator<ThreadId>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<TestClass1, allocator<TestClass1>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TestClass1, allocator<TestClass1>>) {
        vector::<TestClass1, allocator<TestClass1>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Location, allocator<Location>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Location, allocator<Location>>) {
        vector::<Location, allocator<Location>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<ScopeIteratorScopeType, allocator<ScopeIteratorScopeType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ScopeIteratorScopeType, allocator<ScopeIteratorScopeType>>) {
        vector::<ScopeIteratorScopeType, allocator<ScopeIteratorScopeType>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<ObjectRequest, allocator<ObjectRequest>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ObjectRequest, allocator<ObjectRequest>>) {
        vector::<ObjectRequest, allocator<ObjectRequest>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<SnapshotScopeId, allocator<SnapshotScopeId>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SnapshotScopeId, allocator<SnapshotScopeId>>) {
        vector::<SnapshotScopeId, allocator<SnapshotScopeId>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<SnapshotSourceScopeData>, allocator<Ptr<SnapshotSourceScopeData>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<SnapshotSourceScopeData>, allocator<Ptr<SnapshotSourceScopeData>>>) {
        vector::<Ptr<SnapshotSourceScopeData>, allocator<Ptr<SnapshotSourceScopeData>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<SnapshotSourceScopeData, allocator<SnapshotSourceScopeData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SnapshotSourceScopeData, allocator<SnapshotSourceScopeData>>) {
        vector::<SnapshotSourceScopeData, allocator<SnapshotSourceScopeData>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<FlagAndName, allocator<FlagAndName>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<FlagAndName, allocator<FlagAndName>>) {
        vector::<FlagAndName, allocator<FlagAndName>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Float32, allocator<Float32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Float32, allocator<Float32>>) {
        vector::<Float32, allocator<Float32>>::destroy(&*this)
    }
}

impl rt::Destroy for VectorFixedArrayHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFixedArrayHandle) { VectorFixedArrayHandle::destroy(&*this) }
}

impl rt::Destroy for VectorHeapNumberHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorHeapNumberHandle) { VectorHeapNumberHandle::destroy(&*this) }
}

impl rt::Destroy for VectorJSArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorJSArray) { VectorJSArray::destroy(&*this) }
}

impl rt::Destroy for VectorMapHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorMapHandle) { VectorMapHandle::destroy(&*this) }
}

impl rt::Destroy for VectorStringHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringHandle) { VectorStringHandle::destroy(&*this) }
}

impl rt::Destroy for VectorWasmExportedFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmExportedFunction) { VectorWasmExportedFunction::destroy(&*this) }
}

impl rt::Destroy for vector<MicrotaskQueueTestConfig, allocator<MicrotaskQueueTestConfig>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MicrotaskQueueTestConfig, allocator<MicrotaskQueueTestConfig>>) {
        vector::<MicrotaskQueueTestConfig, allocator<MicrotaskQueueTestConfig>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<ParkedThread>, allocator<Ptr<ParkedThread>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<ParkedThread>, allocator<Ptr<ParkedThread>>>) {
        vector::<Ptr<ParkedThread>, allocator<Ptr<ParkedThread>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<PositionTableEntry, allocator<PositionTableEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PositionTableEntry, allocator<PositionTableEntry>>) {
        vector::<PositionTableEntry, allocator<PositionTableEntry>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<PropertyDetails, allocator<PropertyDetails>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<PropertyDetails, allocator<PropertyDetails>>) {
        vector::<PropertyDetails, allocator<PropertyDetails>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<RunningThread>, allocator<Ptr<RunningThread>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<RunningThread>, allocator<Ptr<RunningThread>>>) {
        vector::<Ptr<RunningThread>, allocator<Ptr<RunningThread>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<FunctionId, allocator<FunctionId>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<FunctionId, allocator<FunctionId>>) {
        vector::<FunctionId, allocator<FunctionId>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Segment>, allocator<Ptr<Segment>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Segment>, allocator<Ptr<Segment>>>) {
        vector::<Ptr<Segment>, allocator<Ptr<Segment>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<SegmentedTableBaseSegmentBase, allocator<SegmentedTableBaseSegmentBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SegmentedTableBaseSegmentBase, allocator<SegmentedTableBaseSegmentBase>>) {
        vector::<SegmentedTableBaseSegmentBase, allocator<SegmentedTableBaseSegmentBase>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Simd128, allocator<Simd128>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Simd128, allocator<Simd128>>) {
        vector::<Simd128, allocator<Simd128>>::destroy(&*this)
    }
}

impl rt::Destroy for VectorFixedArrayTagged {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFixedArrayTagged) { VectorFixedArrayTagged::destroy(&*this) }
}

impl rt::Destroy for vector<TaggedObject, allocator<TaggedObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TaggedObject, allocator<TaggedObject>>) {
        vector::<TaggedObject, allocator<TaggedObject>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<TokenValue, allocator<TokenValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TokenValue, allocator<TokenValue>>) {
        vector::<TokenValue, allocator<TokenValue>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<WasmCodePointer, allocator<WasmCodePointer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<WasmCodePointer, allocator<WasmCodePointer>>) {
        vector::<WasmCodePointer, allocator<WasmCodePointer>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<AllocatedOperand, allocator<AllocatedOperand>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<AllocatedOperand, allocator<AllocatedOperand>>) {
        vector::<AllocatedOperand, allocator<AllocatedOperand>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<ConstantOperand, allocator<ConstantOperand>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ConstantOperand, allocator<ConstantOperand>>) {
        vector::<ConstantOperand, allocator<ConstantOperand>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<InstructionOperand, allocator<InstructionOperand>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<InstructionOperand, allocator<InstructionOperand>>) {
        vector::<InstructionOperand, allocator<InstructionOperand>>::destroy(&*this)
    }
}

impl rt::Destroy for VectorI32PersistentMapBadHash {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32PersistentMapBadHash) { VectorI32PersistentMapBadHash::destroy(&*this) }
}

impl rt::Destroy for VectorI32PersistentMapI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorI32PersistentMapI32) { VectorI32PersistentMapI32::destroy(&*this) }
}

impl rt::Destroy for vector<WriteBarrierKind, allocator<WriteBarrierKind>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<WriteBarrierKind, allocator<WriteBarrierKind>>) {
        vector::<WriteBarrierKind, allocator<WriteBarrierKind>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<graph::Block>, allocator<Ptr<graph::Block>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<graph::Block>, allocator<Ptr<graph::Block>>>) {
        vector::<Ptr<graph::Block>, allocator<Ptr<graph::Block>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Node>, allocator<Ptr<Node>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Node>, allocator<Ptr<Node>>>) {
        vector::<Ptr<Node>, allocator<Ptr<Node>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Ptr<InternalFieldData>, allocator<Ptr<InternalFieldData>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<InternalFieldData>, allocator<Ptr<InternalFieldData>>>) {
        vector::<Ptr<InternalFieldData>, allocator<Ptr<InternalFieldData>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<DebugSideTableEntry, allocator<DebugSideTableEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<DebugSideTableEntry, allocator<DebugSideTableEntry>>) {
        vector::<DebugSideTableEntry, allocator<DebugSideTableEntry>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<AddressType, allocator<AddressType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<AddressType, allocator<AddressType>>) {
        vector::<AddressType, allocator<AddressType>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<CompileType, allocator<CompileType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<CompileType, allocator<CompileType>>) {
        vector::<CompileType, allocator<CompileType>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<FuzzBinopOp, allocator<FuzzBinopOp>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>) {
        vector::<FuzzBinopOp, allocator<FuzzBinopOp>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<FuzzExtMulPairwiseTree, allocator<FuzzExtMulPairwiseTree>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<FuzzExtMulPairwiseTree, allocator<FuzzExtMulPairwiseTree>>) {
        vector::<FuzzExtMulPairwiseTree, allocator<FuzzExtMulPairwiseTree>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<Nullability, allocator<Nullability>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Nullability, allocator<Nullability>>) {
        vector::<Nullability, allocator<Nullability>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<RefTypeKind, allocator<RefTypeKind>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<RefTypeKind, allocator<RefTypeKind>>) {
        vector::<RefTypeKind, allocator<RefTypeKind>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<TrapHandlerStyle, allocator<TrapHandlerStyle>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TrapHandlerStyle, allocator<TrapHandlerStyle>>) {
        vector::<TrapHandlerStyle, allocator<TrapHandlerStyle>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<WasmCodeRange, allocator<WasmCodeRange>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<WasmCodeRange, allocator<WasmCodeRange>>) {
        vector::<WasmCodeRange, allocator<WasmCodeRange>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<ArrayType, allocator<ArrayType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ArrayType, allocator<ArrayType>>) {
        vector::<ArrayType, allocator<ArrayType>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<FieldType, allocator<FieldType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<FieldType, allocator<FieldType>>) {
        vector::<FieldType, allocator<FieldType>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<FunctionType, allocator<FunctionType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<FunctionType, allocator<FunctionType>>) {
        vector::<FunctionType, allocator<FunctionType>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<Module, allocator<Module>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Module, allocator<Module>>) {
        vector::<Module, allocator<Module>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<NumType, allocator<NumType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<NumType, allocator<NumType>>) {
        vector::<NumType, allocator<NumType>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<RecursionGroup, allocator<RecursionGroup>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<RecursionGroup, allocator<RecursionGroup>>) {
        vector::<RecursionGroup, allocator<RecursionGroup>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<RefType, allocator<RefType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<RefType, allocator<RefType>>) {
        vector::<RefType, allocator<RefType>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<StructType, allocator<StructType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<StructType, allocator<StructType>>) {
        vector::<StructType, allocator<StructType>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<SubType, allocator<SubType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SubType, allocator<SubType>>) {
        vector::<SubType, allocator<SubType>>::destroy_2(&*this)
    }
}

impl rt::Destroy for vector<ValType, allocator<ValType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ValType, allocator<ValType>>) {
        vector::<ValType, allocator<ValType>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<EnvelopeEncoder, allocator<EnvelopeEncoder>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<EnvelopeEncoder, allocator<EnvelopeEncoder>>) {
        vector::<EnvelopeEncoder, allocator<EnvelopeEncoder>>::destroy(&*this)
    }
}

impl VectorObjectTracedReference {
    #[inline]
    pub unsafe fn reserve_object(&self, __n: usize) {
        if __n > self.capacity() {
            if __n > self.max_size() {
                Self::__throw_length_error();
            }
            rt::scoped!(
                __split_buffer<TracedReference<Object>>,
                v = __split_buffer::new(__n, self.size(), *self.__layout.__alloc_mut())
            );
            self.__layout.__relocate_split_buffer_ref_2(v.p());
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_object(
        &self,
        __args: Ptr<Isolate>,
        __args_2: Local<Object>,
    ) -> Ptr<TracedReference<Object>> {
        rt::scoped!(
            __split_buffer<TracedReference<Object>>,
            v = __split_buffer::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<TracedReference<Object>>>::construct_with_2_args_ref_2(
            *self.__layout.__alloc_mut(),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_split_buffer_ref_2(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_object(
        &self,
        __args: Ptr<Isolate>,
        __args_2: Local<Object>,
    ) -> Ptr<TracedReference<Object>> {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<TracedReference<Object>>>::construct_with_2_args_ref_2(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                __args,
                __args_2,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_object(__args, __args_2);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }
}

impl VectorEphemeronKey {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ephemeron_key(
        &self,
        __args: Ptr<Ptr<EphemeronKey>>,
    ) -> Ptr<BasicPersistent<EphemeronKey, StrongPersistentPolicy>> {
        rt::scoped!(
            __split_buffer<BasicPersistent<EphemeronKey, StrongPersistentPolicy>>,
            v = __split_buffer::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::<allocator<BasicPersistent<EphemeronKey, StrongPersistentPolicy>>>::construct_with_arg::<
            _,
            Ptr<Ptr<EphemeronKey>>,
            _,
            _,
            0,
            0,
            false,
        >(*self.__layout.__alloc_mut(), end, *__args);
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_split_buffer_ref_4(v.p());
        end
    }
}

impl vector<DebugSideTableEntry, allocator<DebugSideTableEntry>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_debug_side_table_entry(
        &self,
        __args: Ptr<i32>,
        __args_2: Ptr<vector<EntryValue, allocator<EntryValue>>>,
    ) -> Ptr<DebugSideTableEntry> {
        rt::scoped!(
            __split_buffer<DebugSideTableEntry>,
            v = __split_buffer::new(
                self.__recommend(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = v.end();
        allocator_traits::construct_with_2_args_allocator(*self.__layout.__alloc_mut(), end, *__args, __args_2);
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_split_buffer_ref(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_debug_side_table_entry(
        &self,
        __args: Ptr<i32>,
        __args_2: Ptr<vector<EntryValue, allocator<EntryValue>>>,
    ) -> Ptr<DebugSideTableEntry> {
        if self.size() != self.capacity() {
            allocator_traits::construct_with_2_args_allocator(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                *__args,
                __args_2,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_debug_side_table_entry(__args, __args_2);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }
}

impl vector<SourceModuleSpec, allocator<SourceModuleSpec>> {
    #[inline]
    pub unsafe fn emplace_source_module_spec(
        &self,
        __position: __wrap_iter<Ptr<SourceModuleSpec>>,
        __args: Ptr<SourceModuleSpec>,
    ) -> __wrap_iter<Ptr<SourceModuleSpec>> {
        let mut p = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if self.size() != self.capacity() {
            let end = self.__layout.__end_ptr_mut();
            if p == end {
                self.__emplace_back_assume_capacity(__args);
            } else {
                rt::object!(
                    __temp_value<SourceModuleSpec>,
                    tmp = __temp_value::<SourceModuleSpec>::construct::<SourceModuleSpec, Ptr<SourceModuleSpec>>(
                        self.__layout.__alloc_mut(),
                        __args
                    )
                );
                self.__move_range(p, end, p.add(1));
                p.assign_move(tmp.get());
            }
        } else {
            rt::scoped!(
                __split_buffer<SourceModuleSpec>,
                v = __split_buffer::new(
                    self.__recommend(self.size().wrapping_add(1)),
                    rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                    *self.__layout.__alloc_mut()
                )
            );
            v.emplace_back(__args);
            p = self.__layout.__relocate_with_pivot_split_buffer_ref(v.p(), p);
        }
        self.__make_iter(p)
    }
}

impl vector<Module, allocator<Module>> {
    #[inline]
    pub unsafe fn emplace_module(
        &self,
        __position: __wrap_iter<Ptr<Module>>,
        __args: Ptr<Module>,
    ) -> __wrap_iter<Ptr<Module>> {
        let mut p = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if self.size() != self.capacity() {
            let end = self.__layout.__end_ptr_mut();
            if p == end {
                self.__emplace_back_assume_capacity(__args);
            } else {
                rt::object!(
                    __temp_value<Module>,
                    tmp = __temp_value::<Module>::construct::<Module, Ptr<Module>>(self.__layout.__alloc_mut(), __args)
                );
                self.__move_range(p, end, p.add(1));
                p.assign_move(tmp.get());
            }
        } else {
            rt::scoped!(
                __split_buffer<Module>,
                v = __split_buffer::new(
                    self.__recommend(self.size().wrapping_add(1)),
                    rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                    *self.__layout.__alloc_mut()
                )
            );
            v.emplace_back(__args);
            p = self.__layout.__relocate_with_pivot_split_buffer_ref(v.p(), p);
        }
        self.__make_iter(p)
    }
}

impl vector<RecursionGroup, allocator<RecursionGroup>> {
    #[inline]
    pub unsafe fn emplace_recursion_group(
        &self,
        __position: __wrap_iter<Ptr<RecursionGroup>>,
        __args: Ptr<RecursionGroup>,
    ) -> __wrap_iter<Ptr<RecursionGroup>> {
        let mut p = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if self.size() != self.capacity() {
            let end = self.__layout.__end_ptr_mut();
            if p == end {
                self.__emplace_back_assume_capacity(__args);
            } else {
                rt::object!(
                    __temp_value<RecursionGroup>,
                    tmp = __temp_value::<RecursionGroup>::construct::<RecursionGroup, Ptr<RecursionGroup>>(
                        self.__layout.__alloc_mut(),
                        __args
                    )
                );
                self.__move_range(p, end, p.add(1));
                p.assign_move(tmp.get());
            }
        } else {
            rt::scoped!(
                __split_buffer<RecursionGroup>,
                v = __split_buffer::new(
                    self.__recommend(self.size().wrapping_add(1)),
                    rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                    *self.__layout.__alloc_mut()
                )
            );
            v.emplace_back(__args);
            p = self.__layout.__relocate_with_pivot_split_buffer_ref(v.p(), p);
        }
        self.__make_iter(p)
    }
}

impl vector<SubType, allocator<SubType>> {
    #[inline]
    pub unsafe fn emplace_sub_type(
        &self,
        __position: __wrap_iter<Ptr<SubType>>,
        __args: Ptr<SubType>,
    ) -> __wrap_iter<Ptr<SubType>> {
        let mut p = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if self.size() != self.capacity() {
            let end = self.__layout.__end_ptr_mut();
            if p == end {
                self.__emplace_back_assume_capacity(__args);
            } else {
                rt::object!(
                    __temp_value<SubType>,
                    tmp = __temp_value::<SubType>::construct::<SubType, Ptr<SubType>>(
                        self.__layout.__alloc_mut(),
                        __args
                    )
                );
                self.__move_range(p, end, p.add(1));
                p.assign_move(tmp.get());
            }
        } else {
            rt::scoped!(
                __split_buffer<SubType>,
                v = __split_buffer::new(
                    self.__recommend(self.size().wrapping_add(1)),
                    rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                    *self.__layout.__alloc_mut()
                )
            );
            v.emplace_back(__args);
            p = self.__layout.__relocate_with_pivot_split_buffer_ref(v.p(), p);
        }
        self.__make_iter(p)
    }
}

impl vector<ValType, allocator<ValType>> {
    #[inline]
    pub unsafe fn emplace_val_type(
        &self,
        __position: __wrap_iter<Ptr<ValType>>,
        __args: Ptr<ValType>,
    ) -> __wrap_iter<Ptr<ValType>> {
        let mut p = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if self.size() != self.capacity() {
            let end = self.__layout.__end_ptr_mut();
            if p == end {
                self.__emplace_back_assume_capacity(__args);
            } else {
                rt::local!(
                    __temp_value<ValType>,
                    tmp = __temp_value::<ValType>::construct::<ValType, Ptr<ValType>>(
                        self.__layout.__alloc_mut(),
                        __args
                    )
                );
                self.__move_range_3(p, end, p.add(1));
                *p.m() = *tmp.get();
            }
        } else {
            rt::scoped!(
                __split_buffer<ValType>,
                v = __split_buffer::new(
                    self.__recommend(self.size().wrapping_add(1)),
                    rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                    *self.__layout.__alloc_mut()
                )
            );
            v.emplace_back_val_type(__args);
            p = self.__layout.__relocate_with_pivot(v.p(), p);
        }
        self.__make_iter(p)
    }
}

impl vector<RegexpDFAState, allocator<RegexpDFAState>> {
    #[inline]
    pub unsafe fn resize_regexp_dfa_state(&self, __new_size: usize) {
        let current_size = self.size();
        if current_size < __new_size {
            if __new_size <= self.capacity() {
                self.__construct_at_end_2(__new_size.wrapping_sub(current_size));
            } else {
                rt::scoped!(
                    __split_buffer<RegexpDFAState>,
                    v = __split_buffer::new(self.__recommend(__new_size), current_size, *self.__layout.__alloc_mut())
                );
                v.__construct_at_end_2(__new_size.wrapping_sub(current_size));
                self.__layout.__relocate_split_buffer_ref(v.p());
            }
        } else if current_size > __new_size {
            self.__destruct_at_end_ptr(self.__layout.__begin_ptr_mut().add(__new_size));
        }
    }
}

impl VectorBool {
    #[inline]
    pub unsafe fn begin(&self) -> __bit_iterator<Self, true> { self.__make_iter(0) }

    #[inline]
    pub unsafe fn end(&self) -> __bit_iterator<Self, true> { self.__make_iter(self.__size) }

    #[inline]
    pub unsafe fn __init_with_size(
        &self,
        __first: __bit_iterator<Self, true>,
        __last: __bit_iterator<Self, true>,
        __n: usize,
    ) {
        rt::local!(__exception_guard_noexceptions<vector_destroy_vector>, mut guard = __make_exception_guard::<vector_destroy_vector, __exception_guard_noexceptions<vector_destroy_vector>>(vector_destroy_vector::new(self.p())));
        if __n > 0 {
            self.__vallocate(__n);
            self.__construct_at_end_vector(__first, __last, __n);
        }
        guard.__complete();
    }

    #[inline]
    pub unsafe fn __make_iter(&self, __pos: usize) -> __bit_iterator<Self, true> {
        __bit_iterator::new(self.__begin.add(__pos / 64), (__pos % 64) as u32)
    }

    #[inline]
    pub unsafe fn __construct_at_end_ptr(&self, __first: Ptr<bool>, __last: Ptr<bool>, __n: usize) {
        __copy(__first, __last, self.end_mut());
        self.m().__size = self.__size.wrapping_add(__n);
        // Ensure uninitialized leading bits in the last word are set to zero
        if self.end_mut().__ctz != 0 {
            fill_n::<_, u32, i32>(self.end_mut(), 64u32.wrapping_sub(self.end_mut().__ctz), Ptr::to(&mut 0));
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_vector(
        &self,
        __first: __bit_iterator<Self, true>,
        __last: __bit_iterator<Self, true>,
        __n: usize,
    ) {
        __copy_3::<_, _, __specialized_algorithm_2, UnwrapIterImplFalse<__bit_iterator<Self, true>>>(
            __first,
            __last,
            self.end_mut(),
        );
        self.m().__size = self.__size.wrapping_add(__n);
        // Ensure uninitialized leading bits in the last word are set to zero
        if self.end_mut().__ctz != 0 {
            fill_n::<_, u32, i32>(self.end_mut(), 64u32.wrapping_sub(self.end_mut().__ctz), Ptr::to(&mut 0));
        }
    }

    #[inline]
    pub unsafe fn construct_with_first(&self, __first: __bit_iterator<Self, true>, __last: __bit_iterator<Self, true>) {
        self.m().__begin = Ptr::null();
        self.m().__size = 0;
        self.m().__cap = 0;
        let n = distance(__first, __last) as usize;
        self.__init_with_size(__first, __last, n);
    }

    #[inline]
    pub unsafe fn construct_from_bool(&self, __il: initializer_list<bool>) {
        self.m().__begin = Ptr::null();
        self.m().__size = 0;
        self.m().__cap = 0;
        let n = __il.size();
        if n > 0 {
            self.__vallocate(n);
            self.__construct_at_end_ptr(__il.begin(), __il.end(), n);
        }
    }

    #[inline]
    pub unsafe fn construct_copy(&self, __v: Ptr<Self>) {
        self.m().__begin = Ptr::null();
        self.m().__size = 0;
        self.m().__cap = 0;
        _ = allocator_traits::select_on_container_copy_construction(allocator::<usize> { _empty: 0, _of: PhantomData });
        if __v.size() > 0 {
            self.__vallocate(__v.size());
            copy_n_usize(__v.__begin, Self::__external_cap_to_internal(__v.size()), self.__begin);
            self.m().__size = __v.size();
        }
    }

    #[inline]
    pub unsafe fn new_move(__v: Ptr<Self>) -> Self {
        Self {
            __begin: __exchange_ptr(__v.__begin.p(), Ptr::to(&mut Ptr::null())),
            __size: __exchange_usize(__v.__size.p(), 0),
            __cap: __exchange_usize(__v.__cap.p(), 0),
        }
    }
}
