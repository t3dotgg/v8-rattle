// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__split_buffer

use crate::experimental::fuzztests::modules_fuzztest::{
    DriverActionSpec, EdgeSpec, SourceModuleSpec, StmtSpec, SyntheticModuleKind,
};
use crate::include::v8_script;
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
use crate::include::cppgc::custom_space::CustomSpaceBase;
use crate::include::cppgc::internal::pointer_policies::{
    NoWriteBarrierPolicy, StrongCrossThreadPersistentPolicy, StrongPersistentPolicy, WeakCrossThreadPersistentPolicy,
    WeakPersistentPolicy,
};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_metrics::{WasmModuleCompiled, WasmModuleDecoded, WasmModuleInstantiated};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::String;
use crate::include::v8_script::{CachedData, ConsumeCodeCacheTask};
use crate::include::v8_traced_handle::TracedReference;
use crate::lib::algorithm;
use crate::lib::absl::functional::any_invocable::AnyInvocable_2;
use crate::lib::absl::strings::internal::str_split_internal::raw_view;
use crate::lib::algorithm::move__4;
use crate::lib::array::array;
use crate::lib::filesystem::path;
use crate::lib::iterator::{WrapIterU8Vector, __wrap_iter, distance, move_iterator};
use crate::lib::json::value::Value;
use crate::lib::list::{ListElementOfImplCorpusType, list};
use crate::lib::map::MapI32I32Allocator;
use crate::lib::memory::{
    AllocatorCopyableAnyTuple, AllocatorElementOfImplCorpusTypeTupleCopyableAny,
    AllocatorTraitsElementOfImplCorpusTypeTupleCopyableAny, AllocatorTuple, AllocatorU8DictionaryEntry,
    UniquePtrArray_2, allocator, allocator_traits, default_delete, shared_ptr, unique_ptr,
};
use crate::lib::optional::OptionalASTNode;
use crate::lib::span::span;
use crate::lib::split_buffer::{
    SplitBufferAllocator, SplitBufferConstructTransactionBoolSnapshotTableEntry,
    SplitBufferConstructTransactionBoolWalkState, SplitBufferConstructTransactionCopyableAny,
    SplitBufferConstructTransactionDFAState, SplitBufferConstructTransactionDriverActionSpec,
    SplitBufferConstructTransactionEdgeSpec, SplitBufferConstructTransactionFieldType,
    SplitBufferConstructTransactionFixedArray, SplitBufferConstructTransactionFrag,
    SplitBufferConstructTransactionFrameStateDescriptor, SplitBufferConstructTransactionFuzzBinopOp,
    SplitBufferConstructTransactionFuzzTest, SplitBufferConstructTransactionFuzzTestFuzzerImplInput,
    SplitBufferConstructTransactionI16, SplitBufferConstructTransactionI32SnapshotTableEntry,
    SplitBufferConstructTransactionI32SnapshotTableEntry_2, SplitBufferConstructTransactionI32Vector,
    SplitBufferConstructTransactionI32WalkState, SplitBufferConstructTransactionI8Ptr,
    SplitBufferConstructTransactionInstructionPtr, SplitBufferConstructTransactionModule,
    SplitBufferConstructTransactionNFAThread, SplitBufferConstructTransactionPositionTableEntry,
    SplitBufferConstructTransactionPrefilter, SplitBufferConstructTransactionPrefilterInfo,
    SplitBufferConstructTransactionPrefilterTreeEntry, SplitBufferConstructTransactionRecursionGroup,
    SplitBufferConstructTransactionRegexpAllocator, SplitBufferConstructTransactionRegexpDFAEdge,
    SplitBufferConstructTransactionRegexpDFAState, SplitBufferConstructTransactionRegexpWalkState,
    SplitBufferConstructTransactionSnapshotData, SplitBufferConstructTransactionSnapshotData_4,
    SplitBufferConstructTransactionSnapshotData_5, SplitBufferConstructTransactionSourceModuleSpec,
    SplitBufferConstructTransactionStmtSpec, SplitBufferConstructTransactionStringDictionaryEntry,
    SplitBufferConstructTransactionStringView, SplitBufferConstructTransactionSubType,
    SplitBufferConstructTransactionSyntheticModuleKind, SplitBufferConstructTransactionU16Vector,
    SplitBufferConstructTransactionU8Vector, SplitBufferConstructTransactionValType,
    SplitBufferConstructTransactionValueAllocator, SplitBufferCopyableAnyList, SplitBufferCopyableAnyTuple,
    SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny,
    SplitBufferElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
    SplitBufferElementOfImplCorpusTypeTupleVariant, SplitBufferElementOfImplCorpusTypeVariantI32,
    SplitBufferElementOfImplCorpusTypeVariantU32, SplitBufferFlag, SplitBufferI32List, SplitBufferI32Vector,
    SplitBufferI8, SplitBufferPointerLayoutPtrRecyclingZoneAllocator, SplitBufferSizeLayoutCopyableAnyTupleAllocator,
    SplitBufferSizeLayoutCopyableAnyTupleAllocatorTuple,
    SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleCopyableAny,
    SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny,
    SplitBufferSizeLayoutFixedArrayHandle, SplitBufferSizeLayoutI32DictionaryEntry,
    SplitBufferSizeLayoutStringDictionaryEntry, SplitBufferSizeLayoutU16DictionaryEntry,
    SplitBufferSizeLayoutU8DictionaryEntry, SplitBufferSizeLayoutVariantVariant, SplitBufferString,
    SplitBufferTestInfo, SplitBufferTuple, SplitBufferU16, SplitBufferU8, SplitBufferVariant, __split_buffer,
    __split_buffer_2, __split_buffer_pointer_layout, __split_buffer_size_layout, __split_buffer_size_layout_2,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::TreeNodeI32I32ValueType;
use crate::lib::tuple::{
    TupleArray, TupleCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleElementOfImplCorpusTypeVariantList, TupleFlagVariant,
    TupleI32I32U8, TupleI32I32U8Allocator, TupleI8Variant, TupleList, TupleTuple, TupleU8ListTupleU8, TupleU8ListU8,
    tuple, tuple_13, tuple_1_3, tuple_1_4, tuple_1_5, tuple_4,
};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{PairU8SpanTestObject, pair};
use crate::lib::variant::{
    CopyAssignmentElementOfImplCorpusType, CopyAssignmentElementOfImplCorpusTypeTuple,
    CopyConstructorElementOfImplCorpusType, CopyConstructorStringTuple, TraitsElementOfImplCorpusType, TraitsString,
    VariantCopyableAny, VariantElementOfImplCorpusType, VariantI8TupleU16, VariantI8TupleU8, VariantVariant, variant,
    variant_3,
};
use crate::lib::vector::vector;
use crate::opaque::UntracedMemberTag;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, FrameStateDescriptor, Instruction, InstructionOperand, LocationOperand,
};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::persistent_map::PersistentMapI32;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::graph;
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry, SnapshotTableEntryNoKeyData, SnapshotTableSnapshotData,
};
use crate::src::copies::lib::tuple::TupleBool;
use crate::src::debug::debug_interface::ScopeIteratorScopeType;
use crate::src::debug::interface_types::Location;
use crate::src::handles::handles::{DirectHandleUnchecked, Handle};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::maglev::hamt::IteratorStackEntry;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::tagged::Tagged;
use crate::src::parsing::token::TokenValue;
use crate::src::profiler::heap_snapshot_generator::HeapGraphEdge;
use crate::src::regexp::regexp_nodes;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::segmented_table::SegmentedTableBaseSegmentBase;
use crate::src::tasks::cancelable_task::TryAbortResult;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_objects::WasmExportedFunction;
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneIntAllocator};
use crate::src::zone::zone_segment::Segment;
use crate::test_::common::collector::CollectorChunk;
use crate::test_::unittests::api::deserialize_unittest::{DeserializeThread, MergeThread};
use crate::test_::unittests::base::utils::random_number_generator_unittest::RandomNumberGeneratorTest;
use crate::test_::unittests::common::ptr_compr_cage_unittest::IsolateAllocatingThread;
use crate::test_::unittests::compiler::js_operator_unittest;
use crate::test_::unittests::compiler::backend::instruction_sequence_unittest::{BlockCompletion, LoopData};
use crate::test_::unittests::compiler::backend::turboshaft_instruction_selector_unittest::{
    TurboshaftInstructionSelectorAddSub128Test, TurboshaftInstructionSelectorBranchIfOverflowTest,
    TurboshaftInstructionSelectorChangeInt32ToInt64Test, TurboshaftInstructionSelectorChangeUint32ToUint64Test,
    TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, TurboshaftInstructionSelectorMemoryAccessTest,
    TurboshaftInstructionSelectorSIMDArchShuffleTest, TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
    TurboshaftInstructionSelectorSIMDSwizzleConstantTest, TurboshaftInstructionSelectorTestWithParam,
};
use crate::test_::unittests::compiler::common_operator_unittest::{CommonSharedOperatorTest, SharedOperator};
use crate::test_::unittests::compiler::js_operator_unittest::JSSharedOperatorTest;
use crate::test_::unittests::compiler::machine_operator_unittest::{MachineLoadOperatorTest, MachineStoreOperatorTest};
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::SlotConstraintTest;
use crate::test_::unittests::compiler::simplified_operator_unittest::{
    PureOperator, SimplifiedElementAccessOperatorTest, SimplifiedPureOperatorTest,
};
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{
    BoundedLoop, BoundedPartialLoop, LoopUnrollingAnalyzerPartialUnrollTest, LoopUnrollingAnalyzerSmallLoopTest,
};
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTestKeyDataTestTestBodyData, TestBodyKeyData,
};
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
use crate::test_::unittests::copies::lib::algorithm::move_;
use crate::test_::unittests::copies::lib::memory::{
    __uninitialized_allocator_relocate_copyable_any_allocator,
    __uninitialized_allocator_relocate_copyable_any_allocator_2, __uninitialized_allocator_relocate_copyable_any_tuple,
    __uninitialized_allocator_relocate_element_of_impl_corpus_type,
    __uninitialized_allocator_relocate_element_of_impl_corpus_type_2,
    __uninitialized_allocator_relocate_element_of_impl_corpus_type_3, __uninitialized_allocator_relocate_i32,
    __uninitialized_allocator_relocate_u8, __uninitialized_allocator_relocate_value,
    __uninitialized_allocator_relocate_variant_list, __uninitialized_allocator_relocate_variant_variant,
};
use crate::test_::unittests::copies::lib::tuple::{
    TupleBoolBool, TupleCopyableAny, TupleCopyableAnyCopyableAny, TupleElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeVariant,
    TupleElementOfImplCorpusTypeVariantVariant, TupleF64, TupleI32TestCaseData, TupleI32VectorI32, TupleI8,
    TupleMachineRepresentationMachineRepresentation, TupleMachineRepresentationMachineType, TupleParameterType,
    TupleStringBasicStringCopyableAny, TupleStringBasicStringI8, TupleStringBasicStringString,
    TupleU8ElementOfImplCorpusType, TupleU8Tuple, TupleValueTypeSharedFlagSharedFlagTag, TupleVariant,
};
use crate::test_::unittests::execution::microtask_queue_unittest::{MicrotaskQueueTest, MicrotaskQueueTestConfig};
use crate::test_::unittests::flags::flag_definitions_unittest::{ExperimentalFlagImplicationTest, FlagAndName};
use crate::test_::unittests::heap::concurrent_allocation_unittest::{
    ConcurrentAllocationThread, LargeObjectConcurrentAllocationThread,
};
use crate::test_::unittests::heap::cppgc::{member_unittest, sweeper_unittest};
use crate::test_::unittests::heap::cppgc::allocation_unittest::TestAllocationSamplerAllocation;
use crate::test_::unittests::heap::cppgc::free_list_unittest::Block;
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::EphemeronKey;
use crate::test_::unittests::heap::global_handles_unittest::TracedReferenceWrapper;
use crate::test_::unittests::heap::global_safepoint_unittest::InfiniteLooperThread;
use crate::test_::unittests::heap::inner_pointer_resolution_unittest::ObjectRequest;
use crate::test_::unittests::heap::safepoint_unittest::{ParkedThread, RunningThread};
use crate::test_::unittests::heap::shared_heap_unittest::{
    SharedFixedArrayAllocationThread, SharedLargeOldSpaceAllocationThread, SharedMapSpaceAllocationThread,
    SharedOldSpaceAllocationThread, SharedTrustedLargeObjectSpaceAllocationThread, SharedTrustedSpaceAllocationThread,
    TrustedToSharedTrustedPointerOnClient,
};
use crate::test_::unittests::interpreter::bytecode_generator_unittest::{BytecodeGeneratorTest, GoldenCase};
use crate::test_::unittests::interpreter::bytecode_register_optimizer_unittest::RegisterTransfer;
use crate::test_::unittests::interpreter::source_positions_unittest::SourcePositionTest;
use crate::test_::unittests::parser::scanner_streams_unittest::ChunkSourceChunk;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{
    SnapshotScopeId, SnapshotSourceScopeData, VariableDefinition,
};
use crate::test_::unittests::sandbox::bytecode_verifier_unittest::BytecodeVerifierForbiddenRuntimeFunctionTest;
use crate::test_::unittests::snapshot::serialize_unittest::InternalFieldData;
use crate::test_::unittests::strings::shared_strings_unittest::{OneByteResource, TwoByteResource};
use crate::test_::unittests::utils::identity_map_unittest::IdentityMapOnClientThread;
use crate::test_::unittests::wasm::function_body_decoder_unittest::{
    FunctionBodyDecoderTestAtomicInvalidPacked, FunctionBodyDecoderTestOnBothMemoryTypes,
    FunctionBodyDecoderTestTable64,
};
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
use crate::test_::unittests::wasm::memory_protection_unittest::ParameterizedMemoryProtectionTestWithSignalHandling;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzBinopOp;
use crate::test_::unittests::wasm::trap_handler_native_unittest::{TrapHandlerStyle, TrapHandlerTest};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, Module, RecursionGroup, SubType, ValType};
use crate::test_::unittests::wasm::wasm_usecounters::{CompileType, WasmUseCounterTest};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFAEdge, RegexpDFAState, StateTransition,
};
use crate::third_party::fuzztest::src::fuzztest::internal::io::FilePathAndData;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImplInput};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ExpectationBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher, MatcherDescriberInterface, MatcherString, MatcherUseCounterFeature,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    InstantiationInfo, InstantiationInfoFunctionBodyDecoderTestAtomicInvalid,
    InstantiationInfoFunctionBodyDecoderTestAtomicRMWInvalid, ParameterizedTestSuiteInfoBase,
    ParameterizedTestSuiteInfoTestInfo, ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicInvalid,
    ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicRMWInvalid,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first_test::TestObject;
use crate::third_party::re2::src::re2::compile::Frag;
use crate::third_party::re2::src::re2::dfa::DFAState;
use crate::third_party::re2::src::re2::nfa::NFAThread;
use crate::third_party::re2::src::re2::parse::{Frame, Splice};
use crate::third_party::re2::src::re2::prefilter::{Prefilter, PrefilterInfo};
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTreeEntry;
use crate::third_party::re2::src::re2::prog::ProgInst;
use crate::third_party::re2::src::re2::re2::RE2;
use crate::third_party::re2::src::re2::regexp::{Regexp, RuneRange};
use crate::third_party::re2::src::re2::walker::WalkState;

impl __split_buffer_size_layout<__split_buffer<MapI32I32Allocator>, MapI32I32Allocator> {
    /// Relocates the objects in the range `[__first, __first + __n)` to the front of the buffer, then
    /// swaps `__first`, `__n`, and `__capacity` with `__begin_`, `__size_`, and `__capacity_`,
    /// respectively.
    ///
    /// Precondition: `__front_spare() == __n`.
    /// Exceptions: This function has a strong exception guarantee.
    #[inline]
    pub unsafe fn __relocate_i32(
        this: *mut Self,
        __first: *mut *mut MapI32I32Allocator,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_i32(
            &raw mut (*this).__front_cap as *mut allocator<MapI32I32Allocator>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }
}

impl SplitBufferSizeLayoutCopyableAnyTupleAllocator {
    #[inline]
    pub unsafe fn __relocate_copyable_any_split_buffer(
        this: *mut Self,
        __first: *mut *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_copyable_any_allocator(
            &raw mut (*this).__front_cap as *mut AllocatorCopyableAnyTuple,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }
}

impl SplitBufferSizeLayoutCopyableAnyTupleAllocatorTuple {
    #[inline]
    pub unsafe fn __relocate_copyable_any_split_buffer(
        this: *mut Self,
        __first: *mut *mut tuple<CopyableAny, CopyableAny, CopyableAny>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_copyable_any_allocator_2(
            &raw mut (*this).__front_cap as *mut allocator<tuple<CopyableAny, CopyableAny, CopyableAny>>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }
}

impl SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny {
    #[inline]
    pub unsafe fn __relocate_element_of_impl_corpus_type(
        this: *mut Self,
        __first: *mut *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_element_of_impl_corpus_type(
            &raw mut (*this).__front_cap as *mut allocator<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }
}

impl SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleCopyableAny {
    #[inline]
    pub unsafe fn __relocate_element_of_impl_corpus_type(
        this: *mut Self,
        __first: *mut *mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_element_of_impl_corpus_type_2(
            &raw mut (*this).__front_cap as *mut AllocatorElementOfImplCorpusTypeTupleCopyableAny,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }
}

impl
    __split_buffer_size_layout<
        __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    >
{
    #[inline]
    pub unsafe fn __relocate_element_of_impl_corpus_type(
        this: *mut Self,
        __first: *mut *mut TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_element_of_impl_corpus_type_3(
            &raw mut (*this).__front_cap as *mut allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }
}

impl __split_buffer_size_layout<__split_buffer<TupleU8ListTupleU8>, TupleU8ListTupleU8> {
    #[inline]
    pub unsafe fn __relocate_u8(
        this: *mut Self,
        __first: *mut *mut TupleU8ListTupleU8,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_u8(
            &raw mut (*this).__front_cap as *mut allocator<TupleU8ListTupleU8>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }
}

impl SplitBufferSizeLayoutVariantVariant {
    #[inline]
    pub unsafe fn __relocate_variant_variant(
        this: *mut Self,
        __first: *mut *mut TupleList<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_variant_variant(
            &raw mut (*this).__front_cap as *mut AllocatorTuple,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }
}

impl __split_buffer_size_layout<__split_buffer<TupleCopyableAnyTupleCopyableAny>, TupleCopyableAnyTupleCopyableAny> {
    #[inline]
    pub unsafe fn __relocate_copyable_any_tuple(
        this: *mut Self,
        __first: *mut *mut TupleCopyableAnyTupleCopyableAny,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_copyable_any_tuple(
            &raw mut (*this).__front_cap as *mut allocator<TupleCopyableAnyTupleCopyableAny>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }
}

impl
    __split_buffer_size_layout<
        __split_buffer<TupleElementOfImplCorpusTypeVariantList>,
        TupleElementOfImplCorpusTypeVariantList,
    >
{
    #[inline]
    pub unsafe fn __relocate_variant_list(
        this: *mut Self,
        __first: *mut *mut TupleElementOfImplCorpusTypeVariantList,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_variant_list(
            &raw mut (*this).__front_cap as *mut allocator<TupleElementOfImplCorpusTypeVariantList>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }
}

impl __split_buffer_size_layout<__split_buffer<Value>, Value> {
    /// Relocates the objects in the range `[__first, __pivot)` to the front of the buffer, the
    /// objects in `[__pivot, __first + __n)` to the back of the buffer, then swaps `__first`, `__n`,
    /// and `__capacity` with `__begin_`, `__size_`, and `__capacity_`, respectively.
    ///
    /// Preconditions:
    ///   * `__front_spare() == __pivot - __first`
    ///   * `__back_spare() == __last - __pivot`
    /// Exceptions: This function has a strong exception guarantee if `__first == __pivot` or
    /// `__first + __n == __pivot`.
    #[inline]
    pub unsafe fn __relocate_with_pivot_value(
        this: *mut Self,
        __pivot: *mut Value,
        __first: *mut *mut Value,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut Value {
        let result = (*this).__begin;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_value(
            &raw mut (*this).__front_cap as *mut allocator<Value>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size = (*this).__size.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_value(
            &raw mut (*this).__front_cap as *mut allocator<Value>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin = new_begin;
        (*this).__size = (*this).__size.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
        result
    }
}

impl rt::Destroy for SplitBufferConstructTransactionValueAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionValueAllocator) {
        SplitBufferConstructTransactionValueAllocator::destroy::<__split_buffer_size_layout<__split_buffer<Value>, Value>>(
            this,
        )
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI8Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI8Ptr) {
        SplitBufferConstructTransactionI8Ptr::destroy::<__split_buffer_size_layout<__split_buffer<*mut i8>, *mut i8>>(
            this,
        )
    }
}

impl rt::Destroy for SplitBufferConstructTransactionCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionCopyableAny) {
        SplitBufferConstructTransactionCopyableAny::destroy::<
            __split_buffer_size_layout<__split_buffer<CopyableAny>, CopyableAny>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionStringDictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionStringDictionaryEntry) {
        SplitBufferConstructTransactionStringDictionaryEntry::destroy::<SplitBufferSizeLayoutStringDictionaryEntry>(
            this,
        )
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI32Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI32Vector) {
        SplitBufferConstructTransactionI32Vector::destroy::<SplitBufferSizeLayoutI32DictionaryEntry>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionU8Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionU8Vector) {
        SplitBufferConstructTransactionU8Vector::destroy::<SplitBufferSizeLayoutU8DictionaryEntry>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionU16Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionU16Vector) {
        SplitBufferConstructTransactionU16Vector::destroy::<SplitBufferSizeLayoutU16DictionaryEntry>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionFuzzTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFuzzTest) {
        SplitBufferConstructTransactionFuzzTest::destroy::<__split_buffer_pointer_layout<*mut FuzzTest>>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionFuzzTestFuzzerImplInput {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFuzzTestFuzzerImplInput) {
        SplitBufferConstructTransactionFuzzTestFuzzerImplInput::destroy::<
            __split_buffer_pointer_layout<*mut FuzzTestFuzzerImplInput>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionRegexpDFAEdge {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionRegexpDFAEdge) {
        SplitBufferConstructTransactionRegexpDFAEdge::destroy::<
            __split_buffer_size_layout<__split_buffer<RegexpDFAEdge>, RegexpDFAEdge>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionRegexpDFAState {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionRegexpDFAState) {
        SplitBufferConstructTransactionRegexpDFAState::destroy::<
            __split_buffer_size_layout<__split_buffer<RegexpDFAState>, RegexpDFAState>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDFAState {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDFAState) {
        SplitBufferConstructTransactionDFAState::destroy::<__split_buffer_pointer_layout<*mut *mut DFAState>>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionNFAThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionNFAThread) {
        SplitBufferConstructTransactionNFAThread::destroy::<__split_buffer_pointer_layout<*mut NFAThread>>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionPrefilter {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionPrefilter) {
        SplitBufferConstructTransactionPrefilter::destroy::<
            __split_buffer_size_layout<__split_buffer<*mut Prefilter>, *mut Prefilter>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionPrefilterTreeEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionPrefilterTreeEntry) {
        SplitBufferConstructTransactionPrefilterTreeEntry::destroy::<
            __split_buffer_size_layout<__split_buffer<PrefilterTreeEntry>, PrefilterTreeEntry>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionRegexpAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionRegexpAllocator) {
        SplitBufferConstructTransactionRegexpAllocator::destroy::<
            __split_buffer_size_layout<__split_buffer<*mut Regexp>, *mut Regexp>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionBoolWalkState {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionBoolWalkState) {
        SplitBufferConstructTransactionBoolWalkState::destroy::<__split_buffer_pointer_layout<*mut WalkState<bool>>>(
            this,
        )
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI32WalkState {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI32WalkState) {
        SplitBufferConstructTransactionI32WalkState::destroy::<__split_buffer_pointer_layout<*mut WalkState<i32>>>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionFrag {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFrag) {
        SplitBufferConstructTransactionFrag::destroy::<__split_buffer_pointer_layout<*mut WalkState<Frag>>>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionPrefilterInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionPrefilterInfo) {
        SplitBufferConstructTransactionPrefilterInfo::destroy::<
            __split_buffer_pointer_layout<*mut WalkState<*mut PrefilterInfo>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionRegexpWalkState {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionRegexpWalkState) {
        SplitBufferConstructTransactionRegexpWalkState::destroy::<
            __split_buffer_pointer_layout<*mut WalkState<*mut Regexp>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI16) {
        SplitBufferConstructTransactionI16::destroy::<__split_buffer_size_layout<__split_buffer<i16>, i16>>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionStringView {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionStringView) {
        SplitBufferConstructTransactionStringView::destroy::<
            __split_buffer_size_layout<__split_buffer<string_view>, string_view>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDriverActionSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDriverActionSpec) {
        SplitBufferConstructTransactionDriverActionSpec::destroy::<
            __split_buffer_size_layout<__split_buffer<DriverActionSpec>, DriverActionSpec>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionEdgeSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionEdgeSpec) {
        SplitBufferConstructTransactionEdgeSpec::destroy::<__split_buffer_size_layout<__split_buffer<EdgeSpec>, EdgeSpec>>(
            this,
        )
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSourceModuleSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSourceModuleSpec) {
        SplitBufferConstructTransactionSourceModuleSpec::destroy::<
            __split_buffer_size_layout<__split_buffer<SourceModuleSpec>, SourceModuleSpec>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionStmtSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionStmtSpec) {
        SplitBufferConstructTransactionStmtSpec::destroy::<__split_buffer_size_layout<__split_buffer<StmtSpec>, StmtSpec>>(
            this,
        )
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSyntheticModuleKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSyntheticModuleKind) {
        SplitBufferConstructTransactionSyntheticModuleKind::destroy::<
            __split_buffer_size_layout<__split_buffer<SyntheticModuleKind>, SyntheticModuleKind>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFixedArray) {
        SplitBufferConstructTransactionFixedArray::destroy::<SplitBufferSizeLayoutFixedArrayHandle>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionPositionTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionPositionTableEntry) {
        SplitBufferConstructTransactionPositionTableEntry::destroy::<
            __split_buffer_size_layout<__split_buffer<PositionTableEntry>, PositionTableEntry>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionFrameStateDescriptor {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFrameStateDescriptor) {
        SplitBufferConstructTransactionFrameStateDescriptor::destroy::<
            __split_buffer_pointer_layout<*mut *mut FrameStateDescriptor>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionInstructionPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionInstructionPtr) {
        SplitBufferConstructTransactionInstructionPtr::destroy::<__split_buffer_pointer_layout<*mut *mut Instruction>>(
            this,
        )
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData) {
        SplitBufferConstructTransactionSnapshotData::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<bool, TestBodyKeyData>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_4) {
        SplitBufferConstructTransactionSnapshotData_4::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<
                *mut SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>,
            >,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_5) {
        SplitBufferConstructTransactionSnapshotData_5::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<i32>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionBoolSnapshotTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionBoolSnapshotTableEntry) {
        SplitBufferConstructTransactionBoolSnapshotTableEntry::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableEntry<bool, TestBodyKeyData>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI32SnapshotTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI32SnapshotTableEntry) {
        SplitBufferConstructTransactionI32SnapshotTableEntry::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<
                *mut SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>,
            >,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI32SnapshotTableEntry_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI32SnapshotTableEntry_2) {
        SplitBufferConstructTransactionI32SnapshotTableEntry_2::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<i32>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionFuzzBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFuzzBinopOp) {
        SplitBufferConstructTransactionFuzzBinopOp::destroy::<
            __split_buffer_size_layout<__split_buffer<FuzzBinopOp>, FuzzBinopOp>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionFieldType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFieldType) {
        SplitBufferConstructTransactionFieldType::destroy::<
            __split_buffer_size_layout<__split_buffer<FieldType>, FieldType>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionModule) {
        SplitBufferConstructTransactionModule::destroy::<__split_buffer_size_layout<__split_buffer<Module>, Module>>(
            this,
        )
    }
}

impl rt::Destroy for SplitBufferConstructTransactionRecursionGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionRecursionGroup) {
        SplitBufferConstructTransactionRecursionGroup::destroy::<
            __split_buffer_size_layout<__split_buffer<RecursionGroup>, RecursionGroup>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSubType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSubType) {
        SplitBufferConstructTransactionSubType::destroy::<__split_buffer_size_layout<__split_buffer<SubType>, SubType>>(
            this,
        )
    }
}

impl rt::Destroy for SplitBufferConstructTransactionValType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionValType) {
        SplitBufferConstructTransactionValType::destroy::<__split_buffer_size_layout<__split_buffer<ValType>, ValType>>(
            this,
        )
    }
}

impl __split_buffer<Value> {
    #[inline]
    pub unsafe fn clear_value(this: *mut Self) {
        Self::__destruct_at_end_value(
            this,
            __split_buffer_size_layout::<__split_buffer<Value>, Value>::begin(
                this as *mut __split_buffer_size_layout<__split_buffer<Value>, Value>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_value(this: *mut Self, __new_last: *mut Value) {
        Self::__destruct_at_end_with_false_type_value(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __construct_at_end_ptr_value(
        this: *mut Self,
        __first: move_iterator<*mut Value>,
        __last: move_iterator<*mut Value>,
    ) {
        Self::__construct_at_end_with_size_value(
            this,
            __first,
            distance::<move_iterator<*mut Value>>(__first, __last) as usize,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_value(
        this: *mut Self,
        mut __first: move_iterator<*mut Value>,
        __n: usize,
    ) {
        rt::scoped!(
            SplitBufferConstructTransactionValueAllocator,
            tx = SplitBufferConstructTransactionValueAllocator::new(
                this,
                __split_buffer_size_layout::<__split_buffer<Value>, Value>::end(
                    this as *mut __split_buffer_size_layout<__split_buffer<Value>, Value>
                ),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<Value>>::construct_value_move(
                *__split_buffer_size_layout::<__split_buffer<Value>, Value>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<Value>, Value>,
                ),
                tx.__pos,
                move_iterator::<*mut Value>::deref(&raw const __first),
            );
            tx.__pos = tx.__pos.add(1);
            move_iterator::<*mut Value>::inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_value(this: *mut Self, __new_last: *mut Value, p2: false_type) {
        let mut end = __split_buffer_size_layout::<__split_buffer<Value>, Value>::end(
            this as *mut __split_buffer_size_layout<__split_buffer<Value>, Value>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<Value>>::destroy_value(
                *__split_buffer_size_layout::<__split_buffer<Value>, Value>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<Value>, Value>,
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<Value>, Value>::__set_sentinel(
            this as *mut __split_buffer_size_layout<__split_buffer<Value>, Value>,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_value(this: *mut Self) {
        Self::clear_value(this);
        if !__split_buffer_size_layout::<__split_buffer<Value>, Value>::__front_cap(
            this as *mut __split_buffer_size_layout<__split_buffer<Value>, Value>,
        )
        .is_null()
        {
            allocator_traits::<allocator<Value>>::deallocate::<Value>(
                __split_buffer_size_layout::<__split_buffer<Value>, Value>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<Value>, Value>,
                ),
                __split_buffer_size_layout::<__split_buffer<Value>, Value>::__front_cap(
                    this as *mut __split_buffer_size_layout<__split_buffer<Value>, Value>,
                ),
                __split_buffer_size_layout::<__split_buffer<Value>, Value>::capacity(
                    this as *const __split_buffer_size_layout<__split_buffer<Value>, Value>,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn emplace_back_value(this: *mut Self, __args: *mut Value) {
        let mut end = __split_buffer_size_layout::<__split_buffer<Value>, Value>::end(
            this as *mut __split_buffer_size_layout<__split_buffer<Value>, Value>,
        );
        if __split_buffer_size_layout::<__split_buffer<Value>, Value>::__back_spare(
            this as *const __split_buffer_size_layout<__split_buffer<Value>, Value>,
        ) == 0
        {
            if __split_buffer_size_layout::<__split_buffer<Value>, Value>::__front_spare(
                this as *const __split_buffer_size_layout<__split_buffer<Value>, Value>,
            ) > 0
            {
                let mut d = __split_buffer_size_layout::<__split_buffer<Value>, Value>::__front_spare(
                    this as *const __split_buffer_size_layout<__split_buffer<Value>, Value>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move_(
                    __split_buffer_size_layout::<__split_buffer<Value>, Value>::begin(
                        this as *mut __split_buffer_size_layout<__split_buffer<Value>, Value>,
                    ),
                    end,
                    __split_buffer_size_layout::<__split_buffer<Value>, Value>::begin(
                        this as *mut __split_buffer_size_layout<__split_buffer<Value>, Value>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout::<__split_buffer<Value>, Value>::__set_valid_range(
                    this as *mut __split_buffer_size_layout<__split_buffer<Value>, Value>,
                    __split_buffer_size_layout::<__split_buffer<Value>, Value>::begin(
                        this as *mut __split_buffer_size_layout<__split_buffer<Value>, Value>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout::<__split_buffer<Value>, Value>::capacity(
                        this as *const __split_buffer_size_layout<__split_buffer<Value>, Value>,
                    ))
                    .max(1);
                rt::scoped!(
                    Self,
                    t = Self::new(
                        c,
                        c / 4,
                        *__split_buffer_size_layout::<__split_buffer<Value>, Value>::__get_allocator(
                            this as *mut __split_buffer_size_layout<__split_buffer<Value>, Value>
                        )
                    )
                );
                Self::__construct_at_end_ptr_value(
                    &raw mut t,
                    move_iterator::<*mut Value>::new(
                        __split_buffer_size_layout::<__split_buffer<Value>, Value>::begin(
                            this as *mut __split_buffer_size_layout<__split_buffer<Value>, Value>,
                        ),
                    ),
                    move_iterator::<*mut Value>::new(end),
                );
                __split_buffer_size_layout::<__split_buffer<Value>, Value>::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<Value>, Value>,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits::<allocator<Value>>::construct_value_move(
            *__split_buffer_size_layout::<__split_buffer<Value>, Value>::__get_allocator(
                this as *mut __split_buffer_size_layout<__split_buffer<Value>, Value>,
            ),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<Value>, Value>::__set_sentinel(
            this as *mut __split_buffer_size_layout<__split_buffer<Value>, Value>,
            end,
        );
    }
}

impl __split_buffer<PairU8SpanTestObject> {
    #[inline]
    pub unsafe fn clear_u8_span(this: *mut Self) {
        Self::__destruct_at_end_u8_span(
            this,
            __split_buffer_size_layout::<__split_buffer<PairU8SpanTestObject>, PairU8SpanTestObject>::begin(
                this as *mut __split_buffer_size_layout<__split_buffer<PairU8SpanTestObject>, PairU8SpanTestObject>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_u8_span(this: *mut Self, __new_last: *mut PairU8SpanTestObject) {
        Self::__destruct_at_end_with_false_type_u8_span(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_u8_span(
        this: *mut Self,
        __new_last: *mut PairU8SpanTestObject,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout::<__split_buffer<PairU8SpanTestObject>, PairU8SpanTestObject>::end(
            this as *mut __split_buffer_size_layout<__split_buffer<PairU8SpanTestObject>, PairU8SpanTestObject>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<PairU8SpanTestObject>>::destroy_pair_3::<span<u8, *const u8>, TestObject>(*__split_buffer_size_layout::<__split_buffer<PairU8SpanTestObject>, PairU8SpanTestObject>::__get_allocator(this as *mut __split_buffer_size_layout<__split_buffer<PairU8SpanTestObject>, PairU8SpanTestObject>), end);
        }
        __split_buffer_size_layout::<__split_buffer<PairU8SpanTestObject>, PairU8SpanTestObject>::__set_sentinel(
            this as *mut __split_buffer_size_layout<__split_buffer<PairU8SpanTestObject>, PairU8SpanTestObject>,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_u8_span(this: *mut Self) {
        Self::clear_u8_span(this);
        if !__split_buffer_size_layout::<__split_buffer<PairU8SpanTestObject>, PairU8SpanTestObject>::__front_cap(
            this as *mut __split_buffer_size_layout<__split_buffer<PairU8SpanTestObject>, PairU8SpanTestObject>,
        )
        .is_null()
        {
            allocator_traits::<allocator<PairU8SpanTestObject>>::deallocate::<PairU8SpanTestObject>(__split_buffer_size_layout::<__split_buffer<PairU8SpanTestObject>, PairU8SpanTestObject>::__get_allocator(this as *mut __split_buffer_size_layout<__split_buffer<PairU8SpanTestObject>, PairU8SpanTestObject>), __split_buffer_size_layout::<__split_buffer<PairU8SpanTestObject>, PairU8SpanTestObject>::__front_cap(this as *mut __split_buffer_size_layout<__split_buffer<PairU8SpanTestObject>, PairU8SpanTestObject>), __split_buffer_size_layout::<__split_buffer<PairU8SpanTestObject>, PairU8SpanTestObject>::capacity(this as *const __split_buffer_size_layout<__split_buffer<PairU8SpanTestObject>, PairU8SpanTestObject>));
        }
    }
}

impl SplitBufferCopyableAnyTuple {
    #[inline]
    pub unsafe fn clear_copyable_any(this: *mut Self) {
        Self::__destruct_at_end_copyable_any(
            this,
            SplitBufferSizeLayoutCopyableAnyTupleAllocator::begin(
                this as *mut SplitBufferSizeLayoutCopyableAnyTupleAllocator,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_copyable_any(
        this: *mut Self,
        __new_last: *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
    ) {
        Self::__destruct_at_end_with_false_type_copyable_any(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_copyable_any(
        this: *mut Self,
        __new_last: *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
        p2: false_type,
    ) {
        let mut end = SplitBufferSizeLayoutCopyableAnyTupleAllocator::end(
            this as *mut SplitBufferSizeLayoutCopyableAnyTupleAllocator,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<AllocatorCopyableAnyTuple>::destroy_copyable_any(
                *SplitBufferSizeLayoutCopyableAnyTupleAllocator::__get_allocator(
                    this as *mut SplitBufferSizeLayoutCopyableAnyTupleAllocator,
                ),
                end,
            );
        }
        SplitBufferSizeLayoutCopyableAnyTupleAllocator::__set_sentinel(
            this as *mut SplitBufferSizeLayoutCopyableAnyTupleAllocator,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        Self::clear_copyable_any(this);
        if !SplitBufferSizeLayoutCopyableAnyTupleAllocator::__front_cap(
            this as *mut SplitBufferSizeLayoutCopyableAnyTupleAllocator,
        )
        .is_null()
        {
            allocator_traits::<AllocatorCopyableAnyTuple>::deallocate::<
                tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
            >(
                SplitBufferSizeLayoutCopyableAnyTupleAllocator::__get_allocator(
                    this as *mut SplitBufferSizeLayoutCopyableAnyTupleAllocator,
                ),
                SplitBufferSizeLayoutCopyableAnyTupleAllocator::__front_cap(
                    this as *mut SplitBufferSizeLayoutCopyableAnyTupleAllocator,
                ),
                SplitBufferSizeLayoutCopyableAnyTupleAllocator::capacity(
                    this as *const SplitBufferSizeLayoutCopyableAnyTupleAllocator,
                ),
            );
        }
    }
}

impl __split_buffer<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>> {
    #[inline]
    pub unsafe fn clear_element_of_impl_corpus_type(this: *mut Self) {
        Self::__destruct_at_end_element_of_impl_corpus_type(this, SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny::begin(this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_element_of_impl_corpus_type(
        this: *mut Self,
        __new_last: *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    ) {
        Self::__destruct_at_end_with_false_type_element_of_impl_corpus_type(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_element_of_impl_corpus_type(
        this: *mut Self,
        __new_last: *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
        p2: false_type,
    ) {
        let mut end = SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny::end(this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            AllocatorTraitsElementOfImplCorpusTypeTupleCopyableAny::destroy_element_of_impl_corpus_type(*SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny::__get_allocator(this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny), end);
        }
        SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny::__set_sentinel(this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny, end);
    }

    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        Self::clear_element_of_impl_corpus_type(this);
        if !SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny::__front_cap(this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny).is_null() {
            AllocatorTraitsElementOfImplCorpusTypeTupleCopyableAny::deallocate::<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>(SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny::__get_allocator(this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny), SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny::__front_cap(this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny), SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny::capacity(this as *const SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleElementOfImplCorpusTypeTupleCopyableAny));
        }
    }
}

impl SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny {
    #[inline]
    pub unsafe fn clear_element_of_impl_corpus_type(this: *mut Self) {
        Self::__destruct_at_end_element_of_impl_corpus_type(
            this,
            SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleCopyableAny::begin(
                this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleCopyableAny,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_element_of_impl_corpus_type(
        this: *mut Self,
        __new_last: *mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    ) {
        Self::__destruct_at_end_with_false_type_element_of_impl_corpus_type(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_element_of_impl_corpus_type(
        this: *mut Self,
        __new_last: *mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
        p2: false_type,
    ) {
        let mut end = SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleCopyableAny::end(
            this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleCopyableAny,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<AllocatorElementOfImplCorpusTypeTupleCopyableAny>::destroy_element_of_impl_corpus_type(
                *SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleCopyableAny::__get_allocator(
                    this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleCopyableAny,
                ),
                end,
            );
        }
        SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleCopyableAny::__set_sentinel(
            this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleCopyableAny,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        Self::clear_element_of_impl_corpus_type(this);
        if !SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleCopyableAny::__front_cap(
            this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleCopyableAny,
        )
        .is_null()
        {
            allocator_traits::<AllocatorElementOfImplCorpusTypeTupleCopyableAny>::deallocate::<
                tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
            >(
                SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleCopyableAny::__get_allocator(
                    this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleCopyableAny,
                ),
                SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleCopyableAny::__front_cap(
                    this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleCopyableAny,
                ),
                SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleCopyableAny::capacity(
                    this as *const SplitBufferSizeLayoutElementOfImplCorpusTypeAllocatorTupleCopyableAny,
                ),
            );
        }
    }
}

impl __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny> {
    #[inline]
    pub unsafe fn clear_element_of_impl_corpus_type(this: *mut Self) {
        Self::__destruct_at_end_element_of_impl_corpus_type(
            this,
            __split_buffer_size_layout::<
                __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
                TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            >::begin(
                this as *mut __split_buffer_size_layout<
                    __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
                    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                >,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_element_of_impl_corpus_type(
        this: *mut Self,
        __new_last: *mut TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    ) {
        Self::__destruct_at_end_with_false_type_element_of_impl_corpus_type(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_element_of_impl_corpus_type(
        this: *mut Self,
        __new_last: *mut TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout::<
            __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        >::end(
            this as *mut __split_buffer_size_layout<
                __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
                TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            >,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>>::destroy_element_of_impl_corpus_type(*__split_buffer_size_layout::<__split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>::__get_allocator(this as *mut __split_buffer_size_layout<__split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>), end);
        }
        __split_buffer_size_layout::<
            __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        >::__set_sentinel(
            this as *mut __split_buffer_size_layout<
                __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
                TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            >,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        Self::clear_element_of_impl_corpus_type(this);
        if !__split_buffer_size_layout::<
            __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        >::__front_cap(
            this as *mut __split_buffer_size_layout<
                __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
                TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            >,
        )
        .is_null()
        {
            allocator_traits::<allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>>::deallocate::<
                TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            >(
                __split_buffer_size_layout::<
                    __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
                    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                >::__get_allocator(
                    this as *mut __split_buffer_size_layout<
                        __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
                        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                    >,
                ),
                __split_buffer_size_layout::<
                    __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
                    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                >::__front_cap(
                    this as *mut __split_buffer_size_layout<
                        __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
                        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                    >,
                ),
                __split_buffer_size_layout::<
                    __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
                    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                >::capacity(
                    this as *const __split_buffer_size_layout<
                        __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
                        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                    >,
                ),
            );
        }
    }
}

impl __split_buffer<TupleI32I32U8Allocator> {
    #[inline]
    pub unsafe fn clear_i32(this: *mut Self) {
        Self::__destruct_at_end_i32(
            this,
            __split_buffer_size_layout::<__split_buffer<TupleI32I32U8Allocator>, TupleI32I32U8Allocator>::begin(
                this as *mut __split_buffer_size_layout<__split_buffer<TupleI32I32U8Allocator>, TupleI32I32U8Allocator>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_i32(this: *mut Self, __new_last: *mut TupleI32I32U8Allocator) {
        Self::__destruct_at_end_with_false_type_i32(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_i32(
        this: *mut Self,
        __new_last: *mut TupleI32I32U8Allocator,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout::<__split_buffer<TupleI32I32U8Allocator>, TupleI32I32U8Allocator>::end(
            this as *mut __split_buffer_size_layout<__split_buffer<TupleI32I32U8Allocator>, TupleI32I32U8Allocator>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<TupleI32I32U8Allocator>>::destroy_i32_tuple(*__split_buffer_size_layout::<__split_buffer<TupleI32I32U8Allocator>, TupleI32I32U8Allocator>::__get_allocator(this as *mut __split_buffer_size_layout<__split_buffer<TupleI32I32U8Allocator>, TupleI32I32U8Allocator>), end);
        }
        __split_buffer_size_layout::<__split_buffer<TupleI32I32U8Allocator>, TupleI32I32U8Allocator>::__set_sentinel(
            this as *mut __split_buffer_size_layout<__split_buffer<TupleI32I32U8Allocator>, TupleI32I32U8Allocator>,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        Self::clear_i32(this);
        if !__split_buffer_size_layout::<__split_buffer<TupleI32I32U8Allocator>, TupleI32I32U8Allocator>::__front_cap(
            this as *mut __split_buffer_size_layout<__split_buffer<TupleI32I32U8Allocator>, TupleI32I32U8Allocator>,
        )
        .is_null()
        {
            allocator_traits::<allocator<TupleI32I32U8Allocator>>::deallocate::<TupleI32I32U8Allocator>(__split_buffer_size_layout::<__split_buffer<TupleI32I32U8Allocator>, TupleI32I32U8Allocator>::__get_allocator(this as *mut __split_buffer_size_layout<__split_buffer<TupleI32I32U8Allocator>, TupleI32I32U8Allocator>), __split_buffer_size_layout::<__split_buffer<TupleI32I32U8Allocator>, TupleI32I32U8Allocator>::__front_cap(this as *mut __split_buffer_size_layout<__split_buffer<TupleI32I32U8Allocator>, TupleI32I32U8Allocator>), __split_buffer_size_layout::<__split_buffer<TupleI32I32U8Allocator>, TupleI32I32U8Allocator>::capacity(this as *const __split_buffer_size_layout<__split_buffer<TupleI32I32U8Allocator>, TupleI32I32U8Allocator>));
        }
    }
}

impl __split_buffer<TupleI32I32U8> {
    #[inline]
    pub unsafe fn clear_i32(this: *mut Self) {
        Self::__destruct_at_end_i32(
            this,
            __split_buffer_size_layout::<__split_buffer<TupleI32I32U8>, TupleI32I32U8>::begin(
                this as *mut __split_buffer_size_layout<__split_buffer<TupleI32I32U8>, TupleI32I32U8>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_i32(this: *mut Self, __new_last: *mut TupleI32I32U8) {
        Self::__destruct_at_end_with_false_type_i32(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_i32(
        this: *mut Self,
        __new_last: *mut TupleI32I32U8,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout::<__split_buffer<TupleI32I32U8>, TupleI32I32U8>::end(
            this as *mut __split_buffer_size_layout<__split_buffer<TupleI32I32U8>, TupleI32I32U8>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<TupleI32I32U8>>::destroy_i32_tuple(
                *__split_buffer_size_layout::<__split_buffer<TupleI32I32U8>, TupleI32I32U8>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<TupleI32I32U8>, TupleI32I32U8>,
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<TupleI32I32U8>, TupleI32I32U8>::__set_sentinel(
            this as *mut __split_buffer_size_layout<__split_buffer<TupleI32I32U8>, TupleI32I32U8>,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        Self::clear_i32(this);
        if !__split_buffer_size_layout::<__split_buffer<TupleI32I32U8>, TupleI32I32U8>::__front_cap(
            this as *mut __split_buffer_size_layout<__split_buffer<TupleI32I32U8>, TupleI32I32U8>,
        )
        .is_null()
        {
            allocator_traits::<allocator<TupleI32I32U8>>::deallocate::<TupleI32I32U8>(
                __split_buffer_size_layout::<__split_buffer<TupleI32I32U8>, TupleI32I32U8>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<TupleI32I32U8>, TupleI32I32U8>,
                ),
                __split_buffer_size_layout::<__split_buffer<TupleI32I32U8>, TupleI32I32U8>::__front_cap(
                    this as *mut __split_buffer_size_layout<__split_buffer<TupleI32I32U8>, TupleI32I32U8>,
                ),
                __split_buffer_size_layout::<__split_buffer<TupleI32I32U8>, TupleI32I32U8>::capacity(
                    this as *const __split_buffer_size_layout<__split_buffer<TupleI32I32U8>, TupleI32I32U8>,
                ),
            );
        }
    }
}

impl __split_buffer<TupleU8ListTupleU8> {
    #[inline]
    pub unsafe fn clear_u8_tuple(this: *mut Self) {
        Self::__destruct_at_end_u8_tuple(
            this,
            __split_buffer_size_layout::<__split_buffer<TupleU8ListTupleU8>, TupleU8ListTupleU8>::begin(
                this as *mut __split_buffer_size_layout<__split_buffer<TupleU8ListTupleU8>, TupleU8ListTupleU8>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_u8_tuple(this: *mut Self, __new_last: *mut TupleU8ListTupleU8) {
        Self::__destruct_at_end_with_false_type_u8_tuple(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_u8_tuple(
        this: *mut Self,
        __new_last: *mut TupleU8ListTupleU8,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout::<__split_buffer<TupleU8ListTupleU8>, TupleU8ListTupleU8>::end(
            this as *mut __split_buffer_size_layout<__split_buffer<TupleU8ListTupleU8>, TupleU8ListTupleU8>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<TupleU8ListTupleU8>>::destroy_u8(
                *__split_buffer_size_layout::<__split_buffer<TupleU8ListTupleU8>, TupleU8ListTupleU8>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<TupleU8ListTupleU8>, TupleU8ListTupleU8>,
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<TupleU8ListTupleU8>, TupleU8ListTupleU8>::__set_sentinel(
            this as *mut __split_buffer_size_layout<__split_buffer<TupleU8ListTupleU8>, TupleU8ListTupleU8>,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_u8_tuple(this: *mut Self) {
        Self::clear_u8_tuple(this);
        if !__split_buffer_size_layout::<__split_buffer<TupleU8ListTupleU8>, TupleU8ListTupleU8>::__front_cap(
            this as *mut __split_buffer_size_layout<__split_buffer<TupleU8ListTupleU8>, TupleU8ListTupleU8>,
        )
        .is_null()
        {
            allocator_traits::<allocator<TupleU8ListTupleU8>>::deallocate::<TupleU8ListTupleU8>(
                __split_buffer_size_layout::<__split_buffer<TupleU8ListTupleU8>, TupleU8ListTupleU8>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<TupleU8ListTupleU8>, TupleU8ListTupleU8>,
                ),
                __split_buffer_size_layout::<__split_buffer<TupleU8ListTupleU8>, TupleU8ListTupleU8>::__front_cap(
                    this as *mut __split_buffer_size_layout<__split_buffer<TupleU8ListTupleU8>, TupleU8ListTupleU8>,
                ),
                __split_buffer_size_layout::<__split_buffer<TupleU8ListTupleU8>, TupleU8ListTupleU8>::capacity(
                    this as *const __split_buffer_size_layout<__split_buffer<TupleU8ListTupleU8>, TupleU8ListTupleU8>,
                ),
            );
        }
    }
}

impl SplitBufferVariant {
    #[inline]
    pub unsafe fn clear_tuple_variant(this: *mut Self) {
        Self::__destruct_at_end_tuple_variant(
            this,
            SplitBufferSizeLayoutVariantVariant::begin(this as *mut SplitBufferSizeLayoutVariantVariant),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_variant(
        this: *mut Self,
        __new_last: *mut TupleList<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >,
    ) {
        Self::__destruct_at_end_with_false_type_tuple_variant(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_tuple_variant(
        this: *mut Self,
        __new_last: *mut TupleList<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >,
        p2: false_type,
    ) {
        let mut end = SplitBufferSizeLayoutVariantVariant::end(this as *mut SplitBufferSizeLayoutVariantVariant);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<AllocatorTuple>::destroy_tuple(
                *SplitBufferSizeLayoutVariantVariant::__get_allocator(this as *mut SplitBufferSizeLayoutVariantVariant),
                end,
            );
        }
        SplitBufferSizeLayoutVariantVariant::__set_sentinel(this as *mut SplitBufferSizeLayoutVariantVariant, end);
    }

    #[inline]
    pub unsafe fn destroy_tuple_variant(this: *mut Self) {
        Self::clear_tuple_variant(this);
        if !SplitBufferSizeLayoutVariantVariant::__front_cap(this as *mut SplitBufferSizeLayoutVariantVariant).is_null()
        {
            allocator_traits::<AllocatorTuple>::deallocate::<
                TupleList<
                    list<
                        TupleElementOfImplCorpusTypeVariantVariant,
                        allocator<TupleElementOfImplCorpusTypeVariantVariant>,
                    >,
                >,
            >(
                SplitBufferSizeLayoutVariantVariant::__get_allocator(this as *mut SplitBufferSizeLayoutVariantVariant),
                SplitBufferSizeLayoutVariantVariant::__front_cap(this as *mut SplitBufferSizeLayoutVariantVariant),
                SplitBufferSizeLayoutVariantVariant::capacity(this as *const SplitBufferSizeLayoutVariantVariant),
            );
        }
    }
}

impl __split_buffer<TupleCopyableAnyTupleCopyableAny> {
    #[inline]
    pub unsafe fn clear_copyable_any_tuple(this: *mut Self) {
        Self::__destruct_at_end_copyable_any_tuple(
            this,
            __split_buffer_size_layout::<
                __split_buffer<TupleCopyableAnyTupleCopyableAny>,
                TupleCopyableAnyTupleCopyableAny,
            >::begin(
                this as *mut __split_buffer_size_layout<
                    __split_buffer<TupleCopyableAnyTupleCopyableAny>,
                    TupleCopyableAnyTupleCopyableAny,
                >,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_copyable_any_tuple(
        this: *mut Self,
        __new_last: *mut TupleCopyableAnyTupleCopyableAny,
    ) {
        Self::__destruct_at_end_with_false_type_copyable_any_tuple(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_copyable_any_tuple(
        this: *mut Self,
        __new_last: *mut TupleCopyableAnyTupleCopyableAny,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout::<
            __split_buffer<TupleCopyableAnyTupleCopyableAny>,
            TupleCopyableAnyTupleCopyableAny,
        >::end(
            this as *mut __split_buffer_size_layout<
                __split_buffer<TupleCopyableAnyTupleCopyableAny>,
                TupleCopyableAnyTupleCopyableAny,
            >,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<TupleCopyableAnyTupleCopyableAny>>::destroy_copyable_any_tuple(
                *__split_buffer_size_layout::<
                    __split_buffer<TupleCopyableAnyTupleCopyableAny>,
                    TupleCopyableAnyTupleCopyableAny,
                >::__get_allocator(
                    this as *mut __split_buffer_size_layout<
                        __split_buffer<TupleCopyableAnyTupleCopyableAny>,
                        TupleCopyableAnyTupleCopyableAny,
                    >,
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<TupleCopyableAnyTupleCopyableAny>, TupleCopyableAnyTupleCopyableAny>::__set_sentinel(this as *mut __split_buffer_size_layout<__split_buffer<TupleCopyableAnyTupleCopyableAny>, TupleCopyableAnyTupleCopyableAny>, end);
    }

    #[inline]
    pub unsafe fn destroy_copyable_any_tuple(this: *mut Self) {
        Self::clear_copyable_any_tuple(this);
        if !__split_buffer_size_layout::<
            __split_buffer<TupleCopyableAnyTupleCopyableAny>,
            TupleCopyableAnyTupleCopyableAny,
        >::__front_cap(
            this as *mut __split_buffer_size_layout<
                __split_buffer<TupleCopyableAnyTupleCopyableAny>,
                TupleCopyableAnyTupleCopyableAny,
            >,
        )
        .is_null()
        {
            allocator_traits::<allocator<TupleCopyableAnyTupleCopyableAny>>::deallocate::<
                TupleCopyableAnyTupleCopyableAny,
            >(
                __split_buffer_size_layout::<
                    __split_buffer<TupleCopyableAnyTupleCopyableAny>,
                    TupleCopyableAnyTupleCopyableAny,
                >::__get_allocator(
                    this as *mut __split_buffer_size_layout<
                        __split_buffer<TupleCopyableAnyTupleCopyableAny>,
                        TupleCopyableAnyTupleCopyableAny,
                    >,
                ),
                __split_buffer_size_layout::<
                    __split_buffer<TupleCopyableAnyTupleCopyableAny>,
                    TupleCopyableAnyTupleCopyableAny,
                >::__front_cap(
                    this as *mut __split_buffer_size_layout<
                        __split_buffer<TupleCopyableAnyTupleCopyableAny>,
                        TupleCopyableAnyTupleCopyableAny,
                    >,
                ),
                __split_buffer_size_layout::<
                    __split_buffer<TupleCopyableAnyTupleCopyableAny>,
                    TupleCopyableAnyTupleCopyableAny,
                >::capacity(
                    this as *const __split_buffer_size_layout<
                        __split_buffer<TupleCopyableAnyTupleCopyableAny>,
                        TupleCopyableAnyTupleCopyableAny,
                    >,
                ),
            );
        }
    }
}

impl __split_buffer<TupleElementOfImplCorpusTypeVariantList> {
    #[inline]
    pub unsafe fn clear_tuple_list(this: *mut Self) {
        Self::__destruct_at_end_tuple_list(
            this,
            __split_buffer_size_layout::<
                __split_buffer<TupleElementOfImplCorpusTypeVariantList>,
                TupleElementOfImplCorpusTypeVariantList,
            >::begin(
                this as *mut __split_buffer_size_layout<
                    __split_buffer<TupleElementOfImplCorpusTypeVariantList>,
                    TupleElementOfImplCorpusTypeVariantList,
                >,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_list(
        this: *mut Self,
        __new_last: *mut TupleElementOfImplCorpusTypeVariantList,
    ) {
        Self::__destruct_at_end_with_false_type_tuple_list(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_tuple_list(
        this: *mut Self,
        __new_last: *mut TupleElementOfImplCorpusTypeVariantList,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout::<
            __split_buffer<TupleElementOfImplCorpusTypeVariantList>,
            TupleElementOfImplCorpusTypeVariantList,
        >::end(
            this as *mut __split_buffer_size_layout<
                __split_buffer<TupleElementOfImplCorpusTypeVariantList>,
                TupleElementOfImplCorpusTypeVariantList,
            >,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<TupleElementOfImplCorpusTypeVariantList>>::destroy_variant(
                *__split_buffer_size_layout::<
                    __split_buffer<TupleElementOfImplCorpusTypeVariantList>,
                    TupleElementOfImplCorpusTypeVariantList,
                >::__get_allocator(
                    this as *mut __split_buffer_size_layout<
                        __split_buffer<TupleElementOfImplCorpusTypeVariantList>,
                        TupleElementOfImplCorpusTypeVariantList,
                    >,
                ),
                end,
            );
        }
        __split_buffer_size_layout::<
            __split_buffer<TupleElementOfImplCorpusTypeVariantList>,
            TupleElementOfImplCorpusTypeVariantList,
        >::__set_sentinel(
            this as *mut __split_buffer_size_layout<
                __split_buffer<TupleElementOfImplCorpusTypeVariantList>,
                TupleElementOfImplCorpusTypeVariantList,
            >,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_tuple_list(this: *mut Self) {
        Self::clear_tuple_list(this);
        if !__split_buffer_size_layout::<
            __split_buffer<TupleElementOfImplCorpusTypeVariantList>,
            TupleElementOfImplCorpusTypeVariantList,
        >::__front_cap(
            this as *mut __split_buffer_size_layout<
                __split_buffer<TupleElementOfImplCorpusTypeVariantList>,
                TupleElementOfImplCorpusTypeVariantList,
            >,
        )
        .is_null()
        {
            allocator_traits::<allocator<TupleElementOfImplCorpusTypeVariantList>>::deallocate::<
                TupleElementOfImplCorpusTypeVariantList,
            >(
                __split_buffer_size_layout::<
                    __split_buffer<TupleElementOfImplCorpusTypeVariantList>,
                    TupleElementOfImplCorpusTypeVariantList,
                >::__get_allocator(
                    this as *mut __split_buffer_size_layout<
                        __split_buffer<TupleElementOfImplCorpusTypeVariantList>,
                        TupleElementOfImplCorpusTypeVariantList,
                    >,
                ),
                __split_buffer_size_layout::<
                    __split_buffer<TupleElementOfImplCorpusTypeVariantList>,
                    TupleElementOfImplCorpusTypeVariantList,
                >::__front_cap(
                    this as *mut __split_buffer_size_layout<
                        __split_buffer<TupleElementOfImplCorpusTypeVariantList>,
                        TupleElementOfImplCorpusTypeVariantList,
                    >,
                ),
                __split_buffer_size_layout::<
                    __split_buffer<TupleElementOfImplCorpusTypeVariantList>,
                    TupleElementOfImplCorpusTypeVariantList,
                >::capacity(
                    this as *const __split_buffer_size_layout<
                        __split_buffer<TupleElementOfImplCorpusTypeVariantList>,
                        TupleElementOfImplCorpusTypeVariantList,
                    >,
                ),
            );
        }
    }
}

/// `__split_buffer` is a contiguous array data structure. It may hold spare capacity at both ends of
/// the sequence. This allows for a `__split_buffer` to grow from both the front and the back without
/// relocating its contents until it runs out of room. This characteristic sets it apart from
/// `std::vector`, which only holds spare capacity at its end. As such, `__split_buffer` is useful
/// for implementing both `std::vector` and `std::deque`.
///
/// The sequence is stored as a contiguous chunk of memory delimited by the following "pointers" (`o` denotes
/// uninitialized memory and `x` denotes a valid object):
///
///     |oooooooooooooooooooxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxoooooooooooooooooooooooo|
///      ^                  ^                                    ^                       ^
///  __front_cap_        __begin_                              __end_               __back_cap_
///
/// The range [__front_cap_, __begin_) contains uninitialized memory. It is referred to as the "front spare capacity".
/// The range [__begin_, __end_) contains valid objects. It is referred to as the "valid range".
/// The range [__end_, __back_cap_) contains uninitialized memory. It is referred to as the "back spare capacity".
///
/// The layout of `__split_buffer` is determined by the `_Layout` template template parameter. This
/// `_Layout` allows the above pointers to be stored as different representations, such as integer
/// offsets. A layout class template must provide the following interface:
///
///    template<class _Tp, class _Allocator, class _Layout>
///    class __layout {
///    protected:
///      using value_type                     = _Tp;
///      using allocator_type                 = _Allocator;
///      using __alloc_traits                 = allocator_traits<allocator_type>;
///      using reference                      = value_type&;
///      using const_reference                = const value_type&;
///      using size_type                      = typename __alloc_traits::size_type;
///      using difference_type                = typename __alloc_traits::difference_type;
///      using pointer                        = typename __alloc_traits::pointer;
///      using const_pointer                  = typename __alloc_traits::const_pointer;
///      using iterator                       = pointer;
///      using const_iterator                 = const_pointer;
///      using __sentinel_type                = /* type that represents the layout's sentinel */;
///
///    public:
///      __layout() = default;
///      explicit __layout(const allocator_type&);
///
///      pointer __front_cap();
///      const_pointer __front_cap() const;
///
///      pointer begin();
///      const_pointer begin() const;
///
///      pointer end();
///      pointer end() const;
///
///      size_type size() const;
///      bool empty() const;
///      size_type capacity() const;
///
///      allocator_type& __get_allocator();
///      allocator_type const& __get_allocator() const;
///
///      __sentinel_type __raw_sentinel() const;
///      __sentinel_type __raw_capacity() const;
///
///      void __set_data(pointer);
///      void __set_valid_range(pointer __begin, pointer __end);
///      void __set_valid_range(pointer __begin, size_type __size);
///      void __set_sentinel(pointer __end);
///      void __set_sentinel(size_type __size);
///
///      void __set_capacity(size_type __capacity);
///      void __set_capacity(pointer __capacity);
///
///      size_type __front_spare() const;
///      size_type __back_spare() const;
///
///      reference back();
///      const_reference back() const;
///
///      template<class _OtherLayout>
///      void __swap_without_allocator(_OtherLayout&);
///      void swap(__layout&);
///
///      void __reset();
///      void __copy_without_alloc(__layout const&);
///    };
impl rt::Destroy for __split_buffer<ChunkSourceChunk> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ChunkSourceChunk>) { __split_buffer::<ChunkSourceChunk>::destroy(this) }
}

impl rt::Destroy for __split_buffer<Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Value>) { __split_buffer::<Value>::destroy_value(this) }
}

impl rt::Destroy for __split_buffer<AnyInvocable_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<AnyInvocable_2>) {
        __split_buffer::<AnyInvocable_2>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<*const string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const string>) { __split_buffer::<*const string>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*const MatcherDescriberInterface> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const MatcherDescriberInterface>) {
        __split_buffer::<*const MatcherDescriberInterface>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*const TestInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const TestInfo>) { __split_buffer::<*const TestInfo>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*const SnapshotSourceScopeData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const SnapshotSourceScopeData>) {
        __split_buffer::<*const SnapshotSourceScopeData>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*const HeapGraphEdge> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const HeapGraphEdge>) {
        __split_buffer::<*const HeapGraphEdge>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*const Operator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const Operator>) { __split_buffer::<*const Operator>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*const SubType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const SubType>) { __split_buffer::<*const SubType>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*const rt::c_void> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const rt::c_void>) {
        __split_buffer::<*const rt::c_void>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Block> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Block>) { __split_buffer::<Block>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<TestAllocationSamplerAllocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TestAllocationSamplerAllocation>) {
        __split_buffer::<TestAllocationSamplerAllocation>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>>) {
        __split_buffer::<BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>>) {
        __split_buffer::<BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<BasicMember<member_unittest::GCed, UntracedMemberTag, NoWriteBarrierPolicy>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<BasicMember<member_unittest::GCed, UntracedMemberTag, NoWriteBarrierPolicy>>,
    ) {
        __split_buffer::<BasicMember<member_unittest::GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<BasicPersistent<GCed, StrongPersistentPolicy>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BasicPersistent<GCed, StrongPersistentPolicy>>) {
        __split_buffer::<BasicPersistent<GCed, StrongPersistentPolicy>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<BasicPersistent<GCed, WeakPersistentPolicy>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BasicPersistent<GCed, WeakPersistentPolicy>>) {
        __split_buffer::<BasicPersistent<GCed, WeakPersistentPolicy>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<BasicPersistent<sweeper_unittest::GCed<240>, StrongPersistentPolicy>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BasicPersistent<sweeper_unittest::GCed<240>, StrongPersistentPolicy>>) {
        __split_buffer::<BasicPersistent<sweeper_unittest::GCed<240>, StrongPersistentPolicy>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<BasicPersistent<EphemeronKey, StrongPersistentPolicy>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BasicPersistent<EphemeronKey, StrongPersistentPolicy>>) {
        __split_buffer::<BasicPersistent<EphemeronKey, StrongPersistentPolicy>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<*mut HeapObjectHeader> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut HeapObjectHeader>) {
        __split_buffer::<*mut HeapObjectHeader>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<CopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CopyableAny>) { __split_buffer::<CopyableAny>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<DictionaryEntry<string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DictionaryEntry<string>>) {
        __split_buffer::<DictionaryEntry<string>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferI32Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferI32Vector) { SplitBufferI32Vector::destroy_2::<()>(this) }
}

impl rt::Destroy for SplitBufferU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferU8) { SplitBufferU8::destroy_2::<()>(this) }
}

impl rt::Destroy for SplitBufferU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferU16) { SplitBufferU16::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<ElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ElementOfImplCorpusType>) {
        __split_buffer::<ElementOfImplCorpusType>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<FilePathAndData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<FilePathAndData>) {
        __split_buffer::<FilePathAndData>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut FuzzTest> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut FuzzTest>) {
        SplitBufferAllocator::<*mut FuzzTest>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut FuzzTestFuzzerImplInput> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut FuzzTestFuzzerImplInput>) {
        SplitBufferAllocator::<*mut FuzzTestFuzzerImplInput>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<FuzzTestFuzzerImplInput> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<FuzzTestFuzzerImplInput>) {
        __split_buffer::<FuzzTestFuzzerImplInput>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<RegexpDFAEdge> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<RegexpDFAEdge>) { __split_buffer::<RegexpDFAEdge>::destroy(this) }
}

impl rt::Destroy for __split_buffer<RegexpDFAState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<RegexpDFAState>) {
        __split_buffer::<RegexpDFAState>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<StateTransition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<StateTransition>) {
        __split_buffer::<StateTransition>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<*mut ASTNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut ASTNode>) { __split_buffer::<*mut ASTNode>::destroy(this) }
}

impl rt::Destroy for __split_buffer<ASTNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ASTNode>) { __split_buffer::<ASTNode>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<IRObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<IRObject>) { __split_buffer::<IRObject>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer_2<i32, RecyclingZoneAllocator<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_2<i32, RecyclingZoneAllocator<i32>>) {
        __split_buffer_2::<i32, RecyclingZoneAllocator<i32>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer_2<i32, ZoneIntAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_2<i32, ZoneIntAllocator>) {
        __split_buffer_2::<i32, ZoneIntAllocator>::destroy_i32(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut *mut DFAState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut *mut DFAState>) {
        SplitBufferAllocator::<*mut *mut DFAState>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Frame> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Frame>) { __split_buffer::<Frame>::destroy_2::<()>(this) }
}

impl rt::Destroy for SplitBufferAllocator<*mut NFAThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut NFAThread>) {
        SplitBufferAllocator::<*mut NFAThread>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut Prefilter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Prefilter>) { __split_buffer::<*mut Prefilter>::destroy(this) }
}

impl rt::Destroy for __split_buffer<PrefilterTreeEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PrefilterTreeEntry>) {
        __split_buffer::<PrefilterTreeEntry>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<ProgInst> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ProgInst>) { __split_buffer::<ProgInst>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut RE2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut RE2>) { __split_buffer::<*mut RE2>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut Regexp> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Regexp>) { __split_buffer::<*mut Regexp>::destroy(this) }
}

impl rt::Destroy for __split_buffer<RuneRange> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<RuneRange>) { __split_buffer::<RuneRange>::destroy(this) }
}

impl rt::Destroy for __split_buffer<Splice> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Splice>) { __split_buffer::<Splice>::destroy(this) }
}

impl rt::Destroy for SplitBufferAllocator<*mut WalkState<bool>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut WalkState<bool>>) {
        SplitBufferAllocator::<*mut WalkState<bool>>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut WalkState<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut WalkState<i32>>) {
        SplitBufferAllocator::<*mut WalkState<i32>>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut WalkState<Frag>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut WalkState<Frag>>) {
        SplitBufferAllocator::<*mut WalkState<Frag>>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut WalkState<*mut PrefilterInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut WalkState<*mut PrefilterInfo>>) {
        SplitBufferAllocator::<*mut WalkState<*mut PrefilterInfo>>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut WalkState<*mut Regexp>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut WalkState<*mut Regexp>>) {
        SplitBufferAllocator::<*mut WalkState<*mut Regexp>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<i16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<i16>) { __split_buffer::<i16>::destroy(this) }
}

impl rt::Destroy for __split_buffer<array<i32, 4>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<array<i32, 4>>) { __split_buffer::<array<i32, 4>>::destroy(this) }
}

impl rt::Destroy for __split_buffer<array<u8, 16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<array<u8, 16>>) { __split_buffer::<array<u8, 16>>::destroy(this) }
}

impl rt::Destroy for __split_buffer<list<CopyableAny, allocator<CopyableAny>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<list<CopyableAny, allocator<CopyableAny>>>) {
        __split_buffer::<list<CopyableAny, allocator<CopyableAny>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<list<ElementOfImplCorpusType, allocator<usize>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<list<ElementOfImplCorpusType, allocator<usize>>>) {
        __split_buffer::<list<ElementOfImplCorpusType, allocator<usize>>>::destroy_5(this)
    }
}

impl rt::Destroy for __split_buffer<list<i32, allocator<i32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<list<i32, allocator<i32>>>) {
        __split_buffer::<list<i32, allocator<i32>>>::destroy_5(this)
    }
}

impl rt::Destroy for __split_buffer<list<TupleI8, allocator<TupleI8>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<list<TupleI8, allocator<TupleI8>>>) {
        __split_buffer::<list<TupleI8, allocator<TupleI8>>>::destroy_5(this)
    }
}

impl rt::Destroy for __split_buffer<ListElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ListElementOfImplCorpusType>) {
        __split_buffer::<ListElementOfImplCorpusType>::destroy_5(this)
    }
}

impl rt::Destroy for __split_buffer<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>,
    ) {
        __split_buffer::<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>::destroy_5(
            this,
        )
    }
}

impl rt::Destroy for __split_buffer<list<TupleU8ListU8, allocator<TupleU8ListU8>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<list<TupleU8ListU8, allocator<TupleU8ListU8>>>) {
        __split_buffer::<list<TupleU8ListU8, allocator<TupleU8ListU8>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
        >,
    ) {
        __split_buffer::<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<list<TupleI8Variant, allocator<TupleI8Variant>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<list<TupleI8Variant, allocator<TupleI8Variant>>>) {
        __split_buffer::<list<TupleI8Variant, allocator<TupleI8Variant>>>::destroy_5(this)
    }
}

impl rt::Destroy
    for __split_buffer<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
        >,
    ) {
        __split_buffer::<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>::destroy_5(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
        >,
    ) {
        __split_buffer::<
            list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >,
    ) {
        __split_buffer::<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >::destroy_5(this)
    }
}

impl rt::Destroy for __split_buffer<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>>,
    ) {
        __split_buffer::<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>>::destroy_5(
            this,
        )
    }
}

impl rt::Destroy for __split_buffer<list<VariantVariant, allocator<VariantVariant>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<list<VariantVariant, allocator<VariantVariant>>>) {
        __split_buffer::<list<VariantVariant, allocator<VariantVariant>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<MapI32I32Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MapI32I32Allocator>) {
        __split_buffer::<MapI32I32Allocator>::destroy_2::<TreeNodeI32I32ValueType>(this)
    }
}

impl rt::Destroy for __split_buffer<OptionalASTNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<OptionalASTNode>) {
        __split_buffer::<OptionalASTNode>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<pair<*mut HeapObjectHeader, bool>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<*mut HeapObjectHeader, bool>>) {
        __split_buffer::<pair<*mut HeapObjectHeader, bool>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<pair<f64, usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<f64, usize>>) { __split_buffer::<pair<f64, usize>>::destroy(this) }
}

impl rt::Destroy for __split_buffer<PairU8SpanTestObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PairU8SpanTestObject>) {
        __split_buffer::<PairU8SpanTestObject>::destroy_u8_span(this)
    }
}

impl rt::Destroy for __split_buffer<pair<string, *mut Regexp>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<string, *mut Regexp>>) {
        __split_buffer::<pair<string, *mut Regexp>>::destroy_6(this)
    }
}

impl rt::Destroy for __split_buffer<pair<u32, string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<u32, string>>) {
        __split_buffer::<pair<u32, string>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<pair<usize, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<usize, i32>>) { __split_buffer::<pair<usize, i32>>::destroy(this) }
}

impl rt::Destroy for __split_buffer<pair<LocationOperand, LocationOperand>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<LocationOperand, LocationOperand>>) {
        __split_buffer::<pair<LocationOperand, LocationOperand>>::destroy(this)
    }
}

impl rt::Destroy
    for __split_buffer<pair<Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<pair<Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void>>,
    ) {
        __split_buffer::<pair<Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void>>::destroy(
            this,
        )
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<ExpectationBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<ExpectationBase>>) {
        __split_buffer::<shared_ptr<ExpectationBase>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<RandomNumberGeneratorTest, i32>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<RandomNumberGeneratorTest, i32>>>,
    ) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfo<RandomNumberGeneratorTest, i32>>>::destroy_2::<()>(
            this,
        )
    }
}

impl rt::Destroy
    for __split_buffer<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>>,
        >,
    ) {
        __split_buffer::<
            shared_ptr<ParameterizedTestSuiteInfoTestInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>>,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<ExperimentalFlagImplicationTest, FlagAndName>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfo<ExperimentalFlagImplicationTest, FlagAndName>>,
        >,
    ) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfo<ExperimentalFlagImplicationTest, FlagAndName>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>,
        >,
    ) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<SlotConstraintTest, TupleParameterType>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfo<SlotConstraintTest, TupleParameterType>>,
        >,
    ) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfo<SlotConstraintTest, TupleParameterType>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<CommonSharedOperatorTest, SharedOperator>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfo<CommonSharedOperatorTest, SharedOperator>>,
        >,
    ) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfo<CommonSharedOperatorTest, SharedOperator>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>>,
        >,
    ) {
        __split_buffer::<
            shared_ptr<ParameterizedTestSuiteInfoTestInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>>,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<
                ParameterizedTestSuiteInfoTestInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>,
            >,
        >,
    ) {
        __split_buffer::<
            shared_ptr<
                ParameterizedTestSuiteInfoTestInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>,
            >,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<
                MachineStoreOperatorTest,
                TupleMachineRepresentationMachineRepresentation,
            >,
        >,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<
                ParameterizedTestSuiteInfoTestInfo<
                    MachineStoreOperatorTest,
                    TupleMachineRepresentationMachineRepresentation,
                >,
            >,
        >,
    ) {
        __split_buffer::<
            shared_ptr<
                ParameterizedTestSuiteInfoTestInfo<
                    MachineStoreOperatorTest,
                    TupleMachineRepresentationMachineRepresentation,
                >,
            >,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<SimplifiedElementAccessOperatorTest, ElementAccess>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfo<SimplifiedElementAccessOperatorTest, ElementAccess>>,
        >,
    ) {
        __split_buffer::<
            shared_ptr<ParameterizedTestSuiteInfoTestInfo<SimplifiedElementAccessOperatorTest, ElementAccess>>,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<SimplifiedPureOperatorTest, PureOperator>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfo<SimplifiedPureOperatorTest, PureOperator>>,
        >,
    ) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfo<SimplifiedPureOperatorTest, PureOperator>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>,
        >,
    ) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>>,
        >,
    ) {
        __split_buffer::<
            shared_ptr<ParameterizedTestSuiteInfoTestInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>>,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferTestInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferTestInfo) { SplitBufferTestInfo::destroy_2::<()>(this) }
}

impl rt::Destroy
    for __split_buffer<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>,
        >,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<
                ParameterizedTestSuiteInfoTestInfo<
                    TurboshaftInstructionSelectorChangeUint32ToUint64Test,
                    BinaryOperation,
                >,
            >,
        >,
    ) {
        __split_buffer::<
            shared_ptr<
                ParameterizedTestSuiteInfoTestInfo<
                    TurboshaftInstructionSelectorChangeUint32ToUint64Test,
                    BinaryOperation,
                >,
            >,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<
                TurboshaftInstructionSelectorChangeInt32ToInt64Test,
                LoadWithToInt64Extension,
            >,
        >,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<
                ParameterizedTestSuiteInfoTestInfo<
                    TurboshaftInstructionSelectorChangeInt32ToInt64Test,
                    LoadWithToInt64Extension,
                >,
            >,
        >,
    ) {
        __split_buffer::<
            shared_ptr<
                ParameterizedTestSuiteInfoTestInfo<
                    TurboshaftInstructionSelectorChangeInt32ToInt64Test,
                    LoadWithToInt64Extension,
                >,
            >,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>,
        >,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<
                ParameterizedTestSuiteInfoTestInfo<
                    TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
                    MachInst2,
                >,
            >,
        >,
    ) {
        __split_buffer::<
            shared_ptr<
                ParameterizedTestSuiteInfoTestInfo<
                    TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
                    MachInst2,
                >,
            >,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>>,
        >,
    ) {
        __split_buffer::<
            shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>>,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>>,
        >,
    ) {
        __split_buffer::<
            shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>>,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<
                ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
            >,
        >,
    ) {
        __split_buffer::<
            shared_ptr<
                ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
            >,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
        >,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<
                ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
            >,
        >,
    ) {
        __split_buffer::<
            shared_ptr<
                ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
            >,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<
                TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
                ShuffleWithZeroInput,
            >,
        >,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<
                ParameterizedTestSuiteInfoTestInfo<
                    TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
                    ShuffleWithZeroInput,
                >,
            >,
        >,
    ) {
        __split_buffer::<
            shared_ptr<
                ParameterizedTestSuiteInfoTestInfo<
                    TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
                    ShuffleWithZeroInput,
                >,
            >,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>,
        >,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<
                ParameterizedTestSuiteInfoTestInfo<
                    TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
                    SwizzleConstants,
                >,
            >,
        >,
    ) {
        __split_buffer::<
            shared_ptr<
                ParameterizedTestSuiteInfoTestInfo<
                    TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
                    SwizzleConstants,
                >,
            >,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<BytecodeGeneratorTest, path>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<BytecodeGeneratorTest, path>>>,
    ) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfo<BytecodeGeneratorTest, path>>>::destroy_2::<()>(
            this,
        )
    }
}

impl rt::Destroy
    for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<SourcePositionTest, TupleI32TestCaseData>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfo<SourcePositionTest, TupleI32TestCaseData>>,
        >,
    ) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfo<SourcePositionTest, TupleI32TestCaseData>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicInvalid>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicInvalid>>,
    ) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicInvalid>>::destroy_2::<
            (),
        >(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<
                FunctionBodyDecoderTestAtomicInvalidPacked,
                TupleValueTypeSharedFlagSharedFlagTag,
            >,
        >,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<
                ParameterizedTestSuiteInfoTestInfo<
                    FunctionBodyDecoderTestAtomicInvalidPacked,
                    TupleValueTypeSharedFlagSharedFlagTag,
                >,
            >,
        >,
    ) {
        __split_buffer::<
            shared_ptr<
                ParameterizedTestSuiteInfoTestInfo<
                    FunctionBodyDecoderTestAtomicInvalidPacked,
                    TupleValueTypeSharedFlagSharedFlagTag,
                >,
            >,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicRMWInvalid>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicRMWInvalid>,
        >,
    ) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicRMWInvalid>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        shared_ptr<ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>>,
        >,
    ) {
        __split_buffer::<
            shared_ptr<ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>>,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestTable64, AddressType>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestTable64, AddressType>>,
        >,
    ) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestTable64, AddressType>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        shared_ptr<
            ParameterizedTestSuiteInfoTestInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>,
        >,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<
                ParameterizedTestSuiteInfoTestInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>,
            >,
        >,
    ) {
        __split_buffer::<
            shared_ptr<
                ParameterizedTestSuiteInfoTestInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>,
            >,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TrapHandlerTest, TrapHandlerStyle>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TrapHandlerTest, TrapHandlerStyle>>>,
    ) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TrapHandlerTest, TrapHandlerStyle>>>::destroy_2::<
            (),
        >(this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<WasmUseCounterTest, CompileType>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<WasmUseCounterTest, CompileType>>>,
    ) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfo<WasmUseCounterTest, CompileType>>>::destroy_2::<()>(
            this,
        )
    }
}

impl rt::Destroy for __split_buffer<TupleBool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleBool>) { __split_buffer::<TupleBool>::destroy(this) }
}

impl rt::Destroy for __split_buffer<TupleI8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleI8>) { __split_buffer::<TupleI8>::destroy(this) }
}

impl rt::Destroy for __split_buffer<TupleF64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleF64>) { __split_buffer::<TupleF64>::destroy(this) }
}

impl rt::Destroy for SplitBufferCopyableAnyTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferCopyableAnyTuple) {
        SplitBufferCopyableAnyTuple::destroy_copyable_any(this)
    }
}

impl rt::Destroy for __split_buffer<tuple<CopyableAny, CopyableAny, CopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<CopyableAny, CopyableAny, CopyableAny>>) {
        __split_buffer::<tuple<CopyableAny, CopyableAny, CopyableAny>>::destroy_5(this)
    }
}

impl rt::Destroy for __split_buffer<TupleCopyableAnyCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleCopyableAnyCopyableAny>) {
        __split_buffer::<TupleCopyableAnyCopyableAny>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<TupleCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleCopyableAny>) {
        __split_buffer::<TupleCopyableAny>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>) {
        __split_buffer::<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>::destroy_element_of_impl_corpus_type(
            this,
        )
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeCopyableAny>) {
        __split_buffer::<TupleElementOfImplCorpusTypeCopyableAny>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny) {
        SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny::destroy_element_of_impl_corpus_type(this)
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>) {
        __split_buffer::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>) {
        __split_buffer::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType) {
        SplitBufferElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<tuple_13<ElementOfImplCorpusType, u8, bool>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple_13<ElementOfImplCorpusType, u8, bool>>) {
        __split_buffer::<tuple_13<ElementOfImplCorpusType, u8, bool>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>) {
        __split_buffer::<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>) {
        __split_buffer::<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>::destroy_element_of_impl_corpus_type(
            this,
        )
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeU8>) {
        __split_buffer::<TupleElementOfImplCorpusTypeU8>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<tuple_1_4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple_1_4>) { __split_buffer::<tuple_1_4>::destroy(this) }
}

impl rt::Destroy for __split_buffer<tuple<ASTNode, CopyableAny, CopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<ASTNode, CopyableAny, CopyableAny>>) {
        __split_buffer::<tuple<ASTNode, CopyableAny, CopyableAny>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<tuple<i32, i32, tuple_1_3>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<i32, i32, tuple_1_3>>) {
        __split_buffer::<tuple<i32, i32, tuple_1_3>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<TupleI32I32U8Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleI32I32U8Allocator>) {
        __split_buffer::<TupleI32I32U8Allocator>::destroy_i32(this)
    }
}

impl rt::Destroy for __split_buffer<TupleI32I32U8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleI32I32U8>) { __split_buffer::<TupleI32I32U8>::destroy_i32(this) }
}

impl rt::Destroy for __split_buffer<tuple_1_3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple_1_3>) { __split_buffer::<tuple_1_3>::destroy(this) }
}

impl rt::Destroy for __split_buffer<TupleArray<array<i32, 4>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleArray<array<i32, 4>>>) {
        __split_buffer::<TupleArray<array<i32, 4>>>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferCopyableAnyList {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferCopyableAnyList) { SplitBufferCopyableAnyList::destroy_2::<()>(this) }
}

impl rt::Destroy for SplitBufferI32List {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferI32List) { SplitBufferI32List::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<TupleU8ListTupleU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleU8ListTupleU8>) {
        __split_buffer::<TupleU8ListTupleU8>::destroy_u8_tuple(this)
    }
}

impl rt::Destroy for SplitBufferString {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferString) { SplitBufferString::destroy_2::<()>(this) }
}

impl rt::Destroy for SplitBufferElementOfImplCorpusTypeTupleVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferElementOfImplCorpusTypeTupleVariant) {
        SplitBufferElementOfImplCorpusTypeTupleVariant::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<TupleVariant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleVariant>) { __split_buffer::<TupleVariant>::destroy_2::<()>(this) }
}

impl rt::Destroy for SplitBufferVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferVariant) { SplitBufferVariant::destroy_tuple_variant(this) }
}

impl rt::Destroy for __split_buffer<TupleU8ListU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleU8ListU8>) {
        __split_buffer::<TupleU8ListU8>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferTuple) { SplitBufferTuple::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<TupleStringBasicStringCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleStringBasicStringCopyableAny>) {
        __split_buffer::<TupleStringBasicStringCopyableAny>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<TupleStringBasicStringString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleStringBasicStringString>) {
        __split_buffer::<TupleStringBasicStringString>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<TupleStringBasicStringI8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleStringBasicStringI8>) {
        __split_buffer::<TupleStringBasicStringI8>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<TupleCopyableAnyTupleCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleCopyableAnyTupleCopyableAny>) {
        __split_buffer::<TupleCopyableAnyTupleCopyableAny>::destroy_copyable_any_tuple(this)
    }
}

impl rt::Destroy for __split_buffer<TupleTuple<TupleCopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleTuple<TupleCopyableAny>>) {
        __split_buffer::<TupleTuple<TupleCopyableAny>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<TupleTuple<tuple_1_4>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleTuple<tuple_1_4>>) {
        __split_buffer::<TupleTuple<tuple_1_4>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<TupleU8Tuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleU8Tuple>) { __split_buffer::<TupleU8Tuple>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeTuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeTuple>) {
        __split_buffer::<TupleElementOfImplCorpusTypeTuple>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<TupleI8Variant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleI8Variant>) { __split_buffer::<TupleI8Variant>::destroy(this) }
}

impl rt::Destroy for __split_buffer<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>) {
        __split_buffer::<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeVariant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeVariant>) {
        __split_buffer::<TupleElementOfImplCorpusTypeVariant>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeVariantList> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeVariantList>) {
        __split_buffer::<TupleElementOfImplCorpusTypeVariantList>::destroy_tuple_list(this)
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeVariantVariant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeVariantVariant>) {
        __split_buffer::<TupleElementOfImplCorpusTypeVariantVariant>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<TupleFlagVariant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleFlagVariant>) { __split_buffer::<TupleFlagVariant>::destroy(this) }
}

impl rt::Destroy for __split_buffer<TupleI32VectorI32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleI32VectorI32>) {
        __split_buffer::<TupleI32VectorI32>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<TupleU8ElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleU8ElementOfImplCorpusType>) {
        __split_buffer::<TupleU8ElementOfImplCorpusType>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<tuple_1_5> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple_1_5>) { __split_buffer::<tuple_1_5>::destroy(this) }
}

impl rt::Destroy for __split_buffer<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>) {
        __split_buffer::<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrArray_2<[u8; 0], *mut u8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrArray_2<[u8; 0], *mut u8>>) {
        __split_buffer::<UniquePtrArray_2<[u8; 0], *mut u8>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<u32, default_delete<u32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<u32, default_delete<u32>>>) {
        __split_buffer::<unique_ptr<u32, default_delete<u32>>>::destroy_7(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<DeserializeThread, default_delete<DeserializeThread>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<DeserializeThread, default_delete<DeserializeThread>>>) {
        __split_buffer::<unique_ptr<DeserializeThread, default_delete<DeserializeThread>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<MergeThread, default_delete<MergeThread>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<MergeThread, default_delete<MergeThread>>>) {
        __split_buffer::<unique_ptr<MergeThread, default_delete<MergeThread>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<CachedData, default_delete<CachedData>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<CachedData, default_delete<CachedData>>>) {
        __split_buffer::<unique_ptr<CachedData, default_delete<CachedData>>>::destroy_5(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>>,
    ) {
        __split_buffer::<unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>>::destroy_5(this)
    }
}

impl rt::Destroy
    for __split_buffer<unique_ptr<ConcurrentAllocationThread, default_delete<ConcurrentAllocationThread>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<ConcurrentAllocationThread, default_delete<ConcurrentAllocationThread>>>,
    ) {
        __split_buffer::<unique_ptr<ConcurrentAllocationThread, default_delete<ConcurrentAllocationThread>>>::destroy_2::<
            (),
        >(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<IdentityMapOnClientThread, default_delete<IdentityMapOnClientThread>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<IdentityMapOnClientThread, default_delete<IdentityMapOnClientThread>>>,
    ) {
        __split_buffer::<unique_ptr<IdentityMapOnClientThread, default_delete<IdentityMapOnClientThread>>>::destroy_2::<()>(
            this,
        )
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<InfiniteLooperThread, default_delete<InfiniteLooperThread>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<InfiniteLooperThread, default_delete<InfiniteLooperThread>>>,
    ) {
        __split_buffer::<unique_ptr<InfiniteLooperThread, default_delete<InfiniteLooperThread>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        unique_ptr<LargeObjectConcurrentAllocationThread, default_delete<LargeObjectConcurrentAllocationThread>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            unique_ptr<LargeObjectConcurrentAllocationThread, default_delete<LargeObjectConcurrentAllocationThread>>,
        >,
    ) {
        __split_buffer::<
            unique_ptr<LargeObjectConcurrentAllocationThread, default_delete<LargeObjectConcurrentAllocationThread>>,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<unique_ptr<SharedFixedArrayAllocationThread, default_delete<SharedFixedArrayAllocationThread>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            unique_ptr<SharedFixedArrayAllocationThread, default_delete<SharedFixedArrayAllocationThread>>,
        >,
    ) {
        __split_buffer::<unique_ptr<SharedFixedArrayAllocationThread, default_delete<SharedFixedArrayAllocationThread>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        unique_ptr<SharedLargeOldSpaceAllocationThread, default_delete<SharedLargeOldSpaceAllocationThread>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            unique_ptr<SharedLargeOldSpaceAllocationThread, default_delete<SharedLargeOldSpaceAllocationThread>>,
        >,
    ) {
        __split_buffer::<
            unique_ptr<SharedLargeOldSpaceAllocationThread, default_delete<SharedLargeOldSpaceAllocationThread>>,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<unique_ptr<SharedMapSpaceAllocationThread, default_delete<SharedMapSpaceAllocationThread>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            unique_ptr<SharedMapSpaceAllocationThread, default_delete<SharedMapSpaceAllocationThread>>,
        >,
    ) {
        __split_buffer::<unique_ptr<SharedMapSpaceAllocationThread, default_delete<SharedMapSpaceAllocationThread>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<unique_ptr<SharedOldSpaceAllocationThread, default_delete<SharedOldSpaceAllocationThread>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            unique_ptr<SharedOldSpaceAllocationThread, default_delete<SharedOldSpaceAllocationThread>>,
        >,
    ) {
        __split_buffer::<unique_ptr<SharedOldSpaceAllocationThread, default_delete<SharedOldSpaceAllocationThread>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        unique_ptr<
            SharedTrustedLargeObjectSpaceAllocationThread,
            default_delete<SharedTrustedLargeObjectSpaceAllocationThread>,
        >,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            unique_ptr<
                SharedTrustedLargeObjectSpaceAllocationThread,
                default_delete<SharedTrustedLargeObjectSpaceAllocationThread>,
            >,
        >,
    ) {
        __split_buffer::<
            unique_ptr<
                SharedTrustedLargeObjectSpaceAllocationThread,
                default_delete<SharedTrustedLargeObjectSpaceAllocationThread>,
            >,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        unique_ptr<SharedTrustedSpaceAllocationThread, default_delete<SharedTrustedSpaceAllocationThread>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            unique_ptr<SharedTrustedSpaceAllocationThread, default_delete<SharedTrustedSpaceAllocationThread>>,
        >,
    ) {
        __split_buffer::<
            unique_ptr<SharedTrustedSpaceAllocationThread, default_delete<SharedTrustedSpaceAllocationThread>>,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        unique_ptr<TrustedToSharedTrustedPointerOnClient, default_delete<TrustedToSharedTrustedPointerOnClient>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            unique_ptr<TrustedToSharedTrustedPointerOnClient, default_delete<TrustedToSharedTrustedPointerOnClient>>,
        >,
    ) {
        __split_buffer::<
            unique_ptr<TrustedToSharedTrustedPointerOnClient, default_delete<TrustedToSharedTrustedPointerOnClient>>,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<IsolateAllocatingThread, default_delete<IsolateAllocatingThread>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<IsolateAllocatingThread, default_delete<IsolateAllocatingThread>>>,
    ) {
        __split_buffer::<unique_ptr<IsolateAllocatingThread, default_delete<IsolateAllocatingThread>>>::destroy_2::<()>(
            this,
        )
    }
}

impl rt::Destroy for SplitBufferI8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferI8) { SplitBufferI8::destroy(this) }
}

impl rt::Destroy for __split_buffer<VariantCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariantCopyableAny>) {
        __split_buffer::<VariantCopyableAny>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<variant<TraitsString, CopyConstructorStringTuple>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<variant<TraitsString, CopyConstructorStringTuple>>) {
        __split_buffer::<variant<TraitsString, CopyConstructorStringTuple>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>,
    ) {
        __split_buffer::<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferElementOfImplCorpusTypeVariantI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferElementOfImplCorpusTypeVariantI32) {
        SplitBufferElementOfImplCorpusTypeVariantI32::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<VariantI8TupleU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariantI8TupleU8>) {
        __split_buffer::<VariantI8TupleU8>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<VariantI8TupleU16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariantI8TupleU16>) {
        __split_buffer::<VariantI8TupleU16>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferElementOfImplCorpusTypeVariantU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferElementOfImplCorpusTypeVariantU32) {
        SplitBufferElementOfImplCorpusTypeVariantU32::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<variant_3<8, CopyAssignmentElementOfImplCorpusType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<variant_3<8, CopyAssignmentElementOfImplCorpusType>>) {
        __split_buffer::<variant_3<8, CopyAssignmentElementOfImplCorpusType>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<VariantElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariantElementOfImplCorpusType>) {
        __split_buffer::<VariantElementOfImplCorpusType>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<VariantVariant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariantVariant>) {
        __split_buffer::<VariantVariant>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>>) {
        __split_buffer::<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferFlag) { SplitBufferFlag::destroy(this) }
}

impl rt::Destroy for __split_buffer<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>) {
        __split_buffer::<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<vector<u16, allocator<u16>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<vector<u16, allocator<u16>>>) {
        __split_buffer::<vector<u16, allocator<u16>>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<Matcher<*const i32, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Matcher<*const i32, i32>>) {
        __split_buffer::<Matcher<*const i32, i32>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<MatcherUseCounterFeature> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MatcherUseCounterFeature>) {
        __split_buffer::<MatcherUseCounterFeature>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<MatcherString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MatcherString>) {
        __split_buffer::<MatcherString>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<Matcher<*const u8, u8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Matcher<*const u8, u8>>) {
        __split_buffer::<Matcher<*const u8, u8>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<Matcher<*const u32, u32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Matcher<*const u32, u32>>) {
        __split_buffer::<Matcher<*const u32, u32>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<Matcher<*const u16, u16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Matcher<*const u16, u16>>) {
        __split_buffer::<Matcher<*const u16, u16>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<Matcher<*const TryAbortResult, TryAbortResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Matcher<*const TryAbortResult, TryAbortResult>>) {
        __split_buffer::<Matcher<*const TryAbortResult, TryAbortResult>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<Matcher<*const *mut BasicBlock, *mut BasicBlock>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Matcher<*const *mut BasicBlock, *mut BasicBlock>>) {
        __split_buffer::<Matcher<*const *mut BasicBlock, *mut BasicBlock>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<Matcher<*mut Node>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Matcher<*mut Node>>) {
        __split_buffer::<Matcher<*mut Node>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<Matcher<*const *mut Node, *mut Node>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Matcher<*const *mut Node, *mut Node>>) {
        __split_buffer::<Matcher<*const *mut Node, *mut Node>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<RandomNumberGeneratorTest, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfo<RandomNumberGeneratorTest, i32>>) {
        __split_buffer::<InstantiationInfo<RandomNumberGeneratorTest, i32>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<InstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>>,
    ) {
        __split_buffer::<InstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>>::destroy_2::<()>(
            this,
        )
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>>) {
        __split_buffer::<InstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>) {
        __split_buffer::<InstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<SlotConstraintTest, TupleParameterType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfo<SlotConstraintTest, TupleParameterType>>) {
        __split_buffer::<InstantiationInfo<SlotConstraintTest, TupleParameterType>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<CommonSharedOperatorTest, SharedOperator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfo<CommonSharedOperatorTest, SharedOperator>>) {
        __split_buffer::<InstantiationInfo<CommonSharedOperatorTest, SharedOperator>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<InstantiationInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>>,
    ) {
        __split_buffer::<InstantiationInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>>::destroy_2::<()>(
            this,
        )
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<InstantiationInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>>,
    ) {
        __split_buffer::<InstantiationInfo<MachineLoadOperatorTest, TupleMachineRepresentationMachineType>>::destroy_2::<
            (),
        >(this)
    }
}

impl rt::Destroy
    for __split_buffer<InstantiationInfo<MachineStoreOperatorTest, TupleMachineRepresentationMachineRepresentation>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            InstantiationInfo<MachineStoreOperatorTest, TupleMachineRepresentationMachineRepresentation>,
        >,
    ) {
        __split_buffer::<InstantiationInfo<MachineStoreOperatorTest, TupleMachineRepresentationMachineRepresentation>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<InstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>>,
    ) {
        __split_buffer::<InstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<SimplifiedPureOperatorTest, PureOperator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfo<SimplifiedPureOperatorTest, PureOperator>>) {
        __split_buffer::<InstantiationInfo<SimplifiedPureOperatorTest, PureOperator>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>) {
        __split_buffer::<InstantiationInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<InstantiationInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>>,
    ) {
        __split_buffer::<InstantiationInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>>::destroy_2::<()>(
            this,
        )
    }
}

impl rt::Destroy
    for __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            InstantiationInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>,
        >,
    ) {
        __split_buffer::<InstantiationInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            InstantiationInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>,
        >,
    ) {
        __split_buffer::<InstantiationInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorChangeInt32ToInt64Test, LoadWithToInt64Extension>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            InstantiationInfo<TurboshaftInstructionSelectorChangeInt32ToInt64Test, LoadWithToInt64Extension>,
        >,
    ) {
        __split_buffer::<InstantiationInfo<TurboshaftInstructionSelectorChangeInt32ToInt64Test, LoadWithToInt64Extension>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            InstantiationInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>,
        >,
    ) {
        __split_buffer::<InstantiationInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>>,
    ) {
        __split_buffer::<InstantiationInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>>::destroy_2::<()>(
            this,
        )
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>>,
    ) {
        __split_buffer::<InstantiationInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>>::destroy_2::<()>(
            this,
        )
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>>,
    ) {
        __split_buffer::<InstantiationInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>>::destroy_2::<()>(
            this,
        )
    }
}

impl rt::Destroy
    for __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            InstantiationInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>,
        >,
    ) {
        __split_buffer::<InstantiationInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        InstantiationInfo<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest, ShuffleWithZeroInput>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            InstantiationInfo<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest, ShuffleWithZeroInput>,
        >,
    ) {
        __split_buffer::<
            InstantiationInfo<TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest, ShuffleWithZeroInput>,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            InstantiationInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>,
        >,
    ) {
        __split_buffer::<InstantiationInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<BytecodeGeneratorTest, path>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfo<BytecodeGeneratorTest, path>>) {
        __split_buffer::<InstantiationInfo<BytecodeGeneratorTest, path>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<SourcePositionTest, TupleI32TestCaseData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfo<SourcePositionTest, TupleI32TestCaseData>>) {
        __split_buffer::<InstantiationInfo<SourcePositionTest, TupleI32TestCaseData>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfoFunctionBodyDecoderTestAtomicInvalid> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfoFunctionBodyDecoderTestAtomicInvalid>) {
        __split_buffer::<InstantiationInfoFunctionBodyDecoderTestAtomicInvalid>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        InstantiationInfo<FunctionBodyDecoderTestAtomicInvalidPacked, TupleValueTypeSharedFlagSharedFlagTag>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            InstantiationInfo<FunctionBodyDecoderTestAtomicInvalidPacked, TupleValueTypeSharedFlagSharedFlagTag>,
        >,
    ) {
        __split_buffer::<
            InstantiationInfo<FunctionBodyDecoderTestAtomicInvalidPacked, TupleValueTypeSharedFlagSharedFlagTag>,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfoFunctionBodyDecoderTestAtomicRMWInvalid> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfoFunctionBodyDecoderTestAtomicRMWInvalid>) {
        __split_buffer::<InstantiationInfoFunctionBodyDecoderTestAtomicRMWInvalid>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<InstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>>,
    ) {
        __split_buffer::<InstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>>::destroy_2::<()>(
            this,
        )
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>>) {
        __split_buffer::<InstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<InstantiationInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            InstantiationInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>,
        >,
    ) {
        __split_buffer::<InstantiationInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<TrapHandlerTest, TrapHandlerStyle>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfo<TrapHandlerTest, TrapHandlerStyle>>) {
        __split_buffer::<InstantiationInfo<TrapHandlerTest, TrapHandlerStyle>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<WasmUseCounterTest, CompileType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfo<WasmUseCounterTest, CompileType>>) {
        __split_buffer::<InstantiationInfo<WasmUseCounterTest, CompileType>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<*mut ParameterizedTestSuiteInfoBase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut ParameterizedTestSuiteInfoBase>) {
        __split_buffer::<*mut ParameterizedTestSuiteInfoBase>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DriverActionSpec> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DriverActionSpec>) { __split_buffer::<DriverActionSpec>::destroy(this) }
}

impl rt::Destroy for __split_buffer<EdgeSpec> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EdgeSpec>) { __split_buffer::<EdgeSpec>::destroy(this) }
}

impl rt::Destroy for __split_buffer<SourceModuleSpec> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SourceModuleSpec>) {
        __split_buffer::<SourceModuleSpec>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<StmtSpec> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<StmtSpec>) { __split_buffer::<StmtSpec>::destroy(this) }
}

impl rt::Destroy for __split_buffer<SyntheticModuleKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SyntheticModuleKind>) {
        __split_buffer::<SyntheticModuleKind>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Global<v8_script::Module>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Global<v8_script::Module>>) {
        __split_buffer::<Global<v8_script::Module>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<*mut Isolate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Isolate>) { __split_buffer::<*mut Isolate>::destroy(this) }
}

impl rt::Destroy for __split_buffer<Local<String>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Local<String>>) { __split_buffer::<Local<String>>::destroy(this) }
}

impl rt::Destroy for __split_buffer<TracedReference<Object>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TracedReference<Object>>) {
        __split_buffer::<TracedReference<Object>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Location> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Location>) { __split_buffer::<Location>::destroy(this) }
}

impl rt::Destroy for __split_buffer<ScopeIteratorScopeType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ScopeIteratorScopeType>) {
        __split_buffer::<ScopeIteratorScopeType>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<ObjectRequest> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ObjectRequest>) { __split_buffer::<ObjectRequest>::destroy(this) }
}

impl rt::Destroy for __split_buffer<SnapshotScopeId> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SnapshotScopeId>) { __split_buffer::<SnapshotScopeId>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut SnapshotSourceScopeData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut SnapshotSourceScopeData>) {
        __split_buffer::<*mut SnapshotSourceScopeData>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<SnapshotSourceScopeData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SnapshotSourceScopeData>) {
        __split_buffer::<SnapshotSourceScopeData>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<*mut TracedReferenceWrapper> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut TracedReferenceWrapper>) {
        __split_buffer::<*mut TracedReferenceWrapper>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<VariableDefinition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariableDefinition>) {
        __split_buffer::<VariableDefinition>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<CollectorChunk<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CollectorChunk<i32>>) {
        __split_buffer::<CollectorChunk<i32>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<HeapNumber>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<HeapNumber>>) {
        __split_buffer::<DirectHandleUnchecked<HeapNumber>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<JSObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<JSObject>>) {
        __split_buffer::<DirectHandleUnchecked<JSObject>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<FeedbackSlot> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<FeedbackSlot>) { __split_buffer::<FeedbackSlot>::destroy(this) }
}

impl rt::Destroy for __split_buffer<Handle<FixedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle<FixedArray>>) {
        __split_buffer::<Handle<FixedArray>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Handle<HeapNumber>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle<HeapNumber>>) {
        __split_buffer::<Handle<HeapNumber>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Handle<JSArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle<JSArray>>) { __split_buffer::<Handle<JSArray>>::destroy(this) }
}

impl rt::Destroy for __split_buffer<Handle<Map>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle<Map>>) { __split_buffer::<Handle<Map>>::destroy(this) }
}

impl rt::Destroy for __split_buffer<Handle<crate::src::objects::string::String>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle<crate::src::objects::string::String>>) {
        __split_buffer::<Handle<crate::src::objects::string::String>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Handle<WasmExportedFunction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle<WasmExportedFunction>>) {
        __split_buffer::<Handle<WasmExportedFunction>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut ParkedThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut ParkedThread>) {
        __split_buffer::<*mut ParkedThread>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<PositionTableEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PositionTableEntry>) {
        __split_buffer::<PositionTableEntry>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<PropertyDetails> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PropertyDetails>) { __split_buffer::<PropertyDetails>::destroy(this) }
}

impl rt::Destroy for __split_buffer<Register> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Register>) { __split_buffer::<Register>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut RunningThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut RunningThread>) {
        __split_buffer::<*mut RunningThread>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut Segment> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Segment>) { __split_buffer::<*mut Segment>::destroy(this) }
}

impl rt::Destroy for __split_buffer<SegmentedTableBaseSegmentBase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SegmentedTableBaseSegmentBase>) {
        __split_buffer::<SegmentedTableBaseSegmentBase>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Tagged<FixedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Tagged<FixedArray>>) {
        __split_buffer::<Tagged<FixedArray>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<TokenValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TokenValue>) { __split_buffer::<TokenValue>::destroy(this) }
}

impl rt::Destroy for __split_buffer<WasmCodePointer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmCodePointer>) { __split_buffer::<WasmCodePointer>::destroy(this) }
}

impl rt::Destroy for __split_buffer<XMMRegister> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<XMMRegister>) { __split_buffer::<XMMRegister>::destroy(this) }
}

impl rt::Destroy for __split_buffer<AllocatedOperand> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<AllocatedOperand>) { __split_buffer::<AllocatedOperand>::destroy(this) }
}

impl rt::Destroy for __split_buffer<ConstantOperand> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ConstantOperand>) { __split_buffer::<ConstantOperand>::destroy(this) }
}

impl rt::Destroy for __split_buffer<FeedbackSource> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<FeedbackSource>) { __split_buffer::<FeedbackSource>::destroy(this) }
}

impl rt::Destroy for SplitBufferAllocator<*mut *mut FrameStateDescriptor> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut *mut FrameStateDescriptor>) {
        SplitBufferAllocator::<*mut *mut FrameStateDescriptor>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut *mut Instruction> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut *mut Instruction>) {
        SplitBufferAllocator::<*mut *mut Instruction>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<InstructionOperand> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstructionOperand>) {
        __split_buffer::<InstructionOperand>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<BlockCompletion> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BlockCompletion>) { __split_buffer::<BlockCompletion>::destroy(this) }
}

impl rt::Destroy for __split_buffer<LoopData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<LoopData>) { __split_buffer::<LoopData>::destroy(this) }
}

impl rt::Destroy for __split_buffer<PersistentMapI32<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PersistentMapI32<i32>>) {
        __split_buffer::<PersistentMapI32<i32>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Type> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Type>) { __split_buffer::<Type>::destroy(this) }
}

impl rt::Destroy for __split_buffer<*mut graph::Block> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut graph::Block>) {
        __split_buffer::<*mut graph::Block>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<RegisterTransfer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<RegisterTransfer>) { __split_buffer::<RegisterTransfer>::destroy(this) }
}

impl rt::Destroy for __split_buffer<GoldenCase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<GoldenCase>) { __split_buffer::<GoldenCase>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<IteratorStackEntry<i32, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<IteratorStackEntry<i32, i32>>) {
        __split_buffer::<IteratorStackEntry<i32, i32>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut regexp_nodes::Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut regexp_nodes::Node>) {
        __split_buffer::<*mut regexp_nodes::Node>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut InternalFieldData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut InternalFieldData>) {
        __split_buffer::<*mut InternalFieldData>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut OneByteResource> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut OneByteResource>) {
        __split_buffer::<*mut OneByteResource>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<*mut TwoByteResource> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut TwoByteResource>) {
        __split_buffer::<*mut TwoByteResource>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<DebugSideTableEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DebugSideTableEntry>) {
        __split_buffer::<DebugSideTableEntry>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<FuzzBinopOp> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<FuzzBinopOp>) { __split_buffer::<FuzzBinopOp>::destroy(this) }
}

impl rt::Destroy for __split_buffer<FieldType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<FieldType>) { __split_buffer::<FieldType>::destroy(this) }
}

impl rt::Destroy for __split_buffer<Module> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Module>) { __split_buffer::<Module>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<RecursionGroup> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<RecursionGroup>) {
        __split_buffer::<RecursionGroup>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<SubType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SubType>) { __split_buffer::<SubType>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<ValType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ValType>) { __split_buffer::<ValType>::destroy(this) }
}

impl rt::Destroy for __split_buffer<WasmModuleCompiled> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmModuleCompiled>) {
        __split_buffer::<WasmModuleCompiled>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<WasmModuleDecoded> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmModuleDecoded>) {
        __split_buffer::<WasmModuleDecoded>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<WasmModuleInstantiated> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmModuleInstantiated>) {
        __split_buffer::<WasmModuleInstantiated>::destroy(this)
    }
}

impl SplitBufferU8 {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_u8(this: *mut Self, mut __first: WrapIterU8Vector, __n: usize) {
        rt::scoped!(
            SplitBufferConstructTransactionU8Vector,
            tx = SplitBufferConstructTransactionU8Vector::new(
                this,
                SplitBufferSizeLayoutU8DictionaryEntry::end(this as *mut SplitBufferSizeLayoutU8DictionaryEntry),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<AllocatorU8DictionaryEntry>::construct_u8_vector(
                *SplitBufferSizeLayoutU8DictionaryEntry::__get_allocator(
                    this as *mut SplitBufferSizeLayoutU8DictionaryEntry,
                ),
                tx.__pos,
                __first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            WrapIterU8Vector::inc(&raw mut __first);
        }
    }
}

impl __split_buffer<string_view> {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_raw_view(
        this: *mut Self,
        mut __first: __wrap_iter<*mut raw_view>,
        __n: usize,
    ) {
        rt::scoped!(
            SplitBufferConstructTransactionStringView,
            tx = SplitBufferConstructTransactionStringView::new(
                this,
                __split_buffer_size_layout::<__split_buffer<string_view>, string_view>::end(
                    this as *mut __split_buffer_size_layout<__split_buffer<string_view>, string_view>
                ),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<string_view>>::construct_i8(
                *__split_buffer_size_layout::<__split_buffer<string_view>, string_view>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<string_view>, string_view>,
                ),
                tx.__pos,
                *__first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*mut raw_view>::inc(&raw mut __first);
        }
    }
}

impl __split_buffer_2<i32, ZoneIntAllocator> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_2::<i32, ZoneIntAllocator>::__front_cap(
            this as *mut __split_buffer_size_layout_2<i32, ZoneIntAllocator>,
        )
        .is_null()
        {}
    }
}

impl __split_buffer<u8> {
    #[inline]
    pub unsafe fn emplace_back_u8(this: *mut Self, __args: *const u8) {
        let mut end = __split_buffer_size_layout::<__split_buffer<u8>, u8>::end(
            this as *mut __split_buffer_size_layout<__split_buffer<u8>, u8>,
        );
        if __split_buffer_size_layout::<__split_buffer<u8>, u8>::__back_spare(
            this as *const __split_buffer_size_layout<__split_buffer<u8>, u8>,
        ) == 0
        {
            if __split_buffer_size_layout::<__split_buffer<u8>, u8>::__front_spare(
                this as *const __split_buffer_size_layout<__split_buffer<u8>, u8>,
            ) > 0
            {
                let mut d = __split_buffer_size_layout::<__split_buffer<u8>, u8>::__front_spare(
                    this as *const __split_buffer_size_layout<__split_buffer<u8>, u8>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move__4::<u8>(
                    __split_buffer_size_layout::<__split_buffer<u8>, u8>::begin(
                        this as *mut __split_buffer_size_layout<__split_buffer<u8>, u8>,
                    ),
                    end,
                    __split_buffer_size_layout::<__split_buffer<u8>, u8>::begin(
                        this as *mut __split_buffer_size_layout<__split_buffer<u8>, u8>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout::<__split_buffer<u8>, u8>::__set_valid_range(
                    this as *mut __split_buffer_size_layout<__split_buffer<u8>, u8>,
                    __split_buffer_size_layout::<__split_buffer<u8>, u8>::begin(
                        this as *mut __split_buffer_size_layout<__split_buffer<u8>, u8>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout::<__split_buffer<u8>, u8>::capacity(
                        this as *const __split_buffer_size_layout<__split_buffer<u8>, u8>,
                    ))
                    .max(1);
                rt::scoped!(
                    Self,
                    t = Self::new_usize_2(
                        c,
                        c / 4,
                        *__split_buffer_size_layout::<__split_buffer<u8>, u8>::__get_allocator(
                            this as *mut __split_buffer_size_layout<__split_buffer<u8>, u8>
                        )
                    )
                );
                Self::__construct_at_end_ptr(
                    &raw mut t,
                    move_iterator::<*mut u8>::new(__split_buffer_size_layout::<__split_buffer<u8>, u8>::begin(
                        this as *mut __split_buffer_size_layout<__split_buffer<u8>, u8>,
                    )),
                    move_iterator::<*mut u8>::new(end),
                );
                __split_buffer_size_layout::<__split_buffer<u8>, u8>::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<u8>, u8>,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits::<allocator<u8>>::construct_ref_3::<allocator<u8>, u8>(
            *__split_buffer_size_layout::<__split_buffer<u8>, u8>::__get_allocator(
                this as *mut __split_buffer_size_layout<__split_buffer<u8>, u8>,
            ),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<u8>, u8>::__set_sentinel(
            this as *mut __split_buffer_size_layout<__split_buffer<u8>, u8>,
            end,
        );
    }
}

impl __split_buffer<ValType> {
    #[inline]
    pub unsafe fn emplace_back_val_type(this: *mut Self, __args: *mut ValType) {
        let mut end = __split_buffer_size_layout::<__split_buffer<ValType>, ValType>::end(
            this as *mut __split_buffer_size_layout<__split_buffer<ValType>, ValType>,
        );
        if __split_buffer_size_layout::<__split_buffer<ValType>, ValType>::__back_spare(
            this as *const __split_buffer_size_layout<__split_buffer<ValType>, ValType>,
        ) == 0
        {
            if __split_buffer_size_layout::<__split_buffer<ValType>, ValType>::__front_spare(
                this as *const __split_buffer_size_layout<__split_buffer<ValType>, ValType>,
            ) > 0
            {
                let mut d = __split_buffer_size_layout::<__split_buffer<ValType>, ValType>::__front_spare(
                    this as *const __split_buffer_size_layout<__split_buffer<ValType>, ValType>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = algorithm::move_::<*mut ValType, *mut ValType>(
                    __split_buffer_size_layout::<__split_buffer<ValType>, ValType>::begin(
                        this as *mut __split_buffer_size_layout<__split_buffer<ValType>, ValType>,
                    ),
                    end,
                    __split_buffer_size_layout::<__split_buffer<ValType>, ValType>::begin(
                        this as *mut __split_buffer_size_layout<__split_buffer<ValType>, ValType>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout::<__split_buffer<ValType>, ValType>::__set_valid_range(
                    this as *mut __split_buffer_size_layout<__split_buffer<ValType>, ValType>,
                    __split_buffer_size_layout::<__split_buffer<ValType>, ValType>::begin(
                        this as *mut __split_buffer_size_layout<__split_buffer<ValType>, ValType>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout::<__split_buffer<ValType>, ValType>::capacity(
                        this as *const __split_buffer_size_layout<__split_buffer<ValType>, ValType>,
                    ))
                    .max(1);
                rt::scoped!(
                    Self,
                    t = Self::new(
                        c,
                        c / 4,
                        *__split_buffer_size_layout::<__split_buffer<ValType>, ValType>::__get_allocator(
                            this as *mut __split_buffer_size_layout<__split_buffer<ValType>, ValType>
                        )
                    )
                );
                Self::__construct_at_end_ptr_move_iterator_2(
                    &raw mut t,
                    move_iterator::<*mut ValType>::new(
                        __split_buffer_size_layout::<__split_buffer<ValType>, ValType>::begin(
                            this as *mut __split_buffer_size_layout<__split_buffer<ValType>, ValType>,
                        ),
                    ),
                    move_iterator::<*mut ValType>::new(end),
                );
                __split_buffer_size_layout::<__split_buffer<ValType>, ValType>::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<ValType>, ValType>,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits::<allocator<ValType>>::construct_ref_4::<allocator<ValType>, ValType>(
            *__split_buffer_size_layout::<__split_buffer<ValType>, ValType>::__get_allocator(
                this as *mut __split_buffer_size_layout<__split_buffer<ValType>, ValType>,
            ),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<ValType>, ValType>::__set_sentinel(
            this as *mut __split_buffer_size_layout<__split_buffer<ValType>, ValType>,
            end,
        );
    }
}
