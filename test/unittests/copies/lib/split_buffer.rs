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
use crate::include::cppgc::member::BasicMemberGCedConstUntracedMemberTag;
use crate::include::cppgc::persistent::BasicPersistent240;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_metrics::{WasmModuleCompiled, WasmModuleDecoded, WasmModuleInstantiated};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::String;
use crate::include::v8_script::Module;
use crate::include::v8_traced_handle::TracedReference;
use crate::lib::algorithm;
use crate::lib::absl::strings::internal::str_split_internal::raw_view;
use crate::lib::algorithm::move_ptr_3;
use crate::lib::iterator::{__wrap_iter, distance, move_iterator};
use crate::lib::json::value::Value;
use crate::lib::list::{
    ListCopyableAny, ListElementOfImplCorpusTypeAllocator,
    ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType, ListElementOfImplCorpusTypeTupleAllocatorU8,
    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator, ListI32Allocator, ListI8TupleAllocator,
    ListI8VariantTupleAllocator, ListString, ListU8TupleAllocator, ListU8TupleListTupleAllocator, ListVariant,
};
use crate::lib::map::MapI32I32PairAllocator;
use crate::lib::memory::{
    AllocatorElementOfImplCorpusTypeTupleCopyableAny, AllocatorStringViewBasicStringView,
    AllocatorTraitsTupleVariantTupleVariantTupleListTuple, AllocatorTraitsU8TupleListTupleListTupleTuple,
    AllocatorTuple, SharedPtrTestInfo, SharedPtrTestInfo_10, SharedPtrTestInfo_11, SharedPtrTestInfo_12,
    SharedPtrTestInfo_13, SharedPtrTestInfo_14, SharedPtrTestInfo_15, SharedPtrTestInfo_16, SharedPtrTestInfo_17,
    SharedPtrTestInfo_2, SharedPtrTestInfo_3, SharedPtrTestInfo_4, SharedPtrTestInfo_5, SharedPtrTestInfo_6,
    SharedPtrTestInfo_7, SharedPtrTestInfo_8, SharedPtrTestInfo_9, UniquePtrCachedData,
    UniquePtrConcurrentAllocationThread, UniquePtrConsumeCodeCacheTask, UniquePtrCustomSpaceBase,
    UniquePtrDeserializeThread, UniquePtrIdentityMapOnClientThread, UniquePtrInfiniteLooperThread,
    UniquePtrIsolateAllocatingThread, UniquePtrLargeObjectConcurrentAllocationThread, UniquePtrMergeThread,
    UniquePtrSharedFixedArrayAllocationThread, UniquePtrSharedLargeOldSpaceAllocationThread,
    UniquePtrSharedMapSpaceAllocationThread, UniquePtrSharedOldSpaceAllocationThread,
    UniquePtrSharedTrustedLargeObjectSpaceAllocationThread, UniquePtrSharedTrustedSpaceAllocationThread,
    UniquePtrTrustedToSharedTrustedPointerOnClient, UniquePtrU32U32DefaultDelete, UniquePtrU8ArrayU8,
    __allocate_at_least_ref, __uninitialized_allocator_relocate_allocator, allocator, allocator_traits, shared_ptr,
};
use crate::lib::span::span;
use crate::lib::split_buffer::{
    SplitBufferASTNode, SplitBufferBasicBlock,
    SplitBufferConstructTransactionBoolSnapshotTableEntryPtrRecyclingZoneAllocator,
    SplitBufferConstructTransactionBoolWalkStatePtrAllocator, SplitBufferConstructTransactionCopyableAny,
    SplitBufferConstructTransactionDFAState, SplitBufferConstructTransactionDriverActionSpec,
    SplitBufferConstructTransactionEdgeSpec, SplitBufferConstructTransactionFieldType,
    SplitBufferConstructTransactionFixedArray, SplitBufferConstructTransactionFrag,
    SplitBufferConstructTransactionFrameStateDescriptor, SplitBufferConstructTransactionFuzzBinopOp,
    SplitBufferConstructTransactionFuzzTest, SplitBufferConstructTransactionFuzzTestFuzzerImplInput,
    SplitBufferConstructTransactionI16, SplitBufferConstructTransactionI32SnapshotTableEntryPtrRecyclingZoneAllocator,
    SplitBufferConstructTransactionI32SnapshotTableEntryPtrRecyclingZoneAllocator_2,
    SplitBufferConstructTransactionI32VectorDictionaryEntryAllocator,
    SplitBufferConstructTransactionI32WalkStatePtrAllocator, SplitBufferConstructTransactionI8PtrAllocator,
    SplitBufferConstructTransactionInstructionPtrPtrAllocator, SplitBufferConstructTransactionModule,
    SplitBufferConstructTransactionNFAThread, SplitBufferConstructTransactionPositionTableEntry,
    SplitBufferConstructTransactionPrefilter, SplitBufferConstructTransactionPrefilterInfo,
    SplitBufferConstructTransactionPrefilterTreeEntry, SplitBufferConstructTransactionRecursionGroup,
    SplitBufferConstructTransactionRegexpDFAEdge, SplitBufferConstructTransactionRegexpDFAState,
    SplitBufferConstructTransactionRegexpPtrAllocator, SplitBufferConstructTransactionRegexpPtrWalkStatePtrAllocator,
    SplitBufferConstructTransactionSnapshotData, SplitBufferConstructTransactionSnapshotData_4,
    SplitBufferConstructTransactionSnapshotData_5, SplitBufferConstructTransactionSourceModuleSpec,
    SplitBufferConstructTransactionStmtSpec, SplitBufferConstructTransactionStringDictionaryEntryAllocator,
    SplitBufferConstructTransactionStringView, SplitBufferConstructTransactionSubType,
    SplitBufferConstructTransactionSyntheticModuleKind,
    SplitBufferConstructTransactionU16VectorDictionaryEntryAllocator,
    SplitBufferConstructTransactionU8VectorDictionaryEntryAllocator, SplitBufferConstructTransactionValType,
    SplitBufferConstructTransactionValueAllocator, SplitBufferCopyableAnyTupleAllocator,
    SplitBufferCopyableAnyTupleTupleAllocator, SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny,
    SplitBufferElementOfImplCorpusTypeTupleAllocatorU8, SplitBufferElementOfImplCorpusTypeTupleTupleAllocator,
    SplitBufferElementOfImplCorpusTypeTupleVariantTupleListTupleAllocator,
    SplitBufferElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator, SplitBufferEphemeronKey, SplitBufferF64,
    SplitBufferFn, SplitBufferGCedBasicCrossThreadPersistentAllocatorStrongCrossThreadPersistentPolicy,
    SplitBufferGCedBasicCrossThreadPersistentAllocatorWeakCrossThreadPersistentPolicy,
    SplitBufferGCedBasicPersistentAllocatorStrongPersistentPolicy,
    SplitBufferGCedBasicPersistentAllocatorWeakPersistentPolicy, SplitBufferHeapObjectHeader,
    SplitBufferI32ArrayAllocator, SplitBufferI32ListTupleAllocator, SplitBufferI32MatcherAllocator,
    SplitBufferI32RecyclingZoneAllocator, SplitBufferI32VectorTupleAllocator, SplitBufferInstantiationInfo,
    SplitBufferInstantiationInfo_10, SplitBufferInstantiationInfo_11, SplitBufferInstantiationInfo_12,
    SplitBufferInstantiationInfo_13, SplitBufferInstantiationInfo_14, SplitBufferInstantiationInfo_15,
    SplitBufferInstantiationInfo_16, SplitBufferInstantiationInfo_17, SplitBufferInstantiationInfo_2,
    SplitBufferInstantiationInfo_3, SplitBufferInstantiationInfo_4, SplitBufferInstantiationInfo_5,
    SplitBufferInstantiationInfo_6, SplitBufferInstantiationInfo_7, SplitBufferInstantiationInfo_8,
    SplitBufferInstantiationInfo_9, SplitBufferList, SplitBufferLocationOperand, SplitBufferNode,
    SplitBufferPointerLayoutBool, SplitBufferPointerLayoutI32SnapshotTableEntryPtrRecyclingZoneAllocator,
    SplitBufferPointerLayoutPtrRecyclingZoneAllocator, SplitBufferPointerLayoutSnapshotData,
    SplitBufferPointerLayoutSnapshotData_2, SplitBufferPtrAllocator, SplitBufferSizeLayoutCopyableAnyAllocator,
    SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny, SplitBufferSizeLayoutDriverActionSpec,
    SplitBufferSizeLayoutEdgeSpec, SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny,
    SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType,
    SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny,
    SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny, SplitBufferSizeLayoutFieldType,
    SplitBufferSizeLayoutFixedArrayHandleAllocator, SplitBufferSizeLayoutFuzzBinopOp, SplitBufferSizeLayoutI16,
    SplitBufferSizeLayoutI32MapAllocator, SplitBufferSizeLayoutI32TupleAllocatorI32,
    SplitBufferSizeLayoutI32TupleAllocatorU8, SplitBufferSizeLayoutI32VectorDictionaryEntryAllocator,
    SplitBufferSizeLayoutI8PtrAllocator, SplitBufferSizeLayoutList, SplitBufferSizeLayoutModuleAllocator,
    SplitBufferSizeLayoutPositionTableEntry, SplitBufferSizeLayoutPrefilter, SplitBufferSizeLayoutPrefilterTreeEntry,
    SplitBufferSizeLayoutRecursionGroup, SplitBufferSizeLayoutRegexp, SplitBufferSizeLayoutRegexpDFAEdgeAllocator,
    SplitBufferSizeLayoutRegexpDFAState, SplitBufferSizeLayoutSourceModuleSpec, SplitBufferSizeLayoutStmtSpec,
    SplitBufferSizeLayoutStringDictionaryEntryAllocator, SplitBufferSizeLayoutStringMatcherAllocator,
    SplitBufferSizeLayoutStringViewAllocator, SplitBufferSizeLayoutSubTypeAllocator,
    SplitBufferSizeLayoutSyntheticModuleKind, SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator,
    SplitBufferSizeLayoutU16VectorDictionaryEntryAllocator, SplitBufferSizeLayoutU8SpanPairAllocatorTestObject,
    SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator, SplitBufferSizeLayoutU8VectorDictionaryEntryAllocator,
    SplitBufferSizeLayoutValType, SplitBufferSizeLayoutValueAllocator,
    SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator,
    SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator, SplitBufferSizeLayoutWasmType,
    SplitBufferSizeLayoutZoneIntAllocator, SplitBufferStackEntry, SplitBufferStringDictionaryEntryAllocator,
    SplitBufferStringTupleAllocator, SplitBufferStringView, SplitBufferTryAbortResult, SplitBufferU16,
    SplitBufferU32MatcherAllocator, SplitBufferU8ArrayAllocator, SplitBufferU8MatcherAllocator,
    SplitBufferU8TupleAllocator, SplitBufferUsizePairAllocatorI32, SplitBufferZoneIntAllocator, __split_buffer,
    __split_buffer_pointer_layout,
};
use crate::lib::string::basic_string;
use crate::lib::tree::TreeNodeI32I32;
use crate::lib::tuple::{
    TupleBoolElementOfImplCorpusType, TupleCopyableAnyASTNode_2, TupleCopyableAnyCopyableAnyCopyableAny_2,
    TupleCopyableAnyCopyableAnyTupleCopyableAny, TupleCopyableAnyCopyableAny_2,
    TupleCopyableAnyElementOfImplCorpusType_2, TupleCopyableAnyStringBasicString, TupleCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAny_2,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
    TupleElementOfImplCorpusTypeListU8,
    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2, TupleElementOfImplCorpusTypeU8U8, TupleI32Array,
    TupleI32I32Tuple, TupleI32U8U8, TupleI32U8U8Allocator, TupleStringBasicStringString, tuple, tuple_2,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{PairFn_3, PairStringBasicStringRegexp, PairU32ConstString, PairU8SpanTestObject, swap_ref};
use crate::lib::variant::{
    VariantCopyableAny, VariantCopyableAnyListTuple, VariantElementOfImplCorpusTypeElementOfImplCorpusType,
    VariantElementOfImplCorpusTypeI8, VariantFlag, VariantI32, VariantI8U16, VariantI8U8,
    VariantTupleListTupleVariantTupleListTuple, VariantTupleVariantTupleVariantTupleListTuple,
    VariantU32ElementOfImplCorpusType,
};
use crate::lib::vector::{VectorI32Allocator, VectorRegexpDFAEdgeAllocator, VectorU16Allocator, VectorWasmType};
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, FrameStateDescriptor, Instruction, InstructionOperand,
};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::persistent_map::PersistentMap_2;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::graph;
use crate::src::compiler::turboshaft::snapshot_table::{SnapshotTableEntryNoKeyData, SnapshotTableSnapshotData};
use crate::src::debug::debug_interface::ScopeIteratorScopeType;
use crate::src::debug::interface_types::Location;
use crate::src::handles::handles::{DirectHandleUnchecked, Handle};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::objects::string;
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
use crate::src::sandbox::segmented_table::SegmentedTableBaseSegmentBase;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::wasm::wasm_objects::WasmExportedFunction;
use crate::src::zone::zone_segment::Segment;
use crate::test_::common::collector::CollectorChunk;
use crate::test_::unittests::compiler::backend::instruction_sequence_unittest::{BlockCompletion, LoopData};
use crate::test_::unittests::copies::lib::algorithm::move_;
use crate::test_::unittests::copies::lib::list::ListTuple;
use crate::test_::unittests::copies::lib::memory::{
    AllocatorDestroyRangeReverseList, __uninitialized_allocator_relocate_copyable_any,
    __uninitialized_allocator_relocate_element_of_impl_corpus_type,
    __uninitialized_allocator_relocate_element_of_impl_corpus_type_2,
    __uninitialized_allocator_relocate_element_of_impl_corpus_type_3,
    __uninitialized_allocator_relocate_element_of_impl_corpus_type_4, __uninitialized_allocator_relocate_i32,
    __uninitialized_allocator_relocate_list, __uninitialized_allocator_relocate_string,
    __uninitialized_allocator_relocate_tuple, __uninitialized_allocator_relocate_u8,
    __uninitialized_allocator_relocate_value,
    __uninitialized_allocator_relocate_variant_tuple_list_tuple_variant_tuple_allocator,
    __uninitialized_allocator_relocate_variant_tuple_variant_tuple_list_tuple_allocator,
};
use crate::test_::unittests::copies::lib::variant::{
    VariantElementOfImplCorpusTypeTupleTuple, VariantElementOfImplCorpusTypeVariantTuple,
};
use crate::test_::unittests::heap::cppgc::allocation_unittest::TestAllocationSamplerAllocation;
use crate::test_::unittests::heap::cppgc::free_list_unittest::Block;
use crate::test_::unittests::heap::global_handles_unittest::TracedReferenceWrapper;
use crate::test_::unittests::heap::inner_pointer_resolution_unittest::ObjectRequest;
use crate::test_::unittests::heap::safepoint_unittest::{ParkedThread, RunningThread};
use crate::test_::unittests::interpreter::bytecode_generator_unittest::GoldenCase;
use crate::test_::unittests::interpreter::bytecode_register_optimizer_unittest::RegisterTransfer;
use crate::test_::unittests::parser::scanner_streams_unittest::ChunkSourceChunk;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{
    SnapshotScopeId, SnapshotSourceScopeData, VariableDefinition,
};
use crate::test_::unittests::snapshot::serialize_unittest::InternalFieldData;
use crate::test_::unittests::strings::shared_strings_unittest::{OneByteResource, TwoByteResource};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest;
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzBinopOp;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, RecursionGroup, SubType, ValType};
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
    ParameterizedTestSuiteInfoBase, ParameterizedTestSuiteInfoInstantiationInfoLoopUnrollingAnalyzerPartialUnrollTest,
    ParameterizedTestSuiteInfoInstantiationInfoLoopUnrollingAnalyzerSmallLoopTest,
    ParameterizedTestSuiteInfoInstantiationInfoMachineLoadOperatorTest,
    ParameterizedTestSuiteInfoInstantiationInfoMachineType,
    ParameterizedTestSuiteInfoInstantiationInfoParameterizedMemoryProtectionTestWithSignalHandling,
    ParameterizedTestSuiteInfoInstantiationInfoSlotConstraintTest,
    ParameterizedTestSuiteInfoInstantiationInfoSourcePositionTest,
    ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorAddSub128Test,
    ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorBranchIfOverflowTest,
    ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorChangeInt32ToInt64Test,
    ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorChangeUint32ToUint64Test,
    ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
    ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorMemoryAccessTest,
    ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorSIMDArchShuffleTest,
    ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
    ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorSIMDSwizzleConstantTest,
    ParameterizedTestSuiteInfoTestInfoLoopUnrollingAnalyzerPartialUnrollTest,
    ParameterizedTestSuiteInfoTestInfoLoopUnrollingAnalyzerSmallLoopTest,
    ParameterizedTestSuiteInfoTestInfoMachineLoadOperatorTest, ParameterizedTestSuiteInfoTestInfoMachineType,
    ParameterizedTestSuiteInfoTestInfoParameterizedMemoryProtectionTestWithSignalHandling,
    ParameterizedTestSuiteInfoTestInfoSlotConstraintTest, ParameterizedTestSuiteInfoTestInfoSourcePositionTest,
    ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorAddSub128Test,
    ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorBranchIfOverflowTest,
    ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorChangeInt32ToInt64Test,
    ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorChangeUint32ToUint64Test,
    ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
    ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorMemoryAccessTest,
    ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorSIMDArchShuffleTest,
    ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
    ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorSIMDSwizzleConstantTest,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList {
    pub __front_cap: *mut VariantTupleListTupleVariantTupleListTuple,
    pub __begin: *mut VariantTupleListTupleVariantTupleListTuple,
    pub __size: usize,
    pub __cap: usize,
}

impl SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList {
    #[inline]
    pub unsafe fn new(__alloc: allocator<VariantTupleListTupleVariantTupleListTuple>) -> Self {
        Self {
            __front_cap: std::ptr::null_mut::<VariantTupleListTupleVariantTupleListTuple>(),
            __begin: std::ptr::null_mut::<VariantTupleListTupleVariantTupleListTuple>(),
            __size: 0,
            __cap: 0,
        }
    }

    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut VariantTupleListTupleVariantTupleListTuple {
        (*this).__front_cap
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut VariantTupleListTupleVariantTupleListTuple { (*this).__begin }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut VariantTupleListTupleVariantTupleListTuple {
        (*this).__begin.add((*this).__size)
    }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap }

    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator<VariantTupleListTupleVariantTupleListTuple> {
        &raw mut (*this).__front_cap as *mut allocator<VariantTupleListTupleVariantTupleListTuple>
    }

    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut VariantTupleListTupleVariantTupleListTuple) {
        (*this).__front_cap = __new_first;
    }

    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut VariantTupleListTupleVariantTupleListTuple,
        __new_end: *mut VariantTupleListTupleVariantTupleListTuple,
    ) {
        (*this).__begin = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }

    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut VariantTupleListTupleVariantTupleListTuple) {
        (*this).__size = rt::ptr_diff(__new_end, (*this).__begin) as usize;
    }

    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap = __new_capacity; }

    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut VariantTupleListTupleVariantTupleListTuple,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_ref::<*mut VariantTupleListTupleVariantTupleListTuple>(&raw mut (*this).__begin, __begin);
        swap_ref::<usize>(&raw mut (*this).__size, __size);
        swap_ref::<usize>(&raw mut (*this).__cap, __capacity);
    }

    /// Relocates the objects in the range `[__first, __first + __n)` to the front of the buffer, then
    /// swaps `__first`, `__n`, and `__capacity` with `__begin_`, `__size_`, and `__capacity_`,
    /// respectively.
    ///
    /// Precondition: `__front_spare() == __n`.
    /// Exceptions: This function has a strong exception guarantee.
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut VariantTupleListTupleVariantTupleListTuple,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator::<
            VariantTupleListTupleVariantTupleListTuple,
            AllocatorDestroyRangeReverseList,
        >(
            &raw mut (*this).__front_cap as *mut allocator<VariantTupleListTupleVariantTupleListTuple>,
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

impl SplitBufferSizeLayoutI32MapAllocator {
    #[inline]
    pub unsafe fn __relocate_i32(
        this: *mut Self,
        __first: *mut *mut MapI32I32PairAllocator,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_i32(
            &raw mut (*this).__front_cap as *mut allocator<MapI32I32PairAllocator>,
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

impl SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny {
    #[inline]
    pub unsafe fn __relocate_element_of_impl_corpus_type(
        this: *mut Self,
        __first: *mut *mut TupleCopyableAnyElementOfImplCorpusType_2,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_element_of_impl_corpus_type(
            &raw mut (*this).__front_cap as *mut allocator<TupleCopyableAnyElementOfImplCorpusType_2>,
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

impl SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny {
    #[inline]
    pub unsafe fn __relocate_element_of_impl_corpus_type(
        this: *mut Self,
        __first: *mut *mut tuple_2<ElementOfImplCorpusType, CopyableAny>,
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

impl SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType {
    #[inline]
    pub unsafe fn __relocate_element_of_impl_corpus_type(
        this: *mut Self,
        __first: *mut *mut TupleElementOfImplCorpusTypeCopyableAny_2,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_element_of_impl_corpus_type_3(
            &raw mut (*this).__front_cap as *mut allocator<TupleElementOfImplCorpusTypeCopyableAny_2>,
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

impl SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny {
    #[inline]
    pub unsafe fn __relocate_element_of_impl_corpus_type(
        this: *mut Self,
        __first: *mut *mut TupleCopyableAnyTupleCopyableAny,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_element_of_impl_corpus_type_4(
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

impl SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator {
    #[inline]
    pub unsafe fn __relocate_u8(
        this: *mut Self,
        __first: *mut *mut TupleElementOfImplCorpusTypeListU8,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_u8(
            &raw mut (*this).__front_cap as *mut allocator<TupleElementOfImplCorpusTypeListU8>,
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

impl SplitBufferSizeLayoutList {
    #[inline]
    pub unsafe fn __relocate_list(
        this: *mut Self,
        __first: *mut *mut tuple_2<ListVariant, ElementOfImplCorpusType>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_list(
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

impl SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator {
    #[inline]
    pub unsafe fn __relocate_variant_tuple_variant_tuple_list_tuple___split_buffer(
        this: *mut Self,
        __first: *mut *mut tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_variant_tuple_variant_tuple_list_tuple_allocator(
            &raw mut (*this).__front_cap
                as *mut allocator<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>>,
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

impl SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny {
    #[inline]
    pub unsafe fn __relocate_copyable_any(
        this: *mut Self,
        __first: *mut *mut TupleCopyableAnyCopyableAnyTupleCopyableAny,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_copyable_any(
            &raw mut (*this).__front_cap as *mut allocator<TupleCopyableAnyCopyableAnyTupleCopyableAny>,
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

impl SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator {
    #[inline]
    pub unsafe fn __relocate_tuple(
        this: *mut Self,
        __first: *mut *mut tuple<TupleElementOfImplCorpusTypeListU8>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_tuple(
            &raw mut (*this).__front_cap as *mut allocator<tuple<TupleElementOfImplCorpusTypeListU8>>,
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

impl SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator {
    #[inline]
    pub unsafe fn __relocate_variant_tuple_list_tuple_variant_tuple___split_buffer(
        this: *mut Self,
        __first: *mut *mut TupleBoolElementOfImplCorpusType,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_variant_tuple_list_tuple_variant_tuple_allocator(
            &raw mut (*this).__front_cap as *mut allocator<TupleBoolElementOfImplCorpusType>,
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

impl SplitBufferSizeLayoutStringMatcherAllocator {
    #[inline]
    pub unsafe fn __relocate_string_matcher_split_buffer(
        this: *mut Self,
        __first: *mut *mut MatcherString,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_string(
            &raw mut (*this).__front_cap as *mut allocator<MatcherString>,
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

impl SplitBufferSizeLayoutValueAllocator {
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
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SplitBufferTuple {
    pub base: SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList,
}

impl rt::Destroy for SplitBufferConstructTransactionValueAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionValueAllocator) {
        SplitBufferConstructTransactionValueAllocator::destroy::<SplitBufferSizeLayoutValueAllocator>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI8PtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI8PtrAllocator) {
        SplitBufferConstructTransactionI8PtrAllocator::destroy::<SplitBufferSizeLayoutI8PtrAllocator>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionCopyableAny) {
        SplitBufferConstructTransactionCopyableAny::destroy::<SplitBufferSizeLayoutCopyableAnyAllocator>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionStringDictionaryEntryAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionStringDictionaryEntryAllocator) {
        SplitBufferConstructTransactionStringDictionaryEntryAllocator::destroy::<
            SplitBufferSizeLayoutStringDictionaryEntryAllocator,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI32VectorDictionaryEntryAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI32VectorDictionaryEntryAllocator) {
        SplitBufferConstructTransactionI32VectorDictionaryEntryAllocator::destroy::<
            SplitBufferSizeLayoutI32VectorDictionaryEntryAllocator,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionU8VectorDictionaryEntryAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionU8VectorDictionaryEntryAllocator) {
        SplitBufferConstructTransactionU8VectorDictionaryEntryAllocator::destroy::<
            SplitBufferSizeLayoutU8VectorDictionaryEntryAllocator,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionU16VectorDictionaryEntryAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionU16VectorDictionaryEntryAllocator) {
        SplitBufferConstructTransactionU16VectorDictionaryEntryAllocator::destroy::<
            SplitBufferSizeLayoutU16VectorDictionaryEntryAllocator,
        >(this)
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
        SplitBufferConstructTransactionRegexpDFAEdge::destroy::<SplitBufferSizeLayoutRegexpDFAEdgeAllocator>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionRegexpDFAState {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionRegexpDFAState) {
        SplitBufferConstructTransactionRegexpDFAState::destroy::<SplitBufferSizeLayoutRegexpDFAState>(this)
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
        SplitBufferConstructTransactionPrefilter::destroy::<SplitBufferSizeLayoutPrefilter>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionPrefilterTreeEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionPrefilterTreeEntry) {
        SplitBufferConstructTransactionPrefilterTreeEntry::destroy::<SplitBufferSizeLayoutPrefilterTreeEntry>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionRegexpPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionRegexpPtrAllocator) {
        SplitBufferConstructTransactionRegexpPtrAllocator::destroy::<SplitBufferSizeLayoutRegexp>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionBoolWalkStatePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionBoolWalkStatePtrAllocator) {
        SplitBufferConstructTransactionBoolWalkStatePtrAllocator::destroy::<
            __split_buffer_pointer_layout<*mut WalkState<bool>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI32WalkStatePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI32WalkStatePtrAllocator) {
        SplitBufferConstructTransactionI32WalkStatePtrAllocator::destroy::<
            __split_buffer_pointer_layout<*mut WalkState<i32>>,
        >(this)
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

impl rt::Destroy for SplitBufferConstructTransactionRegexpPtrWalkStatePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionRegexpPtrWalkStatePtrAllocator) {
        SplitBufferConstructTransactionRegexpPtrWalkStatePtrAllocator::destroy::<
            __split_buffer_pointer_layout<*mut WalkState<*mut Regexp>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI16) {
        SplitBufferConstructTransactionI16::destroy::<SplitBufferSizeLayoutI16>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionStringView {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionStringView) {
        SplitBufferConstructTransactionStringView::destroy::<SplitBufferSizeLayoutStringViewAllocator>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDriverActionSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDriverActionSpec) {
        SplitBufferConstructTransactionDriverActionSpec::destroy::<SplitBufferSizeLayoutDriverActionSpec>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionEdgeSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionEdgeSpec) {
        SplitBufferConstructTransactionEdgeSpec::destroy::<SplitBufferSizeLayoutEdgeSpec>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSourceModuleSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSourceModuleSpec) {
        SplitBufferConstructTransactionSourceModuleSpec::destroy::<SplitBufferSizeLayoutSourceModuleSpec>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionStmtSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionStmtSpec) {
        SplitBufferConstructTransactionStmtSpec::destroy::<SplitBufferSizeLayoutStmtSpec>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSyntheticModuleKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSyntheticModuleKind) {
        SplitBufferConstructTransactionSyntheticModuleKind::destroy::<SplitBufferSizeLayoutSyntheticModuleKind>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionFixedArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFixedArray) {
        SplitBufferConstructTransactionFixedArray::destroy::<SplitBufferSizeLayoutFixedArrayHandleAllocator>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionPositionTableEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionPositionTableEntry) {
        SplitBufferConstructTransactionPositionTableEntry::destroy::<SplitBufferSizeLayoutPositionTableEntry>(this)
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

impl rt::Destroy for SplitBufferConstructTransactionInstructionPtrPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionInstructionPtrPtrAllocator) {
        SplitBufferConstructTransactionInstructionPtrPtrAllocator::destroy::<
            __split_buffer_pointer_layout<*mut *mut Instruction>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData) {
        SplitBufferConstructTransactionSnapshotData::destroy::<SplitBufferPointerLayoutSnapshotData>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSnapshotData_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSnapshotData_4) {
        SplitBufferConstructTransactionSnapshotData_4::destroy::<SplitBufferPointerLayoutSnapshotData_2>(this)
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

impl rt::Destroy for SplitBufferConstructTransactionBoolSnapshotTableEntryPtrRecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionBoolSnapshotTableEntryPtrRecyclingZoneAllocator) {
        SplitBufferConstructTransactionBoolSnapshotTableEntryPtrRecyclingZoneAllocator::destroy::<
            SplitBufferPointerLayoutBool,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI32SnapshotTableEntryPtrRecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI32SnapshotTableEntryPtrRecyclingZoneAllocator) {
        SplitBufferConstructTransactionI32SnapshotTableEntryPtrRecyclingZoneAllocator::destroy::<
            SplitBufferPointerLayoutI32SnapshotTableEntryPtrRecyclingZoneAllocator,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionI32SnapshotTableEntryPtrRecyclingZoneAllocator_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionI32SnapshotTableEntryPtrRecyclingZoneAllocator_2) {
        SplitBufferConstructTransactionI32SnapshotTableEntryPtrRecyclingZoneAllocator_2::destroy::<
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<i32>>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionFuzzBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFuzzBinopOp) {
        SplitBufferConstructTransactionFuzzBinopOp::destroy::<SplitBufferSizeLayoutFuzzBinopOp>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionFieldType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFieldType) {
        SplitBufferConstructTransactionFieldType::destroy::<SplitBufferSizeLayoutFieldType>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionModule) {
        SplitBufferConstructTransactionModule::destroy::<SplitBufferSizeLayoutModuleAllocator>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionRecursionGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionRecursionGroup) {
        SplitBufferConstructTransactionRecursionGroup::destroy::<SplitBufferSizeLayoutRecursionGroup>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSubType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSubType) {
        SplitBufferConstructTransactionSubType::destroy::<SplitBufferSizeLayoutSubTypeAllocator>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionValType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionValType) {
        SplitBufferConstructTransactionValType::destroy::<SplitBufferSizeLayoutValType>(this)
    }
}

impl __split_buffer<Value> {
    #[inline]
    pub unsafe fn clear_value(this: *mut Self) {
        Self::__destruct_at_end_value(
            this,
            SplitBufferSizeLayoutValueAllocator::begin(this as *mut SplitBufferSizeLayoutValueAllocator),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_value(this: *mut Self, __new_last: *mut Value) {
        Self::__destruct_at_end_with_false_type_value(this, __new_last, rt::zeroed!(integral_constant<bool>));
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
                SplitBufferSizeLayoutValueAllocator::end(this as *mut SplitBufferSizeLayoutValueAllocator),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<Value>>::construct_value_value_move(
                *SplitBufferSizeLayoutValueAllocator::__get_allocator(this as *mut SplitBufferSizeLayoutValueAllocator),
                tx.__pos,
                move_iterator::<*mut Value>::deref(&raw const __first),
            );
            tx.__pos = tx.__pos.add(1);
            move_iterator::<*mut Value>::inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_value(
        this: *mut Self,
        __new_last: *mut Value,
        p2: integral_constant<bool>,
    ) {
        let mut end = SplitBufferSizeLayoutValueAllocator::end(this as *mut SplitBufferSizeLayoutValueAllocator);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<Value>>::destroy_value(
                *SplitBufferSizeLayoutValueAllocator::__get_allocator(this as *mut SplitBufferSizeLayoutValueAllocator),
                end,
            );
        }
        SplitBufferSizeLayoutValueAllocator::__set_sentinel(this as *mut SplitBufferSizeLayoutValueAllocator, end);
    }

    #[inline]
    pub unsafe fn destroy_value(this: *mut Self) {
        Self::clear_value(this);
        if !SplitBufferSizeLayoutValueAllocator::__front_cap(this as *mut SplitBufferSizeLayoutValueAllocator).is_null()
        {
            allocator_traits::<allocator<Value>>::deallocate::<Value>(
                SplitBufferSizeLayoutValueAllocator::__get_allocator(this as *mut SplitBufferSizeLayoutValueAllocator),
                SplitBufferSizeLayoutValueAllocator::__front_cap(this as *mut SplitBufferSizeLayoutValueAllocator),
                SplitBufferSizeLayoutValueAllocator::capacity(this as *const SplitBufferSizeLayoutValueAllocator),
            );
        }
    }

    #[inline]
    pub unsafe fn emplace_back_value(this: *mut Self, __args: *mut Value) {
        let mut end = SplitBufferSizeLayoutValueAllocator::end(this as *mut SplitBufferSizeLayoutValueAllocator);
        if SplitBufferSizeLayoutValueAllocator::__back_spare(this as *const SplitBufferSizeLayoutValueAllocator) == 0 {
            if SplitBufferSizeLayoutValueAllocator::__front_spare(this as *const SplitBufferSizeLayoutValueAllocator)
                > 0
            {
                let mut d = SplitBufferSizeLayoutValueAllocator::__front_spare(
                    this as *const SplitBufferSizeLayoutValueAllocator,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move_(
                    SplitBufferSizeLayoutValueAllocator::begin(this as *mut SplitBufferSizeLayoutValueAllocator),
                    end,
                    SplitBufferSizeLayoutValueAllocator::begin(this as *mut SplitBufferSizeLayoutValueAllocator)
                        .offset(d.wrapping_neg()),
                );
                SplitBufferSizeLayoutValueAllocator::__set_valid_range(
                    this as *mut SplitBufferSizeLayoutValueAllocator,
                    SplitBufferSizeLayoutValueAllocator::begin(this as *mut SplitBufferSizeLayoutValueAllocator)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(SplitBufferSizeLayoutValueAllocator::capacity(
                        this as *const SplitBufferSizeLayoutValueAllocator,
                    ))
                    .max(1);
                rt::object!(
                    t = Self::construct(
                        c,
                        c / 4,
                        *SplitBufferSizeLayoutValueAllocator::__get_allocator(
                            this as *mut SplitBufferSizeLayoutValueAllocator
                        )
                    )
                );
                Self::__construct_at_end_ptr_value(
                    t,
                    move_iterator::<*mut Value>::new(SplitBufferSizeLayoutValueAllocator::begin(
                        this as *mut SplitBufferSizeLayoutValueAllocator,
                    )),
                    move_iterator::<*mut Value>::new(end),
                );
                SplitBufferSizeLayoutValueAllocator::__swap_without_allocator(
                    this as *mut SplitBufferSizeLayoutValueAllocator,
                    t as *mut SplitBufferSizeLayoutValueAllocator,
                );
            }
        }
        allocator_traits::<allocator<Value>>::construct_value_value_move(
            *SplitBufferSizeLayoutValueAllocator::__get_allocator(this as *mut SplitBufferSizeLayoutValueAllocator),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutValueAllocator::__set_sentinel(this as *mut SplitBufferSizeLayoutValueAllocator, end);
    }
}

impl __split_buffer<PairU8SpanTestObject> {
    #[inline]
    pub unsafe fn clear_u8_span_pair(this: *mut Self) {
        Self::__destruct_at_end_u8_span_pair(
            this,
            SplitBufferSizeLayoutU8SpanPairAllocatorTestObject::begin(
                this as *mut SplitBufferSizeLayoutU8SpanPairAllocatorTestObject,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_u8_span_pair(this: *mut Self, __new_last: *mut PairU8SpanTestObject) {
        Self::__destruct_at_end_with_false_type_u8_span_pair(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_u8_span_pair(
        this: *mut Self,
        __new_last: *mut PairU8SpanTestObject,
        p2: integral_constant<bool>,
    ) {
        let mut end = SplitBufferSizeLayoutU8SpanPairAllocatorTestObject::end(
            this as *mut SplitBufferSizeLayoutU8SpanPairAllocatorTestObject,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<PairU8SpanTestObject>>::destroy_pair_3::<span<u8, *const u8>, TestObject>(
                *SplitBufferSizeLayoutU8SpanPairAllocatorTestObject::__get_allocator(
                    this as *mut SplitBufferSizeLayoutU8SpanPairAllocatorTestObject,
                ),
                end,
            );
        }
        SplitBufferSizeLayoutU8SpanPairAllocatorTestObject::__set_sentinel(
            this as *mut SplitBufferSizeLayoutU8SpanPairAllocatorTestObject,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_u8_span_pair(this: *mut Self) {
        Self::clear_u8_span_pair(this);
        if !SplitBufferSizeLayoutU8SpanPairAllocatorTestObject::__front_cap(
            this as *mut SplitBufferSizeLayoutU8SpanPairAllocatorTestObject,
        )
        .is_null()
        {
            allocator_traits::<allocator<PairU8SpanTestObject>>::deallocate::<PairU8SpanTestObject>(
                SplitBufferSizeLayoutU8SpanPairAllocatorTestObject::__get_allocator(
                    this as *mut SplitBufferSizeLayoutU8SpanPairAllocatorTestObject,
                ),
                SplitBufferSizeLayoutU8SpanPairAllocatorTestObject::__front_cap(
                    this as *mut SplitBufferSizeLayoutU8SpanPairAllocatorTestObject,
                ),
                SplitBufferSizeLayoutU8SpanPairAllocatorTestObject::capacity(
                    this as *const SplitBufferSizeLayoutU8SpanPairAllocatorTestObject,
                ),
            );
        }
    }
}

impl __split_buffer<TupleCopyableAnyElementOfImplCorpusType_2> {
    #[inline]
    pub unsafe fn clear_element_of_impl_corpus_type(this: *mut Self) {
        Self::__destruct_at_end_element_of_impl_corpus_type(this, SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::begin(this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_element_of_impl_corpus_type(
        this: *mut Self,
        __new_last: *mut TupleCopyableAnyElementOfImplCorpusType_2,
    ) {
        Self::__destruct_at_end_with_false_type_element_of_impl_corpus_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_element_of_impl_corpus_type(
        this: *mut Self,
        __new_last: *mut TupleCopyableAnyElementOfImplCorpusType_2,
        p2: integral_constant<bool>,
    ) {
        let mut end = SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::end(this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<TupleCopyableAnyElementOfImplCorpusType_2>>::destroy_element_of_impl_corpus_type(*SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::__get_allocator(this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny), end);
        }
        SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::__set_sentinel(this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny, end);
    }

    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        Self::clear_element_of_impl_corpus_type(this);
        if !SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::__front_cap(this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny).is_null() {
            allocator_traits::<allocator<TupleCopyableAnyElementOfImplCorpusType_2>>::deallocate::<TupleCopyableAnyElementOfImplCorpusType_2>(SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::__get_allocator(this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny), SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::__front_cap(this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny), SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::capacity(this as *const SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny));
        }
    }
}

impl SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny {
    #[inline]
    pub unsafe fn clear_element_of_impl_corpus_type(this: *mut Self) {
        Self::__destruct_at_end_element_of_impl_corpus_type(
            this,
            SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny::begin(
                this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_element_of_impl_corpus_type(
        this: *mut Self,
        __new_last: *mut tuple_2<ElementOfImplCorpusType, CopyableAny>,
    ) {
        Self::__destruct_at_end_with_false_type_element_of_impl_corpus_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_element_of_impl_corpus_type(
        this: *mut Self,
        __new_last: *mut tuple_2<ElementOfImplCorpusType, CopyableAny>,
        p2: integral_constant<bool>,
    ) {
        let mut end = SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny::end(
            this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<AllocatorElementOfImplCorpusTypeTupleCopyableAny>::destroy_element_of_impl_corpus_type(
                *SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny::__get_allocator(
                    this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny,
                ),
                end,
            );
        }
        SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny::__set_sentinel(
            this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        Self::clear_element_of_impl_corpus_type(this);
        if !SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny::__front_cap(
            this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny,
        )
        .is_null()
        {
            allocator_traits::<AllocatorElementOfImplCorpusTypeTupleCopyableAny>::deallocate::<
                tuple_2<ElementOfImplCorpusType, CopyableAny>,
            >(
                SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny::__get_allocator(
                    this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny,
                ),
                SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny::__front_cap(
                    this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny,
                ),
                SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny::capacity(
                    this as *const SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny,
                ),
            );
        }
    }
}

impl __split_buffer<TupleElementOfImplCorpusTypeCopyableAny_2> {
    #[inline]
    pub unsafe fn clear_element_of_impl_corpus_type(this: *mut Self) {
        Self::__destruct_at_end_element_of_impl_corpus_type(this, SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType::begin(this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_element_of_impl_corpus_type(
        this: *mut Self,
        __new_last: *mut TupleElementOfImplCorpusTypeCopyableAny_2,
    ) {
        Self::__destruct_at_end_with_false_type_element_of_impl_corpus_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_element_of_impl_corpus_type(
        this: *mut Self,
        __new_last: *mut TupleElementOfImplCorpusTypeCopyableAny_2,
        p2: integral_constant<bool>,
    ) {
        let mut end = SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType::end(
            this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<TupleElementOfImplCorpusTypeCopyableAny_2>>::destroy_element_of_impl_corpus_type(*SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType::__get_allocator(this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType), end);
        }
        SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType::__set_sentinel(
            this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        Self::clear_element_of_impl_corpus_type(this);
        if !SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType::__front_cap(
            this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType,
        )
        .is_null()
        {
            allocator_traits::<allocator<TupleElementOfImplCorpusTypeCopyableAny_2>>::deallocate::<TupleElementOfImplCorpusTypeCopyableAny_2>(SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType::__get_allocator(this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType), SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType::__front_cap(this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType), SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType::capacity(this as *const SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType));
        }
    }
}

impl __split_buffer<TupleCopyableAnyTupleCopyableAny> {
    #[inline]
    pub unsafe fn clear_element_of_impl_corpus_type(this: *mut Self) {
        Self::__destruct_at_end_element_of_impl_corpus_type(
            this,
            SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny::begin(
                this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_element_of_impl_corpus_type(
        this: *mut Self,
        __new_last: *mut TupleCopyableAnyTupleCopyableAny,
    ) {
        Self::__destruct_at_end_with_false_type_element_of_impl_corpus_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_element_of_impl_corpus_type(
        this: *mut Self,
        __new_last: *mut TupleCopyableAnyTupleCopyableAny,
        p2: integral_constant<bool>,
    ) {
        let mut end = SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny::end(
            this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<TupleCopyableAnyTupleCopyableAny>>::destroy_element_of_impl_corpus_type(
                *SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny::__get_allocator(
                    this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny,
                ),
                end,
            );
        }
        SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny::__set_sentinel(
            this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        Self::clear_element_of_impl_corpus_type(this);
        if !SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny::__front_cap(
            this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny,
        )
        .is_null()
        {
            allocator_traits::<allocator<TupleCopyableAnyTupleCopyableAny>>::deallocate::<
                TupleCopyableAnyTupleCopyableAny,
            >(
                SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny::__get_allocator(
                    this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny,
                ),
                SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny::__front_cap(
                    this as *mut SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny,
                ),
                SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny::capacity(
                    this as *const SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny,
                ),
            );
        }
    }
}

impl __split_buffer<TupleI32U8U8> {
    #[inline]
    pub unsafe fn clear_i32(this: *mut Self) {
        Self::__destruct_at_end_i32(
            this,
            SplitBufferSizeLayoutI32TupleAllocatorI32::begin(this as *mut SplitBufferSizeLayoutI32TupleAllocatorI32),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_i32(this: *mut Self, __new_last: *mut TupleI32U8U8) {
        Self::__destruct_at_end_with_false_type_i32(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_i32(
        this: *mut Self,
        __new_last: *mut TupleI32U8U8,
        p2: integral_constant<bool>,
    ) {
        let mut end =
            SplitBufferSizeLayoutI32TupleAllocatorI32::end(this as *mut SplitBufferSizeLayoutI32TupleAllocatorI32);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<TupleI32U8U8>>::destroy_i32_tuple(
                *SplitBufferSizeLayoutI32TupleAllocatorI32::__get_allocator(
                    this as *mut SplitBufferSizeLayoutI32TupleAllocatorI32,
                ),
                end,
            );
        }
        SplitBufferSizeLayoutI32TupleAllocatorI32::__set_sentinel(
            this as *mut SplitBufferSizeLayoutI32TupleAllocatorI32,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        Self::clear_i32(this);
        if !SplitBufferSizeLayoutI32TupleAllocatorI32::__front_cap(
            this as *mut SplitBufferSizeLayoutI32TupleAllocatorI32,
        )
        .is_null()
        {
            allocator_traits::<allocator<TupleI32U8U8>>::deallocate::<TupleI32U8U8>(
                SplitBufferSizeLayoutI32TupleAllocatorI32::__get_allocator(
                    this as *mut SplitBufferSizeLayoutI32TupleAllocatorI32,
                ),
                SplitBufferSizeLayoutI32TupleAllocatorI32::__front_cap(
                    this as *mut SplitBufferSizeLayoutI32TupleAllocatorI32,
                ),
                SplitBufferSizeLayoutI32TupleAllocatorI32::capacity(
                    this as *const SplitBufferSizeLayoutI32TupleAllocatorI32,
                ),
            );
        }
    }
}

impl __split_buffer<TupleI32U8U8Allocator> {
    #[inline]
    pub unsafe fn clear_i32(this: *mut Self) {
        Self::__destruct_at_end_i32(
            this,
            SplitBufferSizeLayoutI32TupleAllocatorU8::begin(this as *mut SplitBufferSizeLayoutI32TupleAllocatorU8),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_i32(this: *mut Self, __new_last: *mut TupleI32U8U8Allocator) {
        Self::__destruct_at_end_with_false_type_i32(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_i32(
        this: *mut Self,
        __new_last: *mut TupleI32U8U8Allocator,
        p2: integral_constant<bool>,
    ) {
        let mut end =
            SplitBufferSizeLayoutI32TupleAllocatorU8::end(this as *mut SplitBufferSizeLayoutI32TupleAllocatorU8);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<TupleI32U8U8Allocator>>::destroy_i32_tuple(
                *SplitBufferSizeLayoutI32TupleAllocatorU8::__get_allocator(
                    this as *mut SplitBufferSizeLayoutI32TupleAllocatorU8,
                ),
                end,
            );
        }
        SplitBufferSizeLayoutI32TupleAllocatorU8::__set_sentinel(
            this as *mut SplitBufferSizeLayoutI32TupleAllocatorU8,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        Self::clear_i32(this);
        if !SplitBufferSizeLayoutI32TupleAllocatorU8::__front_cap(this as *mut SplitBufferSizeLayoutI32TupleAllocatorU8)
            .is_null()
        {
            allocator_traits::<allocator<TupleI32U8U8Allocator>>::deallocate::<TupleI32U8U8Allocator>(
                SplitBufferSizeLayoutI32TupleAllocatorU8::__get_allocator(
                    this as *mut SplitBufferSizeLayoutI32TupleAllocatorU8,
                ),
                SplitBufferSizeLayoutI32TupleAllocatorU8::__front_cap(
                    this as *mut SplitBufferSizeLayoutI32TupleAllocatorU8,
                ),
                SplitBufferSizeLayoutI32TupleAllocatorU8::capacity(
                    this as *const SplitBufferSizeLayoutI32TupleAllocatorU8,
                ),
            );
        }
    }
}

impl __split_buffer<TupleElementOfImplCorpusTypeListU8> {
    #[inline]
    pub unsafe fn clear_u8_tuple_list_tuple_list_tuple(this: *mut Self) {
        Self::__destruct_at_end_u8_tuple_list_tuple_list_tuple(
            this,
            SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator::begin(
                this as *mut SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_u8_tuple_list_tuple_list_tuple(
        this: *mut Self,
        __new_last: *mut TupleElementOfImplCorpusTypeListU8,
    ) {
        Self::__destruct_at_end_with_false_type_u8_tuple_list_tuple_list_tuple(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_u8_tuple_list_tuple_list_tuple(
        this: *mut Self,
        __new_last: *mut TupleElementOfImplCorpusTypeListU8,
        p2: integral_constant<bool>,
    ) {
        let mut end = SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator::end(
            this as *mut SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<TupleElementOfImplCorpusTypeListU8>>::destroy_u8_tuple_list_tuple_list_tuple(
                *SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator::__get_allocator(
                    this as *mut SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator,
                ),
                end,
            );
        }
        SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator::__set_sentinel(
            this as *mut SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_tuple(this: *mut Self) {
        Self::clear_u8_tuple_list_tuple_list_tuple(this);
        if !SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator::__front_cap(
            this as *mut SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator,
        )
        .is_null()
        {
            allocator_traits::<allocator<TupleElementOfImplCorpusTypeListU8>>::deallocate::<
                TupleElementOfImplCorpusTypeListU8,
            >(
                SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator::__get_allocator(
                    this as *mut SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator,
                ),
                SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator::__front_cap(
                    this as *mut SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator,
                ),
                SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator::capacity(
                    this as *const SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator,
                ),
            );
        }
    }
}

impl __split_buffer<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>> {
    #[inline]
    pub unsafe fn clear_tuple_variant_tuple_variant_tuple_list_tuple(this: *mut Self) {
        Self::__destruct_at_end_tuple_variant_tuple_variant_tuple_list_tuple(
            this,
            SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator::begin(
                this as *mut SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_variant_tuple_variant_tuple_list_tuple(
        this: *mut Self,
        __new_last: *mut tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
    ) {
        Self::__destruct_at_end_with_false_type_tuple_variant_tuple_variant_tuple_list_tuple(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_tuple_variant_tuple_variant_tuple_list_tuple(
        this: *mut Self,
        __new_last: *mut tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
        p2: integral_constant<bool>,
    ) {
        let mut end = SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator::end(
            this as *mut SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            AllocatorTraitsTupleVariantTupleVariantTupleListTuple::destroy_tuple_variant_tuple_variant_tuple_list_tuple(
                *SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator::__get_allocator(
                    this as *mut SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator,
                ),
                end,
            );
        }
        SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator::__set_sentinel(
            this as *mut SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_tuple_variant_tuple_variant_tuple_list_tuple(this: *mut Self) {
        Self::clear_tuple_variant_tuple_variant_tuple_list_tuple(this);
        if !SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator::__front_cap(
            this as *mut SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator,
        )
        .is_null()
        {
            AllocatorTraitsTupleVariantTupleVariantTupleListTuple::deallocate::<
                tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
            >(
                SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator::__get_allocator(
                    this as *mut SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator,
                ),
                SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator::__front_cap(
                    this as *mut SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator,
                ),
                SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator::capacity(
                    this as *const SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator,
                ),
            );
        }
    }
}

impl __split_buffer<TupleCopyableAnyCopyableAnyTupleCopyableAny> {
    #[inline]
    pub unsafe fn clear_copyable_any(this: *mut Self) {
        Self::__destruct_at_end_copyable_any(
            this,
            SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny::begin(
                this as *mut SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_copyable_any(
        this: *mut Self,
        __new_last: *mut TupleCopyableAnyCopyableAnyTupleCopyableAny,
    ) {
        Self::__destruct_at_end_with_false_type_copyable_any(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_copyable_any(
        this: *mut Self,
        __new_last: *mut TupleCopyableAnyCopyableAnyTupleCopyableAny,
        p2: integral_constant<bool>,
    ) {
        let mut end = SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny::end(
            this as *mut SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<TupleCopyableAnyCopyableAnyTupleCopyableAny>>::destroy_copyable_any(
                *SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny::__get_allocator(
                    this as *mut SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny,
                ),
                end,
            );
        }
        SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny::__set_sentinel(
            this as *mut SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        Self::clear_copyable_any(this);
        if !SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny::__front_cap(
            this as *mut SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny,
        )
        .is_null()
        {
            allocator_traits::<allocator<TupleCopyableAnyCopyableAnyTupleCopyableAny>>::deallocate::<
                TupleCopyableAnyCopyableAnyTupleCopyableAny,
            >(
                SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny::__get_allocator(
                    this as *mut SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny,
                ),
                SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny::__front_cap(
                    this as *mut SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny,
                ),
                SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny::capacity(
                    this as *const SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny,
                ),
            );
        }
    }
}

impl __split_buffer<tuple<TupleElementOfImplCorpusTypeListU8>> {
    #[inline]
    pub unsafe fn clear_u8_tuple_list_tuple_list_tuple_tuple(this: *mut Self) {
        Self::__destruct_at_end_u8_tuple_list_tuple_list_tuple_tuple(
            this,
            SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator::begin(
                this as *mut SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_u8_tuple_list_tuple_list_tuple_tuple(
        this: *mut Self,
        __new_last: *mut tuple<TupleElementOfImplCorpusTypeListU8>,
    ) {
        Self::__destruct_at_end_with_false_type_u8_tuple_list_tuple_list_tuple_tuple(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_u8_tuple_list_tuple_list_tuple_tuple(
        this: *mut Self,
        __new_last: *mut tuple<TupleElementOfImplCorpusTypeListU8>,
        p2: integral_constant<bool>,
    ) {
        let mut end = SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator::end(
            this as *mut SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            AllocatorTraitsU8TupleListTupleListTupleTuple::destroy_u8_tuple_list_tuple_list_tuple_tuple(
                *SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator::__get_allocator(
                    this as *mut SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator,
                ),
                end,
            );
        }
        SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator::__set_sentinel(
            this as *mut SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_u8_tuple_list_tuple_list_tuple_tuple(this: *mut Self) {
        Self::clear_u8_tuple_list_tuple_list_tuple_tuple(this);
        if !SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator::__front_cap(
            this as *mut SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator,
        )
        .is_null()
        {
            AllocatorTraitsU8TupleListTupleListTupleTuple::deallocate::<tuple<TupleElementOfImplCorpusTypeListU8>>(
                SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator::__get_allocator(
                    this as *mut SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator,
                ),
                SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator::__front_cap(
                    this as *mut SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator,
                ),
                SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator::capacity(
                    this as *const SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator,
                ),
            );
        }
    }
}

impl __split_buffer<TupleBoolElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn clear_tuple_variant_tuple_list_tuple_variant_tuple(this: *mut Self) {
        Self::__destruct_at_end_tuple_variant_tuple_list_tuple_variant_tuple(
            this,
            SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator::begin(
                this as *mut SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_variant_tuple_list_tuple_variant_tuple(
        this: *mut Self,
        __new_last: *mut TupleBoolElementOfImplCorpusType,
    ) {
        Self::__destruct_at_end_with_false_type_tuple_variant_tuple_list_tuple_variant_tuple(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_tuple_variant_tuple_list_tuple_variant_tuple(
        this: *mut Self,
        __new_last: *mut TupleBoolElementOfImplCorpusType,
        p2: integral_constant<bool>,
    ) {
        let mut end = SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator::end(
            this as *mut SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<TupleBoolElementOfImplCorpusType>>::destroy_tuple_variant_tuple_list_tuple_variant_tuple(*SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator::__get_allocator(this as *mut SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator), end);
        }
        SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator::__set_sentinel(
            this as *mut SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_tuple_variant_tuple_list_tuple_variant_tuple(this: *mut Self) {
        Self::clear_tuple_variant_tuple_list_tuple_variant_tuple(this);
        if !SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator::__front_cap(
            this as *mut SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator,
        )
        .is_null()
        {
            allocator_traits::<allocator<TupleBoolElementOfImplCorpusType>>::deallocate::<
                TupleBoolElementOfImplCorpusType,
            >(
                SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator::__get_allocator(
                    this as *mut SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator,
                ),
                SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator::__front_cap(
                    this as *mut SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator,
                ),
                SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator::capacity(
                    this as *const SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator,
                ),
            );
        }
    }
}

impl SplitBufferTuple {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList::begin(
                this as *mut SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut VariantTupleListTupleVariantTupleListTuple) {
        Self::__destruct_at_end_with_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type(
        this: *mut Self,
        __new_last: *mut VariantTupleListTupleVariantTupleListTuple,
        p2: integral_constant<bool>,
    ) {
        let mut end = SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList::end(
            this as *mut SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<VariantTupleListTupleVariantTupleListTuple>>::destroy::<
                VariantTupleListTupleVariantTupleListTuple,
                (),
                (),
                0,
            >(
                *SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList::__get_allocator(
                    this as *mut SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList,
                ),
                end,
            );
        }
        SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList::__set_sentinel(
            this as *mut SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList,
            end,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator<VariantTupleListTupleVariantTupleListTuple>,
    ) {
        *(this as *mut SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList) =
            SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_ref::<
                allocator<VariantTupleListTupleVariantTupleListTuple>,
                VariantTupleListTupleVariantTupleListTuple,
            >(
                SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList::__get_allocator(
                    this as *mut SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList,
                ),
                __cap,
            );
            SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList::__set_data(
                this as *mut SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin = SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList::__front_cap(
            this as *mut SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList,
        )
        .add(__start);
        SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList::__set_valid_range(
            this as *mut SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList,
            begin,
            begin,
        );
        SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList::__set_capacity(
            this as *mut SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList,
            __cap,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::clear(this);
        if !SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList::__front_cap(
            this as *mut SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList,
        )
        .is_null()
        {
            allocator_traits::<allocator<VariantTupleListTupleVariantTupleListTuple>>::deallocate::<
                VariantTupleListTupleVariantTupleListTuple,
            >(
                SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList::__get_allocator(
                    this as *mut SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList,
                ),
                SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList::__front_cap(
                    this as *mut SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList,
                ),
                SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList::capacity(
                    this as *const SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorList,
                ),
            );
        }
    }
}

impl __split_buffer<MatcherString> {
    #[inline]
    pub unsafe fn clear_string_matcher(this: *mut Self) {
        Self::__destruct_at_end_string_matcher(
            this,
            SplitBufferSizeLayoutStringMatcherAllocator::begin(
                this as *mut SplitBufferSizeLayoutStringMatcherAllocator,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_string_matcher(this: *mut Self, __new_last: *mut MatcherString) {
        Self::__destruct_at_end_with_false_type_string_matcher(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_string_matcher(
        this: *mut Self,
        __new_last: *mut MatcherString,
        p2: integral_constant<bool>,
    ) {
        let mut end =
            SplitBufferSizeLayoutStringMatcherAllocator::end(this as *mut SplitBufferSizeLayoutStringMatcherAllocator);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<MatcherString>>::destroy_string_matcher(
                *SplitBufferSizeLayoutStringMatcherAllocator::__get_allocator(
                    this as *mut SplitBufferSizeLayoutStringMatcherAllocator,
                ),
                end,
            );
        }
        SplitBufferSizeLayoutStringMatcherAllocator::__set_sentinel(
            this as *mut SplitBufferSizeLayoutStringMatcherAllocator,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_string_matcher(this: *mut Self) {
        Self::clear_string_matcher(this);
        if !SplitBufferSizeLayoutStringMatcherAllocator::__front_cap(
            this as *mut SplitBufferSizeLayoutStringMatcherAllocator,
        )
        .is_null()
        {
            allocator_traits::<allocator<MatcherString>>::deallocate::<MatcherString>(
                SplitBufferSizeLayoutStringMatcherAllocator::__get_allocator(
                    this as *mut SplitBufferSizeLayoutStringMatcherAllocator,
                ),
                SplitBufferSizeLayoutStringMatcherAllocator::__front_cap(
                    this as *mut SplitBufferSizeLayoutStringMatcherAllocator,
                ),
                SplitBufferSizeLayoutStringMatcherAllocator::capacity(
                    this as *const SplitBufferSizeLayoutStringMatcherAllocator,
                ),
            );
        }
    }
}

impl rt::Destroy for __split_buffer<ChunkSourceChunk> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ChunkSourceChunk>) { __split_buffer::<ChunkSourceChunk>::destroy(this) }
}

impl rt::Destroy for __split_buffer<Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Value>) { __split_buffer::<Value>::destroy_value(this) }
}

impl rt::Destroy for SplitBufferFn {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferFn) { SplitBufferFn::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<*const basic_string<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const basic_string<i8>>) {
        __split_buffer::<*const basic_string<i8>>::destroy(this)
    }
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

impl rt::Destroy for SplitBufferGCedBasicCrossThreadPersistentAllocatorStrongCrossThreadPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferGCedBasicCrossThreadPersistentAllocatorStrongCrossThreadPersistentPolicy) {
        SplitBufferGCedBasicCrossThreadPersistentAllocatorStrongCrossThreadPersistentPolicy::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferGCedBasicCrossThreadPersistentAllocatorWeakCrossThreadPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferGCedBasicCrossThreadPersistentAllocatorWeakCrossThreadPersistentPolicy) {
        SplitBufferGCedBasicCrossThreadPersistentAllocatorWeakCrossThreadPersistentPolicy::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<BasicMemberGCedConstUntracedMemberTag> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BasicMemberGCedConstUntracedMemberTag>) {
        __split_buffer::<BasicMemberGCedConstUntracedMemberTag>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferGCedBasicPersistentAllocatorStrongPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferGCedBasicPersistentAllocatorStrongPersistentPolicy) {
        SplitBufferGCedBasicPersistentAllocatorStrongPersistentPolicy::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferGCedBasicPersistentAllocatorWeakPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferGCedBasicPersistentAllocatorWeakPersistentPolicy) {
        SplitBufferGCedBasicPersistentAllocatorWeakPersistentPolicy::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<BasicPersistent240> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BasicPersistent240>) {
        __split_buffer::<BasicPersistent240>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferEphemeronKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferEphemeronKey) { SplitBufferEphemeronKey::destroy_2::<()>(this) }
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

impl rt::Destroy for SplitBufferStringDictionaryEntryAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferStringDictionaryEntryAllocator) {
        SplitBufferStringDictionaryEntryAllocator::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<DictionaryEntry<VectorI32Allocator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DictionaryEntry<VectorI32Allocator>>) {
        __split_buffer::<DictionaryEntry<VectorI32Allocator>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<DictionaryEntry<VectorWasmType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DictionaryEntry<VectorWasmType>>) {
        __split_buffer::<DictionaryEntry<VectorWasmType>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<DictionaryEntry<VectorU16Allocator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DictionaryEntry<VectorU16Allocator>>) {
        __split_buffer::<DictionaryEntry<VectorU16Allocator>>::destroy_2::<()>(this)
    }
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

impl rt::Destroy for SplitBufferPtrAllocator<*mut FuzzTest> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferPtrAllocator<*mut FuzzTest>) {
        SplitBufferPtrAllocator::<*mut FuzzTest>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferPtrAllocator<*mut FuzzTestFuzzerImplInput> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferPtrAllocator<*mut FuzzTestFuzzerImplInput>) {
        SplitBufferPtrAllocator::<*mut FuzzTestFuzzerImplInput>::destroy(this)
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

impl rt::Destroy for SplitBufferI32RecyclingZoneAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferI32RecyclingZoneAllocator) {
        SplitBufferI32RecyclingZoneAllocator::destroy(this)
    }
}

impl rt::Destroy for SplitBufferZoneIntAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferZoneIntAllocator) { SplitBufferZoneIntAllocator::destroy_i32(this) }
}

impl rt::Destroy for SplitBufferPtrAllocator<*mut *mut DFAState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferPtrAllocator<*mut *mut DFAState>) {
        SplitBufferPtrAllocator::<*mut *mut DFAState>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<Frame> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Frame>) { __split_buffer::<Frame>::destroy_2::<()>(this) }
}

impl rt::Destroy for SplitBufferPtrAllocator<*mut NFAThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferPtrAllocator<*mut NFAThread>) {
        SplitBufferPtrAllocator::<*mut NFAThread>::destroy(this)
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

impl rt::Destroy for SplitBufferPtrAllocator<*mut WalkState<bool>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferPtrAllocator<*mut WalkState<bool>>) {
        SplitBufferPtrAllocator::<*mut WalkState<bool>>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferPtrAllocator<*mut WalkState<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferPtrAllocator<*mut WalkState<i32>>) {
        SplitBufferPtrAllocator::<*mut WalkState<i32>>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferPtrAllocator<*mut WalkState<Frag>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferPtrAllocator<*mut WalkState<Frag>>) {
        SplitBufferPtrAllocator::<*mut WalkState<Frag>>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferPtrAllocator<*mut WalkState<*mut PrefilterInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferPtrAllocator<*mut WalkState<*mut PrefilterInfo>>) {
        SplitBufferPtrAllocator::<*mut WalkState<*mut PrefilterInfo>>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferPtrAllocator<*mut WalkState<*mut Regexp>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferPtrAllocator<*mut WalkState<*mut Regexp>>) {
        SplitBufferPtrAllocator::<*mut WalkState<*mut Regexp>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<i16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<i16>) { __split_buffer::<i16>::destroy(this) }
}

impl rt::Destroy for SplitBufferI32ArrayAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferI32ArrayAllocator) { SplitBufferI32ArrayAllocator::destroy(this) }
}

impl rt::Destroy for SplitBufferU8ArrayAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferU8ArrayAllocator) { SplitBufferU8ArrayAllocator::destroy(this) }
}

impl rt::Destroy for __split_buffer<ListCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ListCopyableAny>) {
        __split_buffer::<ListCopyableAny>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<ListElementOfImplCorpusTypeAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ListElementOfImplCorpusTypeAllocator>) {
        __split_buffer::<ListElementOfImplCorpusTypeAllocator>::destroy_4(this)
    }
}

impl rt::Destroy for __split_buffer<ListI32Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ListI32Allocator>) {
        __split_buffer::<ListI32Allocator>::destroy_4(this)
    }
}

impl rt::Destroy for __split_buffer<ListI8TupleAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ListI8TupleAllocator>) {
        __split_buffer::<ListI8TupleAllocator>::destroy_4(this)
    }
}

impl rt::Destroy for __split_buffer<ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType>) {
        __split_buffer::<ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType>::destroy_4(this)
    }
}

impl rt::Destroy for __split_buffer<ListElementOfImplCorpusTypeTupleAllocatorU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ListElementOfImplCorpusTypeTupleAllocatorU8>) {
        __split_buffer::<ListElementOfImplCorpusTypeTupleAllocatorU8>::destroy_4(this)
    }
}

impl rt::Destroy for __split_buffer<ListU8TupleListTupleAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ListU8TupleListTupleAllocator>) {
        __split_buffer::<ListU8TupleListTupleAllocator>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<ListString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ListString>) { __split_buffer::<ListString>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<ListI8VariantTupleAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ListI8VariantTupleAllocator>) {
        __split_buffer::<ListI8VariantTupleAllocator>::destroy_4(this)
    }
}

impl rt::Destroy for __split_buffer<ListElementOfImplCorpusTypeTupleVariantTupleAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ListElementOfImplCorpusTypeTupleVariantTupleAllocator>) {
        __split_buffer::<ListElementOfImplCorpusTypeTupleVariantTupleAllocator>::destroy_4(this)
    }
}

impl rt::Destroy for __split_buffer<ListVariant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ListVariant>) { __split_buffer::<ListVariant>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>) {
        __split_buffer::<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>::destroy_4(this)
    }
}

impl rt::Destroy for __split_buffer<ListU8TupleAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ListU8TupleAllocator>) {
        __split_buffer::<ListU8TupleAllocator>::destroy_4(this)
    }
}

impl rt::Destroy for __split_buffer<ListTuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ListTuple>) { __split_buffer::<ListTuple>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<MapI32I32PairAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MapI32I32PairAllocator>) {
        __split_buffer::<MapI32I32PairAllocator>::destroy_2::<TreeNodeI32I32>(this)
    }
}

impl rt::Destroy for SplitBufferASTNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferASTNode) { SplitBufferASTNode::destroy_2::<()>(this) }
}

impl rt::Destroy for SplitBufferHeapObjectHeader {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferHeapObjectHeader) { SplitBufferHeapObjectHeader::destroy(this) }
}

impl rt::Destroy for SplitBufferF64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferF64) { SplitBufferF64::destroy(this) }
}

impl rt::Destroy for __split_buffer<PairU8SpanTestObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PairU8SpanTestObject>) {
        __split_buffer::<PairU8SpanTestObject>::destroy_u8_span_pair(this)
    }
}

impl rt::Destroy for __split_buffer<PairStringBasicStringRegexp> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PairStringBasicStringRegexp>) {
        __split_buffer::<PairStringBasicStringRegexp>::destroy_6(this)
    }
}

impl rt::Destroy for __split_buffer<PairU32ConstString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PairU32ConstString>) {
        __split_buffer::<PairU32ConstString>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferUsizePairAllocatorI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferUsizePairAllocatorI32) { SplitBufferUsizePairAllocatorI32::destroy(this) }
}

impl rt::Destroy for SplitBufferLocationOperand {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferLocationOperand) { SplitBufferLocationOperand::destroy(this) }
}

impl rt::Destroy for __split_buffer<PairFn_3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PairFn_3>) { __split_buffer::<PairFn_3>::destroy(this) }
}

impl rt::Destroy for __split_buffer<shared_ptr<ExpectationBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<ExpectationBase>>) {
        __split_buffer::<shared_ptr<ExpectationBase>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<SharedPtrTestInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SharedPtrTestInfo>) {
        __split_buffer::<SharedPtrTestInfo>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<SharedPtrTestInfo_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SharedPtrTestInfo_2>) {
        __split_buffer::<SharedPtrTestInfo_2>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<SharedPtrTestInfo_3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SharedPtrTestInfo_3>) {
        __split_buffer::<SharedPtrTestInfo_3>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<SharedPtrTestInfo_4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SharedPtrTestInfo_4>) {
        __split_buffer::<SharedPtrTestInfo_4>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoSlotConstraintTest>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoSlotConstraintTest>>) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfoSlotConstraintTest>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<SharedPtrTestInfo_5> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SharedPtrTestInfo_5>) {
        __split_buffer::<SharedPtrTestInfo_5>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<SharedPtrTestInfo_6> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SharedPtrTestInfo_6>) {
        __split_buffer::<SharedPtrTestInfo_6>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoMachineLoadOperatorTest>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoMachineLoadOperatorTest>>,
    ) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfoMachineLoadOperatorTest>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<SharedPtrTestInfo_7> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SharedPtrTestInfo_7>) {
        __split_buffer::<SharedPtrTestInfo_7>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<SharedPtrTestInfo_8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SharedPtrTestInfo_8>) {
        __split_buffer::<SharedPtrTestInfo_8>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<SharedPtrTestInfo_9> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SharedPtrTestInfo_9>) {
        __split_buffer::<SharedPtrTestInfo_9>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoLoopUnrollingAnalyzerSmallLoopTest>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoLoopUnrollingAnalyzerSmallLoopTest>>,
    ) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfoLoopUnrollingAnalyzerSmallLoopTest>>::destroy_2::<()>(
            this,
        )
    }
}

impl rt::Destroy
    for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoLoopUnrollingAnalyzerPartialUnrollTest>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoLoopUnrollingAnalyzerPartialUnrollTest>>,
    ) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfoLoopUnrollingAnalyzerPartialUnrollTest>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoMachineType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoMachineType>>) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfoMachineType>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorChangeUint32ToUint64Test>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorChangeUint32ToUint64Test>,
        >,
    ) {
        __split_buffer::<
            shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorChangeUint32ToUint64Test>,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorChangeInt32ToInt64Test>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorChangeInt32ToInt64Test>,
        >,
    ) {
        __split_buffer::<
            shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorChangeInt32ToInt64Test>,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorElidedChangeUint32ToUint64Test>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorElidedChangeUint32ToUint64Test>,
        >,
    ) {
        __split_buffer::<
            shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorElidedChangeUint32ToUint64Test>,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorMemoryAccessTest>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorMemoryAccessTest>,
        >,
    ) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorMemoryAccessTest>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorAddSub128Test>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorAddSub128Test>,
        >,
    ) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorAddSub128Test>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorSIMDArchShuffleTest>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorSIMDArchShuffleTest>,
        >,
    ) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorSIMDArchShuffleTest>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorBranchIfOverflowTest>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorBranchIfOverflowTest>,
        >,
    ) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorBranchIfOverflowTest>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest>,
        >,
    ) {
        __split_buffer::<
            shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest>,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorSIMDSwizzleConstantTest>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorSIMDSwizzleConstantTest>,
        >,
    ) {
        __split_buffer::<
            shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorSIMDSwizzleConstantTest>,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<SharedPtrTestInfo_10> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SharedPtrTestInfo_10>) {
        __split_buffer::<SharedPtrTestInfo_10>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoSourcePositionTest>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoSourcePositionTest>>) {
        __split_buffer::<shared_ptr<ParameterizedTestSuiteInfoTestInfoSourcePositionTest>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<SharedPtrTestInfo_11> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SharedPtrTestInfo_11>) {
        __split_buffer::<SharedPtrTestInfo_11>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<SharedPtrTestInfo_12> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SharedPtrTestInfo_12>) {
        __split_buffer::<SharedPtrTestInfo_12>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<SharedPtrTestInfo_13> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SharedPtrTestInfo_13>) {
        __split_buffer::<SharedPtrTestInfo_13>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<SharedPtrTestInfo_14> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SharedPtrTestInfo_14>) {
        __split_buffer::<SharedPtrTestInfo_14>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<SharedPtrTestInfo_15> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SharedPtrTestInfo_15>) {
        __split_buffer::<SharedPtrTestInfo_15>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        shared_ptr<ParameterizedTestSuiteInfoTestInfoParameterizedMemoryProtectionTestWithSignalHandling>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            shared_ptr<ParameterizedTestSuiteInfoTestInfoParameterizedMemoryProtectionTestWithSignalHandling>,
        >,
    ) {
        __split_buffer::<
            shared_ptr<ParameterizedTestSuiteInfoTestInfoParameterizedMemoryProtectionTestWithSignalHandling>,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<SharedPtrTestInfo_16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SharedPtrTestInfo_16>) {
        __split_buffer::<SharedPtrTestInfo_16>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<SharedPtrTestInfo_17> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SharedPtrTestInfo_17>) {
        __split_buffer::<SharedPtrTestInfo_17>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<tuple<bool>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<bool>>) { __split_buffer::<tuple<bool>>::destroy(this) }
}

impl rt::Destroy for __split_buffer<tuple<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<i8>>) { __split_buffer::<tuple<i8>>::destroy(this) }
}

impl rt::Destroy for __split_buffer<tuple<f64>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<f64>>) { __split_buffer::<tuple<f64>>::destroy(this) }
}

impl rt::Destroy for __split_buffer<TupleCopyableAnyCopyableAnyCopyableAny_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleCopyableAnyCopyableAnyCopyableAny_2>) {
        __split_buffer::<TupleCopyableAnyCopyableAnyCopyableAny_2>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<TupleCopyableAnyCopyableAny_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleCopyableAnyCopyableAny_2>) {
        __split_buffer::<TupleCopyableAnyCopyableAny_2>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferCopyableAnyTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferCopyableAnyTupleAllocator) {
        SplitBufferCopyableAnyTupleAllocator::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<tuple<CopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<CopyableAny>>) {
        __split_buffer::<tuple<CopyableAny>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<TupleCopyableAnyElementOfImplCorpusType_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleCopyableAnyElementOfImplCorpusType_2>) {
        __split_buffer::<TupleCopyableAnyElementOfImplCorpusType_2>::destroy_element_of_impl_corpus_type(this)
    }
}

impl rt::Destroy for SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny) {
        SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny::destroy_element_of_impl_corpus_type(this)
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeCopyableAny_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeCopyableAny_2>) {
        __split_buffer::<TupleElementOfImplCorpusTypeCopyableAny_2>::destroy_element_of_impl_corpus_type(this)
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>) {
        __split_buffer::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>) {
        __split_buffer::<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2>) {
        __split_buffer::<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeU8U8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeU8U8>) {
        __split_buffer::<TupleElementOfImplCorpusTypeU8U8>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeElementOfImplCorpusType_3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeElementOfImplCorpusType_3>) {
        __split_buffer::<TupleElementOfImplCorpusTypeElementOfImplCorpusType_3>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<TupleCopyableAnyTupleCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleCopyableAnyTupleCopyableAny>) {
        __split_buffer::<TupleCopyableAnyTupleCopyableAny>::destroy_element_of_impl_corpus_type(this)
    }
}

impl rt::Destroy for SplitBufferElementOfImplCorpusTypeTupleAllocatorU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferElementOfImplCorpusTypeTupleAllocatorU8) {
        SplitBufferElementOfImplCorpusTypeTupleAllocatorU8::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<tuple<usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<usize>>) { __split_buffer::<tuple<usize>>::destroy(this) }
}

impl rt::Destroy for __split_buffer<TupleCopyableAnyASTNode_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleCopyableAnyASTNode_2>) {
        __split_buffer::<TupleCopyableAnyASTNode_2>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<TupleI32I32Tuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleI32I32Tuple>) { __split_buffer::<TupleI32I32Tuple>::destroy(this) }
}

impl rt::Destroy for __split_buffer<TupleI32U8U8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleI32U8U8>) { __split_buffer::<TupleI32U8U8>::destroy_i32(this) }
}

impl rt::Destroy for __split_buffer<TupleI32U8U8Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleI32U8U8Allocator>) {
        __split_buffer::<TupleI32U8U8Allocator>::destroy_i32(this)
    }
}

impl rt::Destroy for __split_buffer<tuple<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<i32>>) { __split_buffer::<tuple<i32>>::destroy(this) }
}

impl rt::Destroy for __split_buffer<TupleI32Array> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleI32Array>) { __split_buffer::<TupleI32Array>::destroy(this) }
}

impl rt::Destroy for __split_buffer<tuple<ListCopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<ListCopyableAny>>) {
        __split_buffer::<tuple<ListCopyableAny>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferI32ListTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferI32ListTupleAllocator) { SplitBufferI32ListTupleAllocator::destroy_9(this) }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeListU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeListU8>) {
        __split_buffer::<TupleElementOfImplCorpusTypeListU8>::destroy_u8_tuple_list_tuple_list_tuple(this)
    }
}

impl rt::Destroy for __split_buffer<tuple<ListString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<ListString>>) {
        __split_buffer::<tuple<ListString>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferElementOfImplCorpusTypeTupleVariantTupleListTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferElementOfImplCorpusTypeTupleVariantTupleListTupleAllocator) {
        SplitBufferElementOfImplCorpusTypeTupleVariantTupleListTupleAllocator::destroy_9(this)
    }
}

impl rt::Destroy for SplitBufferList {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferList) { SplitBufferList::destroy_10(this) }
}

impl rt::Destroy for __split_buffer<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>>,
    ) {
        __split_buffer::<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>>::destroy_tuple_variant_tuple_variant_tuple_list_tuple(this)
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>) {
        __split_buffer::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<tuple<ListTuple>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<ListTuple>>) {
        __split_buffer::<tuple<ListTuple>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<TupleCopyableAnyStringBasicString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleCopyableAnyStringBasicString>) {
        __split_buffer::<TupleCopyableAnyStringBasicString>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<TupleStringBasicStringString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleStringBasicStringString>) {
        __split_buffer::<TupleStringBasicStringString>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferStringTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferStringTupleAllocator) {
        SplitBufferStringTupleAllocator::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<TupleCopyableAnyCopyableAnyTupleCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleCopyableAnyCopyableAnyTupleCopyableAny>) {
        __split_buffer::<TupleCopyableAnyCopyableAnyTupleCopyableAny>::destroy_copyable_any(this)
    }
}

impl rt::Destroy for SplitBufferCopyableAnyTupleTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferCopyableAnyTupleTupleAllocator) {
        SplitBufferCopyableAnyTupleTupleAllocator::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferElementOfImplCorpusTypeTupleTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferElementOfImplCorpusTypeTupleTupleAllocator) {
        SplitBufferElementOfImplCorpusTypeTupleTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<tuple<TupleElementOfImplCorpusTypeListU8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<TupleElementOfImplCorpusTypeListU8>>) {
        __split_buffer::<tuple<TupleElementOfImplCorpusTypeListU8>>::destroy_u8_tuple_list_tuple_list_tuple_tuple(this)
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType>,
    ) {
        __split_buffer::<TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType>::destroy(
            this,
        )
    }
}

impl rt::Destroy for __split_buffer<tuple<VariantElementOfImplCorpusTypeI8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<VariantElementOfImplCorpusTypeI8>>) {
        __split_buffer::<tuple<VariantElementOfImplCorpusTypeI8>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant>) {
        __split_buffer::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<tuple<VariantElementOfImplCorpusTypeVariantTuple>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<VariantElementOfImplCorpusTypeVariantTuple>>) {
        __split_buffer::<tuple<VariantElementOfImplCorpusTypeVariantTuple>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<TupleBoolElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TupleBoolElementOfImplCorpusType>) {
        __split_buffer::<TupleBoolElementOfImplCorpusType>::destroy_tuple_variant_tuple_list_tuple_variant_tuple(this)
    }
}

impl rt::Destroy for SplitBufferElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator) {
        SplitBufferElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<tuple<VariantFlag>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<VariantFlag>>) {
        __split_buffer::<tuple<VariantFlag>>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferI32VectorTupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferI32VectorTupleAllocator) {
        SplitBufferI32VectorTupleAllocator::destroy_10(this)
    }
}

impl rt::Destroy for SplitBufferU8TupleAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferU8TupleAllocator) { SplitBufferU8TupleAllocator::destroy(this) }
}

impl rt::Destroy for __split_buffer<tuple<u32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<tuple<u32>>) { __split_buffer::<tuple<u32>>::destroy(this) }
}

impl rt::Destroy for __split_buffer<UniquePtrCustomSpaceBase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrCustomSpaceBase>) {
        __split_buffer::<UniquePtrCustomSpaceBase>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrU8ArrayU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrU8ArrayU8>) {
        __split_buffer::<UniquePtrU8ArrayU8>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrU32U32DefaultDelete> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrU32U32DefaultDelete>) {
        __split_buffer::<UniquePtrU32U32DefaultDelete>::destroy_12(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrDeserializeThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrDeserializeThread>) {
        __split_buffer::<UniquePtrDeserializeThread>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrMergeThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrMergeThread>) {
        __split_buffer::<UniquePtrMergeThread>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrCachedData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrCachedData>) {
        __split_buffer::<UniquePtrCachedData>::destroy_11(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrConsumeCodeCacheTask> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrConsumeCodeCacheTask>) {
        __split_buffer::<UniquePtrConsumeCodeCacheTask>::destroy_11(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrConcurrentAllocationThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrConcurrentAllocationThread>) {
        __split_buffer::<UniquePtrConcurrentAllocationThread>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrIdentityMapOnClientThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrIdentityMapOnClientThread>) {
        __split_buffer::<UniquePtrIdentityMapOnClientThread>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrInfiniteLooperThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrInfiniteLooperThread>) {
        __split_buffer::<UniquePtrInfiniteLooperThread>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrLargeObjectConcurrentAllocationThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrLargeObjectConcurrentAllocationThread>) {
        __split_buffer::<UniquePtrLargeObjectConcurrentAllocationThread>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrSharedFixedArrayAllocationThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrSharedFixedArrayAllocationThread>) {
        __split_buffer::<UniquePtrSharedFixedArrayAllocationThread>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrSharedLargeOldSpaceAllocationThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrSharedLargeOldSpaceAllocationThread>) {
        __split_buffer::<UniquePtrSharedLargeOldSpaceAllocationThread>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrSharedMapSpaceAllocationThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrSharedMapSpaceAllocationThread>) {
        __split_buffer::<UniquePtrSharedMapSpaceAllocationThread>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrSharedOldSpaceAllocationThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrSharedOldSpaceAllocationThread>) {
        __split_buffer::<UniquePtrSharedOldSpaceAllocationThread>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrSharedTrustedLargeObjectSpaceAllocationThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrSharedTrustedLargeObjectSpaceAllocationThread>) {
        __split_buffer::<UniquePtrSharedTrustedLargeObjectSpaceAllocationThread>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrSharedTrustedSpaceAllocationThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrSharedTrustedSpaceAllocationThread>) {
        __split_buffer::<UniquePtrSharedTrustedSpaceAllocationThread>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrTrustedToSharedTrustedPointerOnClient> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrTrustedToSharedTrustedPointerOnClient>) {
        __split_buffer::<UniquePtrTrustedToSharedTrustedPointerOnClient>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrIsolateAllocatingThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrIsolateAllocatingThread>) {
        __split_buffer::<UniquePtrIsolateAllocatingThread>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<VariantElementOfImplCorpusTypeI8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariantElementOfImplCorpusTypeI8>) {
        __split_buffer::<VariantElementOfImplCorpusTypeI8>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<VariantCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariantCopyableAny>) {
        __split_buffer::<VariantCopyableAny>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<VariantCopyableAnyListTuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariantCopyableAnyListTuple>) {
        __split_buffer::<VariantCopyableAnyListTuple>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<VariantElementOfImplCorpusTypeElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariantElementOfImplCorpusTypeElementOfImplCorpusType>) {
        __split_buffer::<VariantElementOfImplCorpusTypeElementOfImplCorpusType>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<VariantI32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariantI32>) { __split_buffer::<VariantI32>::destroy(this) }
}

impl rt::Destroy for __split_buffer<VariantI8U8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariantI8U8>) { __split_buffer::<VariantI8U8>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<VariantI8U16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariantI8U16>) { __split_buffer::<VariantI8U16>::destroy_2::<()>(this) }
}

impl rt::Destroy for __split_buffer<VariantU32ElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariantU32ElementOfImplCorpusType>) {
        __split_buffer::<VariantU32ElementOfImplCorpusType>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<VariantElementOfImplCorpusTypeVariantTuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariantElementOfImplCorpusTypeVariantTuple>) {
        __split_buffer::<VariantElementOfImplCorpusTypeVariantTuple>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<VariantTupleVariantTupleVariantTupleListTuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariantTupleVariantTupleVariantTupleListTuple>) {
        __split_buffer::<VariantTupleVariantTupleVariantTupleListTuple>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferTuple) { SplitBufferTuple::destroy(this) }
}

impl rt::Destroy for __split_buffer<VariantElementOfImplCorpusTypeTupleTuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariantElementOfImplCorpusTypeTupleTuple>) {
        __split_buffer::<VariantElementOfImplCorpusTypeTupleTuple>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<VariantFlag> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VariantFlag>) { __split_buffer::<VariantFlag>::destroy(this) }
}

impl rt::Destroy for __split_buffer<VectorRegexpDFAEdgeAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VectorRegexpDFAEdgeAllocator>) {
        __split_buffer::<VectorRegexpDFAEdgeAllocator>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<VectorU16Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VectorU16Allocator>) {
        __split_buffer::<VectorU16Allocator>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferI32MatcherAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferI32MatcherAllocator) { SplitBufferI32MatcherAllocator::destroy_15(this) }
}

impl rt::Destroy for __split_buffer<MatcherUseCounterFeature> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MatcherUseCounterFeature>) {
        __split_buffer::<MatcherUseCounterFeature>::destroy_15(this)
    }
}

impl rt::Destroy for __split_buffer<MatcherString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MatcherString>) {
        __split_buffer::<MatcherString>::destroy_string_matcher(this)
    }
}

impl rt::Destroy for SplitBufferU8MatcherAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferU8MatcherAllocator) { SplitBufferU8MatcherAllocator::destroy_15(this) }
}

impl rt::Destroy for SplitBufferU32MatcherAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferU32MatcherAllocator) { SplitBufferU32MatcherAllocator::destroy_15(this) }
}

impl rt::Destroy for SplitBufferU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferU16) { SplitBufferU16::destroy_15(this) }
}

impl rt::Destroy for SplitBufferTryAbortResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferTryAbortResult) { SplitBufferTryAbortResult::destroy_15(this) }
}

impl rt::Destroy for SplitBufferBasicBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferBasicBlock) { SplitBufferBasicBlock::destroy_15(this) }
}

impl rt::Destroy for __split_buffer<Matcher<*mut Node>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Matcher<*mut Node>>) {
        __split_buffer::<Matcher<*mut Node>>::destroy_15(this)
    }
}

impl rt::Destroy for SplitBufferNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferNode) { SplitBufferNode::destroy_15(this) }
}

impl rt::Destroy for SplitBufferInstantiationInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferInstantiationInfo) { SplitBufferInstantiationInfo::destroy_2::<()>(this) }
}

impl rt::Destroy for SplitBufferInstantiationInfo_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferInstantiationInfo_2) {
        SplitBufferInstantiationInfo_2::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferInstantiationInfo_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferInstantiationInfo_3) {
        SplitBufferInstantiationInfo_3::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferInstantiationInfo_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferInstantiationInfo_4) {
        SplitBufferInstantiationInfo_4::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoSlotConstraintTest> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoSlotConstraintTest>) {
        __split_buffer::<ParameterizedTestSuiteInfoInstantiationInfoSlotConstraintTest>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferInstantiationInfo_5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferInstantiationInfo_5) {
        SplitBufferInstantiationInfo_5::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferInstantiationInfo_6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferInstantiationInfo_6) {
        SplitBufferInstantiationInfo_6::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoMachineLoadOperatorTest> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoMachineLoadOperatorTest>) {
        __split_buffer::<ParameterizedTestSuiteInfoInstantiationInfoMachineLoadOperatorTest>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferInstantiationInfo_7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferInstantiationInfo_7) {
        SplitBufferInstantiationInfo_7::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferInstantiationInfo_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferInstantiationInfo_8) {
        SplitBufferInstantiationInfo_8::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferInstantiationInfo_9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferInstantiationInfo_9) {
        SplitBufferInstantiationInfo_9::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoLoopUnrollingAnalyzerSmallLoopTest> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoLoopUnrollingAnalyzerSmallLoopTest>,
    ) {
        __split_buffer::<ParameterizedTestSuiteInfoInstantiationInfoLoopUnrollingAnalyzerSmallLoopTest>::destroy_2::<()>(
            this,
        )
    }
}

impl rt::Destroy for __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoLoopUnrollingAnalyzerPartialUnrollTest> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoLoopUnrollingAnalyzerPartialUnrollTest>,
    ) {
        __split_buffer::<ParameterizedTestSuiteInfoInstantiationInfoLoopUnrollingAnalyzerPartialUnrollTest>::destroy_2::<
            (),
        >(this)
    }
}

impl rt::Destroy for __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoMachineType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoMachineType>) {
        __split_buffer::<ParameterizedTestSuiteInfoInstantiationInfoMachineType>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorChangeUint32ToUint64Test>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorChangeUint32ToUint64Test,
        >,
    ) {
        __split_buffer::<ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorChangeUint32ToUint64Test>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorChangeInt32ToInt64Test>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorChangeInt32ToInt64Test,
        >,
    ) {
        __split_buffer::<ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorChangeInt32ToInt64Test>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
        >,
    ) {
        __split_buffer::<
            ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorMemoryAccessTest>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorMemoryAccessTest,
        >,
    ) {
        __split_buffer::<ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorMemoryAccessTest>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorAddSub128Test>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorAddSub128Test,
        >,
    ) {
        __split_buffer::<ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorAddSub128Test>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorSIMDArchShuffleTest>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorSIMDArchShuffleTest,
        >,
    ) {
        __split_buffer::<ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorSIMDArchShuffleTest>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorBranchIfOverflowTest>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorBranchIfOverflowTest,
        >,
    ) {
        __split_buffer::<ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorBranchIfOverflowTest>::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<
        ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
        >,
    ) {
        __split_buffer::<
            ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
        >::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorSIMDSwizzleConstantTest>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorSIMDSwizzleConstantTest,
        >,
    ) {
        __split_buffer::<ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorSIMDSwizzleConstantTest>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferInstantiationInfo_10 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferInstantiationInfo_10) {
        SplitBufferInstantiationInfo_10::destroy_2::<()>(this)
    }
}

impl rt::Destroy for __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoSourcePositionTest> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoSourcePositionTest>) {
        __split_buffer::<ParameterizedTestSuiteInfoInstantiationInfoSourcePositionTest>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferInstantiationInfo_11 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferInstantiationInfo_11) {
        SplitBufferInstantiationInfo_11::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferInstantiationInfo_12 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferInstantiationInfo_12) {
        SplitBufferInstantiationInfo_12::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferInstantiationInfo_13 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferInstantiationInfo_13) {
        SplitBufferInstantiationInfo_13::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferInstantiationInfo_14 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferInstantiationInfo_14) {
        SplitBufferInstantiationInfo_14::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferInstantiationInfo_15 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferInstantiationInfo_15) {
        SplitBufferInstantiationInfo_15::destroy_2::<()>(this)
    }
}

impl rt::Destroy
    for __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoParameterizedMemoryProtectionTestWithSignalHandling>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            ParameterizedTestSuiteInfoInstantiationInfoParameterizedMemoryProtectionTestWithSignalHandling,
        >,
    ) {
        __split_buffer::<ParameterizedTestSuiteInfoInstantiationInfoParameterizedMemoryProtectionTestWithSignalHandling>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferInstantiationInfo_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferInstantiationInfo_16) {
        SplitBufferInstantiationInfo_16::destroy_2::<()>(this)
    }
}

impl rt::Destroy for SplitBufferInstantiationInfo_17 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferInstantiationInfo_17) {
        SplitBufferInstantiationInfo_17::destroy_2::<()>(this)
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

impl rt::Destroy for __split_buffer<Global<Module>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Global<Module>>) {
        __split_buffer::<Global<Module>>::destroy_2::<()>(this)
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

impl rt::Destroy for __split_buffer<Handle<string::String>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Handle<string::String>>) {
        __split_buffer::<Handle<string::String>>::destroy(this)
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

impl rt::Destroy for SplitBufferPtrAllocator<*mut *mut FrameStateDescriptor> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferPtrAllocator<*mut *mut FrameStateDescriptor>) {
        SplitBufferPtrAllocator::<*mut *mut FrameStateDescriptor>::destroy(this)
    }
}

impl rt::Destroy for SplitBufferPtrAllocator<*mut *mut Instruction> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferPtrAllocator<*mut *mut Instruction>) {
        SplitBufferPtrAllocator::<*mut *mut Instruction>::destroy(this)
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

impl rt::Destroy for __split_buffer<PersistentMap_2<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PersistentMap_2<i32>>) {
        __split_buffer::<PersistentMap_2<i32>>::destroy(this)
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

impl rt::Destroy for SplitBufferStackEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferStackEntry) { SplitBufferStackEntry::destroy(this) }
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

impl rt::Destroy for __split_buffer<type_canonicalization_fuzztest::Module> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<type_canonicalization_fuzztest::Module>) {
        __split_buffer::<type_canonicalization_fuzztest::Module>::destroy_2::<()>(this)
    }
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

impl __split_buffer<CopyableAny> {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_copyable_any(
        this: *mut Self,
        mut __first: __wrap_iter<*const CopyableAny>,
        __n: usize,
    ) {
        rt::scoped!(
            SplitBufferConstructTransactionCopyableAny,
            tx = SplitBufferConstructTransactionCopyableAny::new(
                this,
                SplitBufferSizeLayoutCopyableAnyAllocator::end(this as *mut SplitBufferSizeLayoutCopyableAnyAllocator),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<CopyableAny>>::construct_allocator_ref_6::<
                CopyableAny,
                *const CopyableAny,
                false,
            >(
                *SplitBufferSizeLayoutCopyableAnyAllocator::__get_allocator(
                    this as *mut SplitBufferSizeLayoutCopyableAnyAllocator,
                ),
                tx.__pos,
                __first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*const CopyableAny>::inc(&raw mut __first);
        }
    }
}

impl SplitBufferStringView {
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
                SplitBufferSizeLayoutStringViewAllocator::end(this as *mut SplitBufferSizeLayoutStringViewAllocator),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<AllocatorStringViewBasicStringView>::construct_string_view(
                *SplitBufferSizeLayoutStringViewAllocator::__get_allocator(
                    this as *mut SplitBufferSizeLayoutStringViewAllocator,
                ),
                tx.__pos,
                *__first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*mut raw_view>::inc_2(&raw mut __first);
        }
    }
}

impl SplitBufferZoneIntAllocator {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        Self::clear(this);
        if !SplitBufferSizeLayoutZoneIntAllocator::__front_cap(this as *mut SplitBufferSizeLayoutZoneIntAllocator)
            .is_null()
        {}
    }
}

impl __split_buffer<u8> {
    #[inline]
    pub unsafe fn emplace_back_u8(this: *mut Self, __args: *const u8) {
        let mut end = SplitBufferSizeLayoutWasmType::end(this as *mut SplitBufferSizeLayoutWasmType);
        if SplitBufferSizeLayoutWasmType::__back_spare(this as *const SplitBufferSizeLayoutWasmType) == 0 {
            if SplitBufferSizeLayoutWasmType::__front_spare(this as *const SplitBufferSizeLayoutWasmType) > 0 {
                let mut d =
                    SplitBufferSizeLayoutWasmType::__front_spare(this as *const SplitBufferSizeLayoutWasmType) as isize;
                d = d.wrapping_add(1) / 2;
                end = move_ptr_3::<u8>(
                    SplitBufferSizeLayoutWasmType::begin(this as *mut SplitBufferSizeLayoutWasmType),
                    end,
                    SplitBufferSizeLayoutWasmType::begin(this as *mut SplitBufferSizeLayoutWasmType)
                        .offset(d.wrapping_neg()),
                );
                SplitBufferSizeLayoutWasmType::__set_valid_range(
                    this as *mut SplitBufferSizeLayoutWasmType,
                    SplitBufferSizeLayoutWasmType::begin(this as *mut SplitBufferSizeLayoutWasmType)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(SplitBufferSizeLayoutWasmType::capacity(this as *const SplitBufferSizeLayoutWasmType))
                    .max(1);
                rt::object!(
                    t = Self::construct_usize(
                        c,
                        c / 4,
                        *SplitBufferSizeLayoutWasmType::__get_allocator(this as *mut SplitBufferSizeLayoutWasmType)
                    )
                );
                Self::__construct_at_end_ptr(
                    t,
                    move_iterator::<*mut u8>::new(SplitBufferSizeLayoutWasmType::begin(
                        this as *mut SplitBufferSizeLayoutWasmType,
                    )),
                    move_iterator::<*mut u8>::new(end),
                );
                SplitBufferSizeLayoutWasmType::__swap_without_allocator(
                    this as *mut SplitBufferSizeLayoutWasmType,
                    t as *mut SplitBufferSizeLayoutWasmType,
                );
            }
        }
        allocator_traits::<allocator<u8>>::construct_ref_3::<allocator<u8>, u8>(
            *SplitBufferSizeLayoutWasmType::__get_allocator(this as *mut SplitBufferSizeLayoutWasmType),
            end,
            *__args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutWasmType::__set_sentinel(this as *mut SplitBufferSizeLayoutWasmType, end);
    }
}

impl __split_buffer<ValType> {
    #[inline]
    pub unsafe fn emplace_back_val_type(this: *mut Self, __args: *mut ValType) {
        let mut end = SplitBufferSizeLayoutValType::end(this as *mut SplitBufferSizeLayoutValType);
        if SplitBufferSizeLayoutValType::__back_spare(this as *const SplitBufferSizeLayoutValType) == 0 {
            if SplitBufferSizeLayoutValType::__front_spare(this as *const SplitBufferSizeLayoutValType) > 0 {
                let mut d =
                    SplitBufferSizeLayoutValType::__front_spare(this as *const SplitBufferSizeLayoutValType) as isize;
                d = d.wrapping_add(1) / 2;
                end = algorithm::move_::<*mut ValType, *mut ValType, 0>(
                    SplitBufferSizeLayoutValType::begin(this as *mut SplitBufferSizeLayoutValType),
                    end,
                    SplitBufferSizeLayoutValType::begin(this as *mut SplitBufferSizeLayoutValType)
                        .offset(d.wrapping_neg()),
                );
                SplitBufferSizeLayoutValType::__set_valid_range(
                    this as *mut SplitBufferSizeLayoutValType,
                    SplitBufferSizeLayoutValType::begin(this as *mut SplitBufferSizeLayoutValType)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(SplitBufferSizeLayoutValType::capacity(this as *const SplitBufferSizeLayoutValType))
                    .max(1);
                rt::object!(
                    t = Self::construct(
                        c,
                        c / 4,
                        *SplitBufferSizeLayoutValType::__get_allocator(this as *mut SplitBufferSizeLayoutValType)
                    )
                );
                Self::__construct_at_end_ptr_ptr_move_iterator(
                    t,
                    move_iterator::<*mut ValType>::new(SplitBufferSizeLayoutValType::begin(
                        this as *mut SplitBufferSizeLayoutValType,
                    )),
                    move_iterator::<*mut ValType>::new(end),
                );
                SplitBufferSizeLayoutValType::__swap_without_allocator(
                    this as *mut SplitBufferSizeLayoutValType,
                    t as *mut SplitBufferSizeLayoutValType,
                );
            }
        }
        allocator_traits::<allocator<ValType>>::construct_ref_5::<allocator<ValType>, ValType>(
            *SplitBufferSizeLayoutValType::__get_allocator(this as *mut SplitBufferSizeLayoutValType),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutValType::__set_sentinel(this as *mut SplitBufferSizeLayoutValType, end);
    }
}
