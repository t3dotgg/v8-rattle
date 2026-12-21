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
use crate::include::v8_script::{CachedData, ConsumeCodeCacheTask, Module};
use crate::include::v8_traced_handle::TracedReference;
use crate::lib::absl::functional::any_invocable::AnyInvocable_2;
use crate::lib::algorithm::{move_, move_ptr};
use crate::lib::array::array;
use crate::lib::filesystem::path;
use crate::lib::iterator::move_iterator;
use crate::lib::json::value::Value;
use crate::lib::list::{ListElementOfImplCorpusType, __list_node, list};
use crate::lib::map::MapI32I32Allocator;
use crate::lib::memory::{
    __uninitialized_allocator_relocate_allocator_3, allocator, allocator_traits, default_delete, shared_ptr, unique_ptr,
};
use crate::lib::optional::OptionalASTNode;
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
    SplitBufferConstructTransactionI32WalkState, SplitBufferConstructTransactionI8Allocator,
    SplitBufferConstructTransactionI8Ptr, SplitBufferConstructTransactionInstructionPtr,
    SplitBufferConstructTransactionModule, SplitBufferConstructTransactionNFAThread,
    SplitBufferConstructTransactionPositionTableEntry, SplitBufferConstructTransactionPrefilter,
    SplitBufferConstructTransactionPrefilterInfo, SplitBufferConstructTransactionPrefilterTreeEntry,
    SplitBufferConstructTransactionRecursionGroup, SplitBufferConstructTransactionRegexpAllocator,
    SplitBufferConstructTransactionRegexpDFAEdge, SplitBufferConstructTransactionRegexpDFAState,
    SplitBufferConstructTransactionRegexpWalkState, SplitBufferConstructTransactionSnapshotData,
    SplitBufferConstructTransactionSnapshotData_4, SplitBufferConstructTransactionSnapshotData_5,
    SplitBufferConstructTransactionSourceModuleSpec, SplitBufferConstructTransactionStmtSpec,
    SplitBufferConstructTransactionStringDictionaryEntry, SplitBufferConstructTransactionStringView,
    SplitBufferConstructTransactionSubType, SplitBufferConstructTransactionSyntheticModuleKind,
    SplitBufferConstructTransactionU16Vector, SplitBufferConstructTransactionU8Vector,
    SplitBufferConstructTransactionValType, SplitBufferConstructTransactionValueAllocator, SplitBufferCopyableAnyList,
    SplitBufferCopyableAnyTuple, SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny,
    SplitBufferElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
    SplitBufferElementOfImplCorpusTypeTupleVariant, SplitBufferElementOfImplCorpusTypeVariantI32,
    SplitBufferElementOfImplCorpusTypeVariantU32, SplitBufferFlag, SplitBufferI32List, SplitBufferI32Vector,
    SplitBufferI8Variant, SplitBufferString, SplitBufferTestInfo, SplitBufferTuple, SplitBufferU16, SplitBufferU8Array,
    SplitBufferU8Vector, SplitBufferVariant, __split_buffer, __split_buffer_2, __split_buffer_size_layout,
};
use crate::lib::string::string;
use crate::lib::tuple::{
    TupleArray, TupleCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleElementOfImplCorpusTypeVariantList, TupleFlagVariant,
    TupleI32I32U8, TupleI32I32U8Allocator, TupleI8Variant, TupleTuple, TupleU8ListTupleU8, TupleU8ListU8, tuple,
    tuple_13, tuple_1_2, tuple_1_3, tuple_1_4,
};
use crate::lib::utility::{PairU8SpanTestObject, pair};
use crate::lib::variant::{
    CopyAssignmentElementOfImplCorpusType, CopyAssignmentElementOfImplCorpusTypeTuple,
    CopyConstructorElementOfImplCorpusType, CopyConstructorStringTuple, TraitsElementOfImplCorpusType, TraitsString,
    VariantCopyableAny, VariantElementOfImplCorpusType, VariantI8TupleU16, VariantI8TupleU8, VariantVariant, variant,
    variant_2,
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
use crate::src::copies::lib::tuple::TupleBool;
use crate::src::debug::debug_interface::ScopeIteratorScopeType;
use crate::src::debug::interface_types::Location;
use crate::src::handles::handles::{DirectHandleUnchecked, Handle_2};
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
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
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
use crate::test_::unittests::libplatform::default_worker_threads_task_runner_unittest::PostingThread;
use crate::test_::unittests::parser::scanner_streams_unittest::ChunkSourceChunk;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{
    SnapshotScopeId, SnapshotSourceScopeData, VariableDefinition,
};
use crate::test_::unittests::sandbox::bytecode_verifier_unittest::BytecodeVerifierForbiddenRuntimeFunctionTest;
use crate::test_::unittests::snapshot::serialize_unittest::InternalFieldData;
use crate::test_::unittests::strings::shared_strings_unittest::{OneByteResource, TwoByteResource};
use crate::test_::unittests::utils::identity_map_unittest::IdentityMapOnClientThread;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest;
use crate::test_::unittests::wasm::function_body_decoder_unittest::{
    FunctionBodyDecoderTestAtomicInvalidPacked, FunctionBodyDecoderTestOnBothMemoryTypes,
    FunctionBodyDecoderTestTable64,
};
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
use crate::test_::unittests::wasm::memory_protection_unittest::ParameterizedMemoryProtectionTestWithSignalHandling;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzBinopOp;
use crate::test_::unittests::wasm::trap_handler_native_unittest::{TrapHandlerStyle, TrapHandlerTest};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, RecursionGroup, SubType, ValType};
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
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher, MatcherDescriberInterface, MatcherString, MatcherUseCounterFeature,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    InstantiationInfo, InstantiationInfoFunctionBodyDecoderTestAtomicInvalid,
    InstantiationInfoFunctionBodyDecoderTestAtomicRMWInvalid, ParameterizedTestSuiteInfoBase,
    ParameterizedTestSuiteInfoTestInfo, ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicInvalid,
    ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicRMWInvalid,
};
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
use rt::{Place as _, Ptr, Text as _};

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
        &self,
        __pivot: Ptr<Value>,
        __first: Ptr<Ptr<Value>>,
        __n: Ptr<usize>,
        __capacity: Ptr<usize>,
    ) -> Ptr<Value> {
        let result = self.__begin;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator_3::<Value>(self.__front_cap.p().cast(), __pivot, last, self.end());
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        self.m().__size = self.__size.wrapping_add(relocated_so_far as usize);
        *__n.m() = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = self.__begin.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator_3::<Value>(
            self.__front_cap.p().cast(),
            *__first,
            __pivot,
            new_begin,
        );
        self.m().__begin = new_begin;
        self.m().__size = self.__size.wrapping_add(*__n);
        *__n.m() = 0; // All the objects have been destroyed by relocating them.
        self.__swap_layouts(__first, __n, __capacity);
        self.m().__front_cap = self.__begin;
        result
    }
}

impl rt::Destroy for SplitBufferConstructTransactionValueAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionValueAllocator) {
        SplitBufferConstructTransactionValueAllocator::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI8Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI8Ptr) {
        SplitBufferConstructTransactionI8Ptr::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI8Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI8Allocator) {
        SplitBufferConstructTransactionI8Allocator::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionCopyableAny) {
        SplitBufferConstructTransactionCopyableAny::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionStringDictionaryEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionStringDictionaryEntry) {
        SplitBufferConstructTransactionStringDictionaryEntry::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI32Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI32Vector) {
        SplitBufferConstructTransactionI32Vector::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionU8Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionU8Vector) {
        SplitBufferConstructTransactionU8Vector::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionU16Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionU16Vector) {
        SplitBufferConstructTransactionU16Vector::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionFuzzTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFuzzTest) {
        SplitBufferConstructTransactionFuzzTest::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionFuzzTestFuzzerImplInput {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFuzzTestFuzzerImplInput) {
        SplitBufferConstructTransactionFuzzTestFuzzerImplInput::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionRegexpDFAEdge {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionRegexpDFAEdge) {
        SplitBufferConstructTransactionRegexpDFAEdge::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionRegexpDFAState {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionRegexpDFAState) {
        SplitBufferConstructTransactionRegexpDFAState::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDFAState {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDFAState) {
        SplitBufferConstructTransactionDFAState::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionNFAThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionNFAThread) {
        SplitBufferConstructTransactionNFAThread::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionPrefilter {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionPrefilter) {
        SplitBufferConstructTransactionPrefilter::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionPrefilterTreeEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionPrefilterTreeEntry) {
        SplitBufferConstructTransactionPrefilterTreeEntry::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionRegexpAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionRegexpAllocator) {
        SplitBufferConstructTransactionRegexpAllocator::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionBoolWalkState {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionBoolWalkState) {
        SplitBufferConstructTransactionBoolWalkState::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI32WalkState {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI32WalkState) {
        SplitBufferConstructTransactionI32WalkState::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionFrag {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFrag) {
        SplitBufferConstructTransactionFrag::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionPrefilterInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionPrefilterInfo) {
        SplitBufferConstructTransactionPrefilterInfo::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionRegexpWalkState {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionRegexpWalkState) {
        SplitBufferConstructTransactionRegexpWalkState::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI16) {
        SplitBufferConstructTransactionI16::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionStringView {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionStringView) {
        SplitBufferConstructTransactionStringView::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDriverActionSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDriverActionSpec) {
        SplitBufferConstructTransactionDriverActionSpec::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionEdgeSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionEdgeSpec) {
        SplitBufferConstructTransactionEdgeSpec::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSourceModuleSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSourceModuleSpec) {
        SplitBufferConstructTransactionSourceModuleSpec::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionStmtSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionStmtSpec) {
        SplitBufferConstructTransactionStmtSpec::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSyntheticModuleKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSyntheticModuleKind) {
        SplitBufferConstructTransactionSyntheticModuleKind::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFixedArray) {
        SplitBufferConstructTransactionFixedArray::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionPositionTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionPositionTableEntry) {
        SplitBufferConstructTransactionPositionTableEntry::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionFrameStateDescriptor {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFrameStateDescriptor) {
        SplitBufferConstructTransactionFrameStateDescriptor::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionInstructionPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionInstructionPtr) {
        SplitBufferConstructTransactionInstructionPtr::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData) {
        SplitBufferConstructTransactionSnapshotData::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_4) {
        SplitBufferConstructTransactionSnapshotData_4::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_5) {
        SplitBufferConstructTransactionSnapshotData_5::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionBoolSnapshotTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionBoolSnapshotTableEntry) {
        SplitBufferConstructTransactionBoolSnapshotTableEntry::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI32SnapshotTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI32SnapshotTableEntry) {
        SplitBufferConstructTransactionI32SnapshotTableEntry::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI32SnapshotTableEntry_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI32SnapshotTableEntry_2) {
        SplitBufferConstructTransactionI32SnapshotTableEntry_2::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionFuzzBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFuzzBinopOp) {
        SplitBufferConstructTransactionFuzzBinopOp::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionFieldType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFieldType) {
        SplitBufferConstructTransactionFieldType::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionModule) {
        SplitBufferConstructTransactionModule::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionRecursionGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionRecursionGroup) {
        SplitBufferConstructTransactionRecursionGroup::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSubType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSubType) {
        SplitBufferConstructTransactionSubType::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionValType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionValType) {
        SplitBufferConstructTransactionValType::destroy(&*this)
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
    unsafe fn destroy(this: *mut __split_buffer<ChunkSourceChunk>) {
        __split_buffer::<ChunkSourceChunk>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Value>) { __split_buffer::<Value>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<AnyInvocable_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<AnyInvocable_2>) {
        __split_buffer::<AnyInvocable_2>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<string>>) { __split_buffer::<Ptr<string>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<MatcherDescriberInterface>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<MatcherDescriberInterface>>) {
        __split_buffer::<Ptr<MatcherDescriberInterface>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<SnapshotSourceScopeData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<SnapshotSourceScopeData>>) {
        __split_buffer::<Ptr<SnapshotSourceScopeData>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<Operator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Operator>>) { __split_buffer::<Ptr<Operator>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<SubType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<SubType>>) { __split_buffer::<Ptr<SubType>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Block> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Block>) { __split_buffer::<Block>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<TestAllocationSamplerAllocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TestAllocationSamplerAllocation>) {
        __split_buffer::<TestAllocationSamplerAllocation>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>>) {
        __split_buffer::<BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>>) {
        __split_buffer::<BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<BasicMember<member_unittest::GCed, UntracedMemberTag, NoWriteBarrierPolicy>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<BasicMember<member_unittest::GCed, UntracedMemberTag, NoWriteBarrierPolicy>>,
    ) {
        __split_buffer::<BasicMember<member_unittest::GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<BasicPersistent<GCed, StrongPersistentPolicy>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BasicPersistent<GCed, StrongPersistentPolicy>>) {
        __split_buffer::<BasicPersistent<GCed, StrongPersistentPolicy>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<BasicPersistent<GCed, WeakPersistentPolicy>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BasicPersistent<GCed, WeakPersistentPolicy>>) {
        __split_buffer::<BasicPersistent<GCed, WeakPersistentPolicy>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<BasicPersistent<sweeper_unittest::GCed<240>, StrongPersistentPolicy>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BasicPersistent<sweeper_unittest::GCed<240>, StrongPersistentPolicy>>) {
        __split_buffer::<BasicPersistent<sweeper_unittest::GCed<240>, StrongPersistentPolicy>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<BasicPersistent<EphemeronKey, StrongPersistentPolicy>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BasicPersistent<EphemeronKey, StrongPersistentPolicy>>) {
        __split_buffer::<BasicPersistent<EphemeronKey, StrongPersistentPolicy>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<CopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CopyableAny>) { __split_buffer::<CopyableAny>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<DictionaryEntry<string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DictionaryEntry<string>>) {
        __split_buffer::<DictionaryEntry<string>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for SplitBufferI32Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferI32Vector) { SplitBufferI32Vector::destroy_2::<()>(&*this) }
}

impl rt::Destroy for SplitBufferU8Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferU8Vector) { SplitBufferU8Vector::destroy_2::<()>(&*this) }
}

impl rt::Destroy for SplitBufferU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferU16) { SplitBufferU16::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<ElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ElementOfImplCorpusType>) {
        __split_buffer::<ElementOfImplCorpusType>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<FilePathAndData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<FilePathAndData>) {
        __split_buffer::<FilePathAndData>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<FuzzTest>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<FuzzTest>>) {
        SplitBufferAllocator::<Ptr<FuzzTest>>::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<FuzzTestFuzzerImplInput>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<FuzzTestFuzzerImplInput>>) {
        SplitBufferAllocator::<Ptr<FuzzTestFuzzerImplInput>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<FuzzTestFuzzerImplInput> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<FuzzTestFuzzerImplInput>) {
        __split_buffer::<FuzzTestFuzzerImplInput>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<RegexpDFAEdge> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<RegexpDFAEdge>) { __split_buffer::<RegexpDFAEdge>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<RegexpDFAState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<RegexpDFAState>) {
        __split_buffer::<RegexpDFAState>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<StateTransition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<StateTransition>) {
        __split_buffer::<StateTransition>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<ASTNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<ASTNode>>) { __split_buffer::<Ptr<ASTNode>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<ASTNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ASTNode>) { __split_buffer::<ASTNode>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<IRObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<IRObject>) { __split_buffer::<IRObject>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer_2<i32, RecyclingZoneAllocator<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_2<i32, RecyclingZoneAllocator<i32>>) {
        __split_buffer_2::<i32, RecyclingZoneAllocator<i32>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer_2<i32, ZoneIntAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_2<i32, ZoneIntAllocator>) {
        __split_buffer_2::<i32, ZoneIntAllocator>::destroy_i32(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<Ptr<DFAState>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<Ptr<DFAState>>>) {
        SplitBufferAllocator::<Ptr<Ptr<DFAState>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Frame> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Frame>) { __split_buffer::<Frame>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<NFAThread>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<NFAThread>>) {
        SplitBufferAllocator::<Ptr<NFAThread>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<Prefilter>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Prefilter>>) { __split_buffer::<Ptr<Prefilter>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<PrefilterTreeEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PrefilterTreeEntry>) {
        __split_buffer::<PrefilterTreeEntry>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<ProgInst> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ProgInst>) { __split_buffer::<ProgInst>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<RE2>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<RE2>>) { __split_buffer::<Ptr<RE2>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<Regexp>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Regexp>>) { __split_buffer::<Ptr<Regexp>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<RuneRange> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<RuneRange>) { __split_buffer::<RuneRange>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Splice> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Splice>) { __split_buffer::<Splice>::destroy(&*this) }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<WalkState<bool>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<WalkState<bool>>>) {
        SplitBufferAllocator::<Ptr<WalkState<bool>>>::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<WalkState<i32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<WalkState<i32>>>) {
        SplitBufferAllocator::<Ptr<WalkState<i32>>>::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<WalkState<Frag>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<WalkState<Frag>>>) {
        SplitBufferAllocator::<Ptr<WalkState<Frag>>>::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<WalkState<Ptr<PrefilterInfo>>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<WalkState<Ptr<PrefilterInfo>>>>) {
        SplitBufferAllocator::<Ptr<WalkState<Ptr<PrefilterInfo>>>>::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<WalkState<Ptr<Regexp>>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<WalkState<Ptr<Regexp>>>>) {
        SplitBufferAllocator::<Ptr<WalkState<Ptr<Regexp>>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<i16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<i16>) { __split_buffer::<i16>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<array<i32, 4>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<array<i32, 4>>) { __split_buffer::<array<i32, 4>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<array<u8, 16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<array<u8, 16>>) { __split_buffer::<array<u8, 16>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<list<CopyableAny, allocator<CopyableAny>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<list<CopyableAny, allocator<CopyableAny>>>) {
        __split_buffer::<list<CopyableAny, allocator<CopyableAny>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<list<ElementOfImplCorpusType, allocator<usize>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<list<ElementOfImplCorpusType, allocator<usize>>>) {
        __split_buffer::<list<ElementOfImplCorpusType, allocator<usize>>>::destroy_2::<allocator<__list_node<usize>>>(
            &*this,
        )
    }
}

impl rt::Destroy for __split_buffer<list<i32, allocator<i32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<list<i32, allocator<i32>>>) {
        __split_buffer::<list<i32, allocator<i32>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<list<TupleI8, allocator<TupleI8>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<list<TupleI8, allocator<TupleI8>>>) {
        __split_buffer::<list<TupleI8, allocator<TupleI8>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<ListElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ListElementOfImplCorpusType>) {
        __split_buffer::<ListElementOfImplCorpusType>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>,
    ) {
        __split_buffer::<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>::destroy_2::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for __split_buffer<list<TupleU8ListU8, allocator<TupleU8ListU8>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<list<TupleU8ListU8, allocator<TupleU8ListU8>>>) {
        __split_buffer::<list<TupleU8ListU8, allocator<TupleU8ListU8>>>::destroy_2::<()>(&*this)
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
        __split_buffer::<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<list<TupleI8Variant, allocator<TupleI8Variant>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<list<TupleI8Variant, allocator<TupleI8Variant>>>) {
        __split_buffer::<list<TupleI8Variant, allocator<TupleI8Variant>>>::destroy_2::<()>(&*this)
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
        __split_buffer::<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>::destroy_2::<()>(&*this)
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
        >::destroy_2::<()>(&*this)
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
        >::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>>,
    ) {
        __split_buffer::<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>>::destroy_2::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for __split_buffer<list<VariantVariant, allocator<VariantVariant>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<list<VariantVariant, allocator<VariantVariant>>>) {
        __split_buffer::<list<VariantVariant, allocator<VariantVariant>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<MapI32I32Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MapI32I32Allocator>) {
        __split_buffer::<MapI32I32Allocator>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<OptionalASTNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<OptionalASTNode>) {
        __split_buffer::<OptionalASTNode>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<Ptr<HeapObjectHeader>, bool>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<Ptr<HeapObjectHeader>, bool>>) {
        __split_buffer::<pair<Ptr<HeapObjectHeader>, bool>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<f64, usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<f64, usize>>) {
        __split_buffer::<pair<f64, usize>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<PairU8SpanTestObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PairU8SpanTestObject>) {
        __split_buffer::<PairU8SpanTestObject>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<string, Ptr<Regexp>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<string, Ptr<Regexp>>>) {
        __split_buffer::<pair<string, Ptr<Regexp>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<u32, string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<u32, string>>) {
        __split_buffer::<pair<u32, string>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<usize, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<usize, i32>>) {
        __split_buffer::<pair<usize, i32>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<LocationOperand, LocationOperand>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<LocationOperand, LocationOperand>>) {
        __split_buffer::<pair<LocationOperand, LocationOperand>>::destroy(&*this)
    }
}

impl rt::Destroy
    for __split_buffer<pair<Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, Ptr<rt::c_void>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<pair<Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, Ptr<rt::c_void>>>,
    ) {
        __split_buffer::<pair<Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, Ptr<rt::c_void>>>::destroy(
            &*this,
        )
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<ExpectationBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<ExpectationBase>>) {
        __split_buffer::<shared_ptr<ExpectationBase>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<RandomNumberGeneratorTest, i32>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<RandomNumberGeneratorTest, i32>>>,
    ) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfo<RandomNumberGeneratorTest, i32>>>::destroy_2::<()>(
            &*this,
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
        >::destroy_2::<()>(&*this)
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
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfo<ExperimentalFlagImplicationTest, FlagAndName>>>::destroy_2::<()>(&*this)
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
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>>::destroy_2::<()>(&*this)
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
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfo<SlotConstraintTest, TupleParameterType>>>::destroy_2::<()>(&*this)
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
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfo<CommonSharedOperatorTest, SharedOperator>>>::destroy_2::<()>(&*this)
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
        >::destroy_2::<()>(&*this)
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
        >::destroy_2::<()>(&*this)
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
        >::destroy_2::<()>(&*this)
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
        >::destroy_2::<()>(&*this)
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
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfo<SimplifiedPureOperatorTest, PureOperator>>>::destroy_2::<()>(&*this)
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
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>>::destroy_2::<()>(&*this)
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
        >::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for SplitBufferTestInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferTestInfo) { SplitBufferTestInfo::destroy_2::<()>(&*this) }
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
        >::destroy_2::<()>(&*this)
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
        >::destroy_2::<()>(&*this)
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
        >::destroy_2::<()>(&*this)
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
        >::destroy_2::<()>(&*this)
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
        >::destroy_2::<()>(&*this)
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
        >::destroy_2::<()>(&*this)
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
        >::destroy_2::<()>(&*this)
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
        >::destroy_2::<()>(&*this)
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
        >::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<BytecodeGeneratorTest, path>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<BytecodeGeneratorTest, path>>>,
    ) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfo<BytecodeGeneratorTest, path>>>::destroy_2::<()>(
            &*this,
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
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfo<SourcePositionTest, TupleI32TestCaseData>>>::destroy_2::<()>(&*this)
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
        >(&*this)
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
        >::destroy_2::<()>(&*this)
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
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfoFunctionBodyDecoderTestAtomicRMWInvalid>>::destroy_2::<()>(&*this)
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
        >::destroy_2::<()>(&*this)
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
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfo<FunctionBodyDecoderTestTable64, AddressType>>>::destroy_2::<()>(&*this)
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
        >::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TrapHandlerTest, TrapHandlerStyle>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TrapHandlerTest, TrapHandlerStyle>>>,
    ) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfo<TrapHandlerTest, TrapHandlerStyle>>>::destroy_2::<
            (),
        >(&*this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<WasmUseCounterTest, CompileType>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfo<WasmUseCounterTest, CompileType>>>,
    ) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfo<WasmUseCounterTest, CompileType>>>::destroy_2::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for __split_buffer<TupleBool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleBool>) { __split_buffer::<TupleBool>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<TupleI8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleI8>) { __split_buffer::<TupleI8>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<TupleF64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleF64>) { __split_buffer::<TupleF64>::destroy(&*this) }
}

impl rt::Destroy for SplitBufferCopyableAnyTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferCopyableAnyTuple) { SplitBufferCopyableAnyTuple::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<tuple<CopyableAny, CopyableAny, CopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<CopyableAny, CopyableAny, CopyableAny>>) {
        __split_buffer::<tuple<CopyableAny, CopyableAny, CopyableAny>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<TupleCopyableAnyCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleCopyableAnyCopyableAny>) {
        __split_buffer::<TupleCopyableAnyCopyableAny>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<TupleCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleCopyableAny>) {
        __split_buffer::<TupleCopyableAny>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>) {
        __split_buffer::<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeCopyableAny>) {
        __split_buffer::<TupleElementOfImplCorpusTypeCopyableAny>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny) {
        SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>) {
        __split_buffer::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>) {
        __split_buffer::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for SplitBufferElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType) {
        SplitBufferElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<tuple_13<ElementOfImplCorpusType, u8, bool>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple_13<ElementOfImplCorpusType, u8, bool>>) {
        __split_buffer::<tuple_13<ElementOfImplCorpusType, u8, bool>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>) {
        __split_buffer::<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>) {
        __split_buffer::<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeU8>) {
        __split_buffer::<TupleElementOfImplCorpusTypeU8>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<tuple_1_3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple_1_3>) { __split_buffer::<tuple_1_3>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<tuple<ASTNode, CopyableAny, CopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<ASTNode, CopyableAny, CopyableAny>>) {
        __split_buffer::<tuple<ASTNode, CopyableAny, CopyableAny>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<tuple<i32, i32, tuple_1_2>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<i32, i32, tuple_1_2>>) {
        __split_buffer::<tuple<i32, i32, tuple_1_2>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<TupleI32I32U8Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleI32I32U8Allocator>) {
        __split_buffer::<TupleI32I32U8Allocator>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<TupleI32I32U8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleI32I32U8>) {
        __split_buffer::<TupleI32I32U8>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<tuple_1_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple_1_2>) { __split_buffer::<tuple_1_2>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<TupleArray<array<i32, 4>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleArray<array<i32, 4>>>) {
        __split_buffer::<TupleArray<array<i32, 4>>>::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferCopyableAnyList {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferCopyableAnyList) { SplitBufferCopyableAnyList::destroy_2::<()>(&*this) }
}

impl rt::Destroy for SplitBufferI32List {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferI32List) { SplitBufferI32List::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<TupleU8ListTupleU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleU8ListTupleU8>) {
        __split_buffer::<TupleU8ListTupleU8>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for SplitBufferString {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferString) { SplitBufferString::destroy_2::<()>(&*this) }
}

impl rt::Destroy for SplitBufferElementOfImplCorpusTypeTupleVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferElementOfImplCorpusTypeTupleVariant) {
        SplitBufferElementOfImplCorpusTypeTupleVariant::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<TupleVariant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleVariant>) {
        __split_buffer::<TupleVariant>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for SplitBufferVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferVariant) { SplitBufferVariant::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<TupleU8ListU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleU8ListU8>) {
        __split_buffer::<TupleU8ListU8>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for SplitBufferTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferTuple) { SplitBufferTuple::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<TupleStringBasicStringCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleStringBasicStringCopyableAny>) {
        __split_buffer::<TupleStringBasicStringCopyableAny>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<TupleStringBasicStringString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleStringBasicStringString>) {
        __split_buffer::<TupleStringBasicStringString>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<TupleStringBasicStringI8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleStringBasicStringI8>) {
        __split_buffer::<TupleStringBasicStringI8>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<TupleCopyableAnyTupleCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleCopyableAnyTupleCopyableAny>) {
        __split_buffer::<TupleCopyableAnyTupleCopyableAny>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<TupleTuple<TupleCopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleTuple<TupleCopyableAny>>) {
        __split_buffer::<TupleTuple<TupleCopyableAny>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<TupleTuple<tuple_1_3>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleTuple<tuple_1_3>>) {
        __split_buffer::<TupleTuple<tuple_1_3>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<TupleU8Tuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleU8Tuple>) {
        __split_buffer::<TupleU8Tuple>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeTuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeTuple>) {
        __split_buffer::<TupleElementOfImplCorpusTypeTuple>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<TupleI8Variant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleI8Variant>) { __split_buffer::<TupleI8Variant>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>) {
        __split_buffer::<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeVariant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeVariant>) {
        __split_buffer::<TupleElementOfImplCorpusTypeVariant>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeVariantList> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeVariantList>) {
        __split_buffer::<TupleElementOfImplCorpusTypeVariantList>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeVariantVariant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeVariantVariant>) {
        __split_buffer::<TupleElementOfImplCorpusTypeVariantVariant>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<TupleFlagVariant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleFlagVariant>) {
        __split_buffer::<TupleFlagVariant>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<TupleI32VectorI32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleI32VectorI32>) {
        __split_buffer::<TupleI32VectorI32>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<TupleU8ElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleU8ElementOfImplCorpusType>) {
        __split_buffer::<TupleU8ElementOfImplCorpusType>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<tuple_1_4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple_1_4>) { __split_buffer::<tuple_1_4>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>) {
        __split_buffer::<unique_ptr<CustomSpaceBase, default_delete<CustomSpaceBase>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for SplitBufferU8Array {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferU8Array) { SplitBufferU8Array::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<unique_ptr<u32, default_delete<u32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<u32, default_delete<u32>>>) {
        __split_buffer::<unique_ptr<u32, default_delete<u32>>>::destroy_5(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<DeserializeThread, default_delete<DeserializeThread>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<DeserializeThread, default_delete<DeserializeThread>>>) {
        __split_buffer::<unique_ptr<DeserializeThread, default_delete<DeserializeThread>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<MergeThread, default_delete<MergeThread>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<MergeThread, default_delete<MergeThread>>>) {
        __split_buffer::<unique_ptr<MergeThread, default_delete<MergeThread>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<CachedData, default_delete<CachedData>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<CachedData, default_delete<CachedData>>>) {
        __split_buffer::<unique_ptr<CachedData, default_delete<CachedData>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>>,
    ) {
        __split_buffer::<unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>>::destroy_2::<()>(
            &*this,
        )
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
        >(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<IdentityMapOnClientThread, default_delete<IdentityMapOnClientThread>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<IdentityMapOnClientThread, default_delete<IdentityMapOnClientThread>>>,
    ) {
        __split_buffer::<unique_ptr<IdentityMapOnClientThread, default_delete<IdentityMapOnClientThread>>>::destroy_2::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<InfiniteLooperThread, default_delete<InfiniteLooperThread>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<InfiniteLooperThread, default_delete<InfiniteLooperThread>>>,
    ) {
        __split_buffer::<unique_ptr<InfiniteLooperThread, default_delete<InfiniteLooperThread>>>::destroy_2::<()>(
            &*this,
        )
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
        >::destroy_2::<()>(&*this)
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
        __split_buffer::<unique_ptr<SharedFixedArrayAllocationThread, default_delete<SharedFixedArrayAllocationThread>>>::destroy_2::<()>(&*this)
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
        >::destroy_2::<()>(&*this)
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
        __split_buffer::<unique_ptr<SharedMapSpaceAllocationThread, default_delete<SharedMapSpaceAllocationThread>>>::destroy_2::<()>(&*this)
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
        __split_buffer::<unique_ptr<SharedOldSpaceAllocationThread, default_delete<SharedOldSpaceAllocationThread>>>::destroy_2::<()>(&*this)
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
        >::destroy_2::<()>(&*this)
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
        >::destroy_2::<()>(&*this)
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
        >::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<IsolateAllocatingThread, default_delete<IsolateAllocatingThread>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<unique_ptr<IsolateAllocatingThread, default_delete<IsolateAllocatingThread>>>,
    ) {
        __split_buffer::<unique_ptr<IsolateAllocatingThread, default_delete<IsolateAllocatingThread>>>::destroy_2::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<PostingThread, default_delete<PostingThread>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<PostingThread, default_delete<PostingThread>>>) {
        __split_buffer::<unique_ptr<PostingThread, default_delete<PostingThread>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for SplitBufferI8Variant {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferI8Variant) { SplitBufferI8Variant::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<VariantCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariantCopyableAny>) {
        __split_buffer::<VariantCopyableAny>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<variant<TraitsString, CopyConstructorStringTuple>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<variant<TraitsString, CopyConstructorStringTuple>>) {
        __split_buffer::<variant<TraitsString, CopyConstructorStringTuple>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>,
    ) {
        __split_buffer::<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>::destroy(
            &*this,
        )
    }
}

impl rt::Destroy for SplitBufferElementOfImplCorpusTypeVariantI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferElementOfImplCorpusTypeVariantI32) {
        SplitBufferElementOfImplCorpusTypeVariantI32::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<VariantI8TupleU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariantI8TupleU8>) {
        __split_buffer::<VariantI8TupleU8>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<VariantI8TupleU16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariantI8TupleU16>) {
        __split_buffer::<VariantI8TupleU16>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for SplitBufferElementOfImplCorpusTypeVariantU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferElementOfImplCorpusTypeVariantU32) {
        SplitBufferElementOfImplCorpusTypeVariantU32::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<variant_2<8, CopyAssignmentElementOfImplCorpusType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<variant_2<8, CopyAssignmentElementOfImplCorpusType>>) {
        __split_buffer::<variant_2<8, CopyAssignmentElementOfImplCorpusType>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<VariantElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariantElementOfImplCorpusType>) {
        __split_buffer::<VariantElementOfImplCorpusType>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<VariantVariant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariantVariant>) {
        __split_buffer::<VariantVariant>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>) {
        __split_buffer::<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferFlag) { SplitBufferFlag::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>) {
        __split_buffer::<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<vector<u16, allocator<u16>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<vector<u16, allocator<u16>>>) {
        __split_buffer::<vector<u16, allocator<u16>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Matcher<Ptr<i32>, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Matcher<Ptr<i32>, i32>>) {
        __split_buffer::<Matcher<Ptr<i32>, i32>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<MatcherUseCounterFeature> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MatcherUseCounterFeature>) {
        __split_buffer::<MatcherUseCounterFeature>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<MatcherString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MatcherString>) {
        __split_buffer::<MatcherString>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Matcher<Ptr<u8>, u8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Matcher<Ptr<u8>, u8>>) {
        __split_buffer::<Matcher<Ptr<u8>, u8>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Matcher<Ptr<u32>, u32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Matcher<Ptr<u32>, u32>>) {
        __split_buffer::<Matcher<Ptr<u32>, u32>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Matcher<Ptr<u16>, u16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Matcher<Ptr<u16>, u16>>) {
        __split_buffer::<Matcher<Ptr<u16>, u16>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Matcher<Ptr<TryAbortResult>, TryAbortResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Matcher<Ptr<TryAbortResult>, TryAbortResult>>) {
        __split_buffer::<Matcher<Ptr<TryAbortResult>, TryAbortResult>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>>) {
        __split_buffer::<Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Matcher<Ptr<Node>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Matcher<Ptr<Node>>>) {
        __split_buffer::<Matcher<Ptr<Node>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>) {
        __split_buffer::<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<RandomNumberGeneratorTest, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfo<RandomNumberGeneratorTest, i32>>) {
        __split_buffer::<InstantiationInfo<RandomNumberGeneratorTest, i32>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<InstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>>,
    ) {
        __split_buffer::<InstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>>::destroy_2::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>>) {
        __split_buffer::<InstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>) {
        __split_buffer::<InstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<SlotConstraintTest, TupleParameterType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfo<SlotConstraintTest, TupleParameterType>>) {
        __split_buffer::<InstantiationInfo<SlotConstraintTest, TupleParameterType>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<CommonSharedOperatorTest, SharedOperator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfo<CommonSharedOperatorTest, SharedOperator>>) {
        __split_buffer::<InstantiationInfo<CommonSharedOperatorTest, SharedOperator>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<InstantiationInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>>,
    ) {
        __split_buffer::<InstantiationInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>>::destroy_2::<()>(
            &*this,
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
        >(&*this)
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
        __split_buffer::<InstantiationInfo<MachineStoreOperatorTest, TupleMachineRepresentationMachineRepresentation>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<InstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>>,
    ) {
        __split_buffer::<InstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<SimplifiedPureOperatorTest, PureOperator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfo<SimplifiedPureOperatorTest, PureOperator>>) {
        __split_buffer::<InstantiationInfo<SimplifiedPureOperatorTest, PureOperator>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>) {
        __split_buffer::<InstantiationInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<InstantiationInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>>,
    ) {
        __split_buffer::<InstantiationInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>>::destroy_2::<()>(
            &*this,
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
        __split_buffer::<InstantiationInfo<TurboshaftInstructionSelectorTestWithParam<MachineType>, MachineType>>::destroy_2::<()>(&*this)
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
        __split_buffer::<InstantiationInfo<TurboshaftInstructionSelectorChangeUint32ToUint64Test, BinaryOperation>>::destroy_2::<()>(&*this)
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
        __split_buffer::<InstantiationInfo<TurboshaftInstructionSelectorChangeInt32ToInt64Test, LoadWithToInt64Extension>>::destroy_2::<()>(&*this)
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
        __split_buffer::<InstantiationInfo<TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, MachInst2>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>>,
    ) {
        __split_buffer::<InstantiationInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>>::destroy_2::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>>,
    ) {
        __split_buffer::<InstantiationInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>>::destroy_2::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<InstantiationInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>>,
    ) {
        __split_buffer::<InstantiationInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>>::destroy_2::<()>(
            &*this,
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
        __split_buffer::<InstantiationInfo<TurboshaftInstructionSelectorBranchIfOverflowTest, OverflowBinopOp>>::destroy_2::<()>(&*this)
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
        >::destroy_2::<()>(&*this)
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
        __split_buffer::<InstantiationInfo<TurboshaftInstructionSelectorSIMDSwizzleConstantTest, SwizzleConstants>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<BytecodeGeneratorTest, path>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfo<BytecodeGeneratorTest, path>>) {
        __split_buffer::<InstantiationInfo<BytecodeGeneratorTest, path>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<SourcePositionTest, TupleI32TestCaseData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfo<SourcePositionTest, TupleI32TestCaseData>>) {
        __split_buffer::<InstantiationInfo<SourcePositionTest, TupleI32TestCaseData>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfoFunctionBodyDecoderTestAtomicInvalid> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfoFunctionBodyDecoderTestAtomicInvalid>) {
        __split_buffer::<InstantiationInfoFunctionBodyDecoderTestAtomicInvalid>::destroy_2::<()>(&*this)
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
        >::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfoFunctionBodyDecoderTestAtomicRMWInvalid> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfoFunctionBodyDecoderTestAtomicRMWInvalid>) {
        __split_buffer::<InstantiationInfoFunctionBodyDecoderTestAtomicRMWInvalid>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<InstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>>,
    ) {
        __split_buffer::<InstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>>::destroy_2::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>>) {
        __split_buffer::<InstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>>::destroy_2::<()>(&*this)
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
        __split_buffer::<InstantiationInfo<ParameterizedMemoryProtectionTestWithSignalHandling, TupleBoolBool>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<TrapHandlerTest, TrapHandlerStyle>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfo<TrapHandlerTest, TrapHandlerStyle>>) {
        __split_buffer::<InstantiationInfo<TrapHandlerTest, TrapHandlerStyle>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<InstantiationInfo<WasmUseCounterTest, CompileType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstantiationInfo<WasmUseCounterTest, CompileType>>) {
        __split_buffer::<InstantiationInfo<WasmUseCounterTest, CompileType>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<ParameterizedTestSuiteInfoBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<ParameterizedTestSuiteInfoBase>>) {
        __split_buffer::<Ptr<ParameterizedTestSuiteInfoBase>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DriverActionSpec> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DriverActionSpec>) {
        __split_buffer::<DriverActionSpec>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<EdgeSpec> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EdgeSpec>) { __split_buffer::<EdgeSpec>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<SourceModuleSpec> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SourceModuleSpec>) {
        __split_buffer::<SourceModuleSpec>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<StmtSpec> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<StmtSpec>) { __split_buffer::<StmtSpec>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<SyntheticModuleKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SyntheticModuleKind>) {
        __split_buffer::<SyntheticModuleKind>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Global<Module>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Global<Module>>) {
        __split_buffer::<Global<Module>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<Isolate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Isolate>>) { __split_buffer::<Ptr<Isolate>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Local<String>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Local<String>>) { __split_buffer::<Local<String>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<TracedReference<Object>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TracedReference<Object>>) {
        __split_buffer::<TracedReference<Object>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Location> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Location>) { __split_buffer::<Location>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<ScopeIteratorScopeType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ScopeIteratorScopeType>) {
        __split_buffer::<ScopeIteratorScopeType>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<ObjectRequest> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ObjectRequest>) { __split_buffer::<ObjectRequest>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<SnapshotScopeId> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SnapshotScopeId>) { __split_buffer::<SnapshotScopeId>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<SnapshotSourceScopeData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SnapshotSourceScopeData>) {
        __split_buffer::<SnapshotSourceScopeData>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<TracedReferenceWrapper>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<TracedReferenceWrapper>>) {
        __split_buffer::<Ptr<TracedReferenceWrapper>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<VariableDefinition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariableDefinition>) {
        __split_buffer::<VariableDefinition>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<CollectorChunk<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<CollectorChunk<i32>>) {
        __split_buffer::<CollectorChunk<i32>>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<HeapNumber>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<HeapNumber>>) {
        __split_buffer::<DirectHandleUnchecked<HeapNumber>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DirectHandleUnchecked<JSObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DirectHandleUnchecked<JSObject>>) {
        __split_buffer::<DirectHandleUnchecked<JSObject>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<FeedbackSlot> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<FeedbackSlot>) { __split_buffer::<FeedbackSlot>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Handle_2<FixedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle_2<FixedArray>>) {
        __split_buffer::<Handle_2<FixedArray>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Handle_2<HeapNumber>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle_2<HeapNumber>>) {
        __split_buffer::<Handle_2<HeapNumber>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Handle_2<JSArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle_2<JSArray>>) {
        __split_buffer::<Handle_2<JSArray>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Handle_2<Map>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle_2<Map>>) { __split_buffer::<Handle_2<Map>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Handle_2<crate::src::objects::string::String>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle_2<crate::src::objects::string::String>>) {
        __split_buffer::<Handle_2<crate::src::objects::string::String>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Handle_2<WasmExportedFunction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle_2<WasmExportedFunction>>) {
        __split_buffer::<Handle_2<WasmExportedFunction>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<ParkedThread>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<ParkedThread>>) {
        __split_buffer::<Ptr<ParkedThread>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<PositionTableEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PositionTableEntry>) {
        __split_buffer::<PositionTableEntry>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<PropertyDetails> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PropertyDetails>) { __split_buffer::<PropertyDetails>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Register> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Register>) { __split_buffer::<Register>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<RunningThread>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<RunningThread>>) {
        __split_buffer::<Ptr<RunningThread>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<Segment>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Segment>>) { __split_buffer::<Ptr<Segment>>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<SegmentedTableBaseSegmentBase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SegmentedTableBaseSegmentBase>) {
        __split_buffer::<SegmentedTableBaseSegmentBase>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Tagged<FixedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Tagged<FixedArray>>) {
        __split_buffer::<Tagged<FixedArray>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<TokenValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TokenValue>) { __split_buffer::<TokenValue>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<WasmCodePointer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmCodePointer>) { __split_buffer::<WasmCodePointer>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<XMMRegister> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<XMMRegister>) { __split_buffer::<XMMRegister>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<AllocatedOperand> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<AllocatedOperand>) {
        __split_buffer::<AllocatedOperand>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<ConstantOperand> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ConstantOperand>) { __split_buffer::<ConstantOperand>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<FeedbackSource> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<FeedbackSource>) { __split_buffer::<FeedbackSource>::destroy(&*this) }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<Ptr<FrameStateDescriptor>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<Ptr<FrameStateDescriptor>>>) {
        SplitBufferAllocator::<Ptr<Ptr<FrameStateDescriptor>>>::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<Ptr<Instruction>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<Ptr<Instruction>>>) {
        SplitBufferAllocator::<Ptr<Ptr<Instruction>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<InstructionOperand> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<InstructionOperand>) {
        __split_buffer::<InstructionOperand>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<BlockCompletion> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BlockCompletion>) { __split_buffer::<BlockCompletion>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<LoopData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<LoopData>) { __split_buffer::<LoopData>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<PersistentMapI32<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PersistentMapI32<i32>>) {
        __split_buffer::<PersistentMapI32<i32>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Type> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Type>) { __split_buffer::<Type>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<graph::Block>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<graph::Block>>) {
        __split_buffer::<Ptr<graph::Block>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<RegisterTransfer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<RegisterTransfer>) {
        __split_buffer::<RegisterTransfer>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<GoldenCase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<GoldenCase>) { __split_buffer::<GoldenCase>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<IteratorStackEntry<i32, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<IteratorStackEntry<i32, i32>>) {
        __split_buffer::<IteratorStackEntry<i32, i32>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<regexp_nodes::Node>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<regexp_nodes::Node>>) {
        __split_buffer::<Ptr<regexp_nodes::Node>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<InternalFieldData>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<InternalFieldData>>) {
        __split_buffer::<Ptr<InternalFieldData>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<OneByteResource>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<OneByteResource>>) {
        __split_buffer::<Ptr<OneByteResource>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<TwoByteResource>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<TwoByteResource>>) {
        __split_buffer::<Ptr<TwoByteResource>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<DebugSideTableEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DebugSideTableEntry>) {
        __split_buffer::<DebugSideTableEntry>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<FuzzBinopOp> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<FuzzBinopOp>) { __split_buffer::<FuzzBinopOp>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<FieldType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<FieldType>) { __split_buffer::<FieldType>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<type_canonicalization_fuzztest::Module> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<type_canonicalization_fuzztest::Module>) {
        __split_buffer::<type_canonicalization_fuzztest::Module>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<RecursionGroup> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<RecursionGroup>) {
        __split_buffer::<RecursionGroup>::destroy_2::<()>(&*this)
    }
}

impl rt::Destroy for __split_buffer<SubType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SubType>) { __split_buffer::<SubType>::destroy_2::<()>(&*this) }
}

impl rt::Destroy for __split_buffer<ValType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ValType>) { __split_buffer::<ValType>::destroy(&*this) }
}

impl rt::Destroy for __split_buffer<WasmModuleCompiled> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmModuleCompiled>) {
        __split_buffer::<WasmModuleCompiled>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<WasmModuleDecoded> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmModuleDecoded>) {
        __split_buffer::<WasmModuleDecoded>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<WasmModuleInstantiated> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<WasmModuleInstantiated>) {
        __split_buffer::<WasmModuleInstantiated>::destroy(&*this)
    }
}

impl __split_buffer_2<i32, ZoneIntAllocator> {
    #[inline]
    pub unsafe fn destroy_i32(&self) {
        self.clear();
        if !self.__front_cap().is_null() {}
    }
}

impl __split_buffer<Value> {
    #[inline]
    pub unsafe fn emplace_back_value(&self, __args: Ptr<Value>) {
        let mut end = self.end();
        if self.__back_spare() == 0 {
            if self.__front_spare() > 0 {
                let mut d = self.__front_spare() as isize;
                d = d.wrapping_add(1) / 2;
                end = move_ptr::<Value>(self.begin(), end, self.begin().offset(d.wrapping_neg()));
                self.__set_valid_range(self.begin().offset(d.wrapping_neg()), end);
            } else {
                let c: usize = 2usize.wrapping_mul(self.capacity()).max(1);
                rt::scoped!(Self, t = Self::new(c, c / 4, *self.__get_allocator()));
                t.__construct_at_end_ptr_move_iterator(move_iterator::new(self.begin()), move_iterator::new(end));
                __split_buffer_size_layout::<__split_buffer<Value>, Value>::__swap_without_allocator(self, t.base.p());
            }
        }
        allocator_traits::<allocator<Value>>::construct_with_arg_2::<_, Value, _, _>(
            *self.__get_allocator(),
            end,
            __args,
        );
        end = end.add(1);
        self.__set_sentinel(end);
    }
}

impl __split_buffer<ValType> {
    #[inline]
    pub unsafe fn emplace_back_val_type(&self, __args: Ptr<ValType>) {
        let mut end = self.end();
        if self.__back_spare() == 0 {
            if self.__front_spare() > 0 {
                let mut d = self.__front_spare() as isize;
                d = d.wrapping_add(1) / 2;
                end = move_(self.begin(), end, self.begin().offset(d.wrapping_neg()));
                self.__set_valid_range(self.begin().offset(d.wrapping_neg()), end);
            } else {
                let c: usize = 2usize.wrapping_mul(self.capacity()).max(1);
                rt::scoped!(Self, t = Self::new(c, c / 4, *self.__get_allocator()));
                t.__construct_at_end_ptr(move_iterator::new(self.begin()), move_iterator::new(end));
                __split_buffer_size_layout::<__split_buffer<ValType>, ValType>::__swap_without_allocator(
                    self,
                    t.base.p(),
                );
            }
        }
        allocator_traits::<allocator<ValType>>::construct_with_arg::<_, ValType, _, _, 0, 0, false>(
            *self.__get_allocator(),
            end,
            __args,
        );
        end = end.add(1);
        self.__set_sentinel(end);
    }
}
