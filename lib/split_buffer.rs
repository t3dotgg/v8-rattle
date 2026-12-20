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
    AssignMove, Destroy, DriverActionSpec, EdgeSpec, New, SourceModuleSpec, StmtSpec, SyntheticModuleKind,
};
use crate::experimental::redline::base::json_parser::{ConstructCopy, JsonValue};
use crate::experimental::redline::core_::builder::{JsType, KnownKey, PrivateName};
use crate::experimental::redline::core_::tunable::Tunable;
use crate::lib::algorithm::{move_, move_backward, move_backward_ptr_ptr, move_ptr, move_ptr_2, move_ptr_3, move_ptr_ptr};
use crate::lib::array::array;
use crate::lib::iterator::{Deref, Inc_2, __wrap_iter, distance, move_iterator};
use crate::lib::list::{
    ListElementOfImplCorpusTypeAllocator, ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
    ListElementOfImplCorpusTypeTupleAllocatorU8, ListI32Allocator, ListI8TupleAllocator, ListU8TupleAllocator,
    ListU8TupleListTupleAllocator, list,
};
use crate::lib::map::{MapI32I32PairAllocator, __map_iterator};
use crate::lib::memory::{
    AllocatorDestroyRangeReverse, AllocatorStringViewBasicStringView, AllocatorUsizePairPtr,
    AllocatorUsizePairStrUsize, Construct_3, UniquePtrI8Array, UniquePtrIdleTask, UniquePtrTask,
    UniquePtrU32U32DefaultDelete, UniquePtrU8ArrayU8, __allocate_at_least_ref, __allocate_at_least_ref_allocator,
    __allocate_at_least_ref_allocator_2, __allocation_result, __uninitialized_allocator_relocate,
    __uninitialized_allocator_relocate_allocator, __uninitialized_allocator_relocate_allocator_2,
    __uninitialized_allocator_relocate_allocator_3, __uninitialized_allocator_relocate_allocator_4,
    __uninitialized_allocator_relocate_allocator_5, __uninitialized_allocator_relocate_allocator_6,
    __uninitialized_allocator_relocate_allocator_7, __uninitialized_allocator_relocate_allocator_8,
    __uninitialized_allocator_relocate_list_allocator, __uninitialized_allocator_relocate_list_allocator_2,
    __uninitialized_allocator_relocate_list_tuple_allocator, __uninitialized_allocator_relocate_pair_allocator,
    allocator, allocator_traits, default_delete, shared_ptr, unique_ptr, weak_ptr,
};
use crate::lib::optional::{optional, optional_2};
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::tuple::{
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8, TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
    TupleElementOfImplCorpusTypeListU8, TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
    TupleElementOfImplCorpusTypeU8U8, TupleI32Array, TupleI32I32Tuple, TupleI32U8U8, TupleI32U8U8Allocator,
    TupleStringBasicStringString, TupleU32U32U32, tuple, tuple_2,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{
    PairFn, PairStringBasicStringConstF64, PairStringBasicStringConstStringBasicStringConst,
    PairStringBasicStringJsonValue, PairStringViewBasicStringViewBool, PairStringViewBasicStringViewConstI32,
    PairU32ConstString, PairU8SpanU8, __exception_guard_exceptions, pair, swap_ref,
};
use crate::lib::vector::{
    VectorElementOfImplCorpusTypeAllocator, VectorI32Allocator, VectorIsizeAllocator, VectorStringAllocator,
    VectorU16Allocator, VectorWasmType,
};
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::platform::platform::SharedLibraryAddress;
use crate::src::base::platform::platform_linux::MemoryRegion;
use crate::src::base::unique_array::UniqueArray;
use crate::src::common::code_memory_access::{Allocate, Deallocate};
use crate::src::common::globals::{HeapObjectReferenceType, WasmCodePointer};
use crate::src::handles::handles::{DirectHandleUnchecked, Handle};
use crate::src::sandbox::segmented_table::{SegmentedTableBaseSegmentBase, SegmentedTableSegment};
use crate::src::torque::instructions::DefinitionLocation;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "benchmarks")]
use crate::lib::memory::UniquePtrBenchmark;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporterRun;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::Statistics;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CacheInfo;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner;
#[cfg(feature = "builtins")]
use crate::lib::memory::{UniquePtrBlock, UniquePtrCodeAssemblerLabel, UniquePtrHandler};
#[cfg(feature = "cctest")]
use crate::lib::memory::{UniquePtrApiTestFuzzer, UniquePtrMockTraceObject};
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::RegisterThreadedTest;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_disasm_regex_helper::SymbolVectorElem;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_lockers::JoinableThread;
#[cfg(feature = "debug_helper")]
use crate::lib::memory::{UniquePtrObjectProperty, UniquePtrStructProperty};
#[cfg(feature = "debug_helper")]
use crate::tools::debug_helper::debug_helper::{ObjectProperty, StructProperty};
#[cfg(feature = "debug_helper")]
use crate::tools::debug_helper::get_object_properties::TypedObject;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::{BuilderSlot, MemberSlot, Variable};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::component::Component;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::environment::{
    BuiltinFunction, BuiltinGlobal, BuiltinType, DiscoveredApi, DiscoveredMember, DiscoveredSignatureEntry, EnumList,
    OptionsBag,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::Program;
#[cfg(feature = "redline")]
use crate::experimental::redline::corpus::corpus::RarityStateEntry;
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::stages::CaptureTrigger;
#[cfg(feature = "redline")]
use crate::experimental::redline::exec::coverage::{CoverageMapRegion, WatchRun};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::arena::{ArenaDestructor, ArenaSegment};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{
    Expression, Identifier, Node, Statement, SwitchCase, TemplateElement, VariableDeclarator,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::parser::ParserFunctionState;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::printer::NodeSpan;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::{AnnexBFunction, Binding, PendingReference, Scope};
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::api_generators::{HostObject, Param};
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::codegen::BooleanMethodCallCandidate;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generator::{GenContext, Generator};
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generators::{GenReturnOverrideAccessor, GenReturnOverrideReceiver};
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::members::ClassMemberPlanMember;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::values_generators::ViewInfo;
#[cfg(feature = "redline")]
use crate::experimental::redline::minimizer::minimizer::{ExpressionSimplifierSlot, Reducer};
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::explore::ExploreProbe;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::mutator::Mutator;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::probing::Hit;
#[cfg(feature = "redline")]
use crate::lib::memory::{UniquePtrGenerator, UniquePtrMutator, UniquePtrReducer, UniquePtrWorker};
#[cfg(feature = "redline")]
use crate::lib::utility::PairStringViewBasicStringViewExpression;
#[cfg(feature = "redline")]
use crate::lib::vector::{VectorArgSpec, VectorExpressionPtrAllocator, VectorStatementPtrAllocator};
#[cfg(feature = "shell")]
use crate::lib::memory::UniquePtrSerializationData;
#[cfg(feature = "shell")]
use crate::lib::tree::TreeIteratorModuleStringPairValueType;
#[cfg(feature = "shell")]
use crate::lib::tuple::TupleMessage;
#[cfg(feature = "shell")]
use crate::lib::utility::PairStringGlobal;
#[cfg(feature = "shell")]
use crate::src::d8::async_hooks_wrapper::{AsyncContext, AsyncHooksWrap};
#[cfg(feature = "testing")]
use crate::lib::filesystem::path;
#[cfg(feature = "testing")]
use crate::lib::memory::{UniquePtrSetupGlobalTask, UniquePtrWasmFunctionCompiler};
#[cfg(feature = "testing")]
use crate::lib::variant::VariantPrintSymbol;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ExpectationBase;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Environment, TestEventListener, TestInfo, TestProperty, TestSuite,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher, MatcherDescriberInterface, MatcherString, MatcherUseCounterFeature,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParameterizedTestSuiteInfoBase, ParameterizedTestSuiteInfoInstantiationInfo,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest_internal::TraceInfo;
#[cfg(feature = "testing")]
use crate::tools::wasm::module_inspector::InstructionStatisticsEntry;
#[cfg(feature = "tests")]
use crate::test_::common::collector::CollectorChunk;
#[cfg(feature = "torque_base")]
use crate::lib::map::MapJsonValue;
#[cfg(feature = "torque_base")]
use crate::lib::memory::{
    UniquePtrAggregateType, UniquePtrAstNode, UniquePtrBitFieldStructType, UniquePtrDeclarable,
    UniquePtrInstanceTypeTree, UniquePtrLocalLabel, UniquePtrLocalValue, UniquePtrNamespace, UniquePtrRule,
    UniquePtrSymbol, UniquePtrType, __uninitialized_allocator_relocate_allocator_10,
    __uninitialized_allocator_relocate_allocator_9,
};
#[cfg(feature = "torque_base")]
use crate::lib::utility::{PairGenericCallable, PairStringBasicStringConstJsonValue};
#[cfg(feature = "torque_base")]
use crate::lib::vector::VectorDeclarationPtrAllocator;
#[cfg(feature = "torque_base")]
use crate::src::torque::{cfg, declarable, implementation_visitor};
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{
    Annotation, BitFieldDeclaration, ClassFieldExpression, ConditionalAnnotation, Declaration, EnumDescription,
    EnumDescriptionEntry, GenericParameter, LabelAndTypes, NameAndExpression, NameAndTypeExpression,
    StructFieldExpression, TryHandler, TypeExpression, TypeswitchCase,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::cpp_builder::FunctionParameter;
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{
    Builtin, Declarable, ExternMacro, GenericCallable, GenericType, Macro, Method, Namespace, RuntimeFunction,
    TorqueMacro, TypeAlias, TypeConstraint,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::{Item, MatchedInput, ParseResult, Symbol};
#[cfg(feature = "torque_base")]
use crate::src::torque::global_context::KytheInlineMetadata;
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::LocalLabel;
#[cfg(feature = "torque_base")]
use crate::src::torque::instructions::Instruction;
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::json;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{SourceId, SourcePosition};
#[cfg(feature = "torque_base")]
use crate::src::torque::torque_parser::EnumEntry;
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{
    AggregateType, BitField, BuiltinPointerType, ClassType, Field, LabelDeclaration, ObjectSlotKind, Signature, Type,
    TypeChecker, VisitResult,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::utils::TorqueMessage;
#[cfg(feature = "unittests")]
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
#[cfg(feature = "unittests")]
use crate::include::cppgc::member::BasicMemberGCedConstUntracedMemberTag;
#[cfg(feature = "unittests")]
use crate::include::cppgc::persistent::BasicPersistent240;
#[cfg(feature = "unittests")]
use crate::lib::absl::functional::any_invocable::AnyInvocable;
#[cfg(feature = "unittests")]
use crate::lib::absl::functional::internal::any_invocable::{CoreImplStringView, Impl_2};
#[cfg(feature = "unittests")]
use crate::lib::json::value::Value;
#[cfg(feature = "unittests")]
use crate::lib::list::{
    ListCopyableAny, ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator, ListI8VariantTupleAllocator, ListString,
    ListVariant,
};
#[cfg(feature = "unittests")]
use crate::lib::memory::{
    AllocatorStringDictionaryEntry, SharedPtrTestInfo, SharedPtrTestInfo_10, SharedPtrTestInfo_11,
    SharedPtrTestInfo_12, SharedPtrTestInfo_13, SharedPtrTestInfo_14, SharedPtrTestInfo_15, SharedPtrTestInfo_16,
    SharedPtrTestInfo_17, SharedPtrTestInfo_2, SharedPtrTestInfo_3, SharedPtrTestInfo_4, SharedPtrTestInfo_5,
    SharedPtrTestInfo_6, SharedPtrTestInfo_7, SharedPtrTestInfo_8, SharedPtrTestInfo_9,
    UniquePtrConcurrentAllocationThread, UniquePtrDeserializeThread, UniquePtrIdentityMapOnClientThread,
    UniquePtrInfiniteLooperThread, UniquePtrIsolateAllocatingThread, UniquePtrLargeObjectConcurrentAllocationThread,
    UniquePtrMergeThread, UniquePtrSharedFixedArrayAllocationThread, UniquePtrSharedLargeOldSpaceAllocationThread,
    UniquePtrSharedMapSpaceAllocationThread, UniquePtrSharedOldSpaceAllocationThread,
    UniquePtrSharedTrustedLargeObjectSpaceAllocationThread, UniquePtrSharedTrustedSpaceAllocationThread,
    UniquePtrTrustedToSharedTrustedPointerOnClient, __uninitialized_allocator_relocate_matcher_allocator,
};
#[cfg(feature = "unittests")]
use crate::lib::optional::OptionalMoveBaseASTNode;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    TupleBoolElementOfImplCorpusType, TupleBoolValueType, TupleCopyableAnyASTNode_2,
    TupleCopyableAnyCopyableAnyCopyableAny_2, TupleCopyableAnyCopyableAnyTupleCopyableAny,
    TupleCopyableAnyCopyableAny_2, TupleCopyableAnyElementOfImplCorpusType_2, TupleCopyableAnyStringBasicString,
    TupleCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeCopyableAny_2, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType, TupleMachineRepresentationTuple,
    TupleSharedFlagStrongAliasValueType,
};
#[cfg(feature = "unittests")]
use crate::lib::utility::{PairFn_3, PairStringBasicStringRegexp, PairU8SpanTestObject};
#[cfg(feature = "unittests")]
use crate::lib::variant::{
    VariantCopyableAny, VariantCopyableAnyListTuple, VariantI8U16, VariantI8U8,
    VariantTupleVariantTupleVariantTupleListTuple,
};
#[cfg(feature = "unittests")]
use crate::lib::vector::VectorRegexpDFAEdgeAllocator;
#[cfg(feature = "unittests")]
use crate::src::zone::zone_allocator::{
    RecyclingZoneAllocatorBoolSnapshotTableEntryPtr, RecyclingZoneAllocatorI32SnapshotTableEntryPtr,
    RecyclingZoneAllocatorSnapshotDataPtr, RecyclingZoneAllocatorSnapshotDataPtr_2,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::utils::random_number_generator_unittest::RandomNumberGeneratorTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::js_operator_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::backend::instruction_sequence_unittest::{BlockCompletion, LoopData};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::common_operator_unittest::{CommonSharedOperatorTest, SharedOperator};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::js_operator_unittest::JSSharedOperatorTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::machine_operator_unittest::MachineStoreOperatorTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::simplified_operator_unittest::{
    PureOperator, SimplifiedElementAccessOperatorTest, SimplifiedPureOperatorTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTestKeyDataTestTestBodyData, TestBodyKeyData,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::list::ListTuple;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::{
    VariantElementOfImplCorpusTypeTupleTuple, VariantElementOfImplCorpusTypeVariantTuple,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::execution::microtask_queue_unittest::{MicrotaskQueueTest, MicrotaskQueueTestConfig};
#[cfg(feature = "unittests")]
use crate::test_::unittests::flags::flag_definitions_unittest::{ExperimentalFlagImplicationTest, FlagAndName};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::allocation_unittest::TestAllocationSamplerAllocation;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::free_list_unittest::Block;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::EphemeronKey;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::global_handles_unittest::TracedReferenceWrapper;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::inner_pointer_resolution_unittest::ObjectRequest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::safepoint_unittest::{ParkedThread, RunningThread};
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::bytecode_generator_unittest::{BytecodeGeneratorTest, GoldenCase};
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::bytecode_register_optimizer_unittest::RegisterTransfer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::parser::scanner_streams_unittest::ChunkSourceChunk;
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{
    SnapshotScopeId, SnapshotSourceScopeData, VariableDefinition,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::sandbox::bytecode_verifier_unittest::BytecodeVerifierForbiddenRuntimeFunctionTest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::snapshot::serialize_unittest::InternalFieldData;
#[cfg(feature = "unittests")]
use crate::test_::unittests::strings::shared_strings_unittest::{OneByteResource, TwoByteResource};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::function_body_decoder_unittest::{
    FunctionBodyDecoderTestAtomicInvalid, FunctionBodyDecoderTestAtomicInvalidPacked,
    FunctionBodyDecoderTestAtomicRMWInvalid, FunctionBodyDecoderTestOnBothMemoryTypes, FunctionBodyDecoderTestTable64,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzBinopOp;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::trap_handler_native_unittest::{TrapHandlerStyle, TrapHandlerTest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, RecursionGroup, SubType, ValType};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_usecounters::{CompileType, WasmUseCounterTest};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFAEdge, RegexpDFAState, StateTransition,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::io::FilePathAndData;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImplInput};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParameterizedTestSuiteInfoInstantiationInfoLoopUnrollingAnalyzerPartialUnrollTest,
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
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::compile::Frag;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::dfa::DFAState;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::nfa::NFAThread;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::parse::{Frame, Splice};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::{Prefilter, PrefilterInfo};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTreeEntry;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prog::ProgInst;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::re2::RE2;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::{Regexp, RuneRange};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::walker::WalkState;
#[cfg(feature = "v8")]
use crate::experimental::redline::engine::amplifier::Rule;
#[cfg(feature = "v8")]
use crate::experimental::redline::engine::fuzzer::TargetFlagEntry;
#[cfg(feature = "v8")]
use crate::experimental::redline::generators::wasm_module::{WasmBuilderGlobal, WasmSignature};
#[cfg(feature = "v8")]
use crate::experimental::redline::mutators::explore::ExploreArg;
#[cfg(feature = "v8")]
use crate::gen_::src::inspector::protocol::Protocol::{ContainerState, DictionaryValue};
#[cfg(feature = "v8")]
use crate::include::{v8_primitive, v8_value};
#[cfg(feature = "v8")]
use crate::include::cppgc::heap_statistics::{ObjectStatsEntry, PageStatistics, SpaceStatistics};
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::pointer_policies::{
    StrongCrossThreadPersistentPolicy, StrongPersistentPolicy, WeakCrossThreadPersistentPolicy, WeakPersistentPolicy,
};
#[cfg(feature = "v8")]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(feature = "v8")]
use crate::include::v8_array_buffer::{ArrayBuffer, BackingStore, SharedArrayBuffer};
#[cfg(feature = "v8")]
use crate::include::v8_callbacks::line_info_t;
#[cfg(feature = "v8")]
use crate::include::v8_container::Array;
#[cfg(feature = "v8")]
use crate::include::v8_context::Context;
#[cfg(feature = "v8")]
use crate::include::v8_inspector::{V8StackFrame, V8StackTraceId, V8URLBreakpoint};
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::{Local, LocalUnchecked};
#[cfg(feature = "v8")]
use crate::include::v8_message::Message;
#[cfg(feature = "v8")]
use crate::include::v8_metrics::{
    GarbageCollectionFullMainThreadIncrementalMark, GarbageCollectionFullMainThreadIncrementalSweep, RecorderContextId,
    WasmModuleCompiled, WasmModuleDecoded, WasmModuleInstantiated,
};
#[cfg(feature = "v8")]
use crate::include::v8_object::Object;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::include::v8_primitive::String;
#[cfg(feature = "v8")]
use crate::include::v8_profiler::{
    AllocationProfileAllocation, AllocationProfileNode, AllocationProfileSample, CpuProfileDeoptFrame,
    CpuProfileDeoptInfo, CpuProfileNode, HeapStatsUpdate,
};
#[cfg(feature = "v8")]
use crate::include::v8_script::{FlexibleExternalSourceStreamChunk, Module};
#[cfg(feature = "v8")]
use crate::include::v8_snapshot::StartupData;
#[cfg(feature = "v8")]
use crate::include::v8_traced_handle::TracedReference;
#[cfg(feature = "v8")]
use crate::include::v8_unwinder::MemoryRange;
#[cfg(feature = "v8")]
use crate::include::v8_wasm::{CompiledWasmModule, WasmModuleObject};
#[cfg(feature = "v8")]
use crate::lib::memory::{
    AllocatorDefaultForegroundTaskRunnerNestabilityPairPtr, AllocatorI32PairPtr, AllocatorJSDispatchHandleStrongAlias,
    AllocatorSsubMatch, AllocatorTaggedImpl, AllocatorVariableProxy, UniquePtrAsyncCompileJob, UniquePtrBaseSpace,
    UniquePtrBlockVector, UniquePtrBreakLocation, UniquePtrCachedData, UniquePtrCallArgument, UniquePtrCallFrame,
    UniquePtrCallFrame_2, UniquePtrCollectGarbageCallback, UniquePtrCompilationEventCallback,
    UniquePtrConsumeCodeCacheTask, UniquePtrCoverageRange, UniquePtrCpuProfile, UniquePtrCustomSpaceBase,
    UniquePtrDebugSymbols, UniquePtrDelayedEventBase, UniquePtrDictionaryValue, UniquePtrDomain, UniquePtrDomain_2,
    UniquePtrEmbedderGraphNode, UniquePtrEntryPreview, UniquePtrEvacuator, UniquePtrFunctionCoverage,
    UniquePtrHeapSnapshot, UniquePtrInternalPropertyDescriptor, UniquePtrLocation, UniquePtrLocationRange,
    UniquePtrParallelItem, UniquePtrPersistentNode, UniquePtrPositionTickInfo, UniquePtrPrivatePropertyDescriptor,
    UniquePtrProfileNode, UniquePtrPropertyDescriptor_2, UniquePtrPropertyPreview, UniquePtrQueueImpl,
    UniquePtrRemoteObject_2, UniquePtrResolvedBreakpoint, UniquePtrSamplingHeapProfileNode,
    UniquePtrSamplingHeapProfileSample, UniquePtrScavenger, UniquePtrScope, UniquePtrScriptCoverage,
    UniquePtrScriptPosition, UniquePtrSearchMatch, UniquePtrSearchMatch_2, UniquePtrStackMemory, UniquePtrTaskState,
    UniquePtrTraceBufferChunk, UniquePtrTurbofanCompilationJob, UniquePtrUpdatingItem, UniquePtrV8ConsoleMessage,
    UniquePtrV8DebuggerScript, UniquePtrV8InspectorSessionInspectable, UniquePtrValue, UniquePtrWasmCode,
    UniquePtrWorkerThread,
};
#[cfg(feature = "v8")]
use crate::lib::regex::{__state, sub_match};
#[cfg(feature = "v8")]
use crate::lib::thread::thread;
#[cfg(feature = "v8")]
use crate::lib::tuple::TupleSlotType;
#[cfg(feature = "v8")]
use crate::lib::unordered_map::UnorderedMapMap;
#[cfg(feature = "v8")]
use crate::lib::utility::{
    PairAccessorPair, PairContextGlobalStr, PairFn_4, PairFn_5, PairJSDispatchHandleStrongAlias,
    PairLiteralClassLiteralProperty, PairLiteralObjectLiteralProperty, PairNativeModuleSharedPtr,
    PairObjectHandleObject, PairSharedFunctionInfoHandle, PairStringHandleConst, PairStringTagged,
    PairTaskRunnerSharedPtr, PairU32CallTargetVector, PairU32UnresolvedForwardRef, PairU32UnresolvedForwardRef_2,
    PairU8SpanDomainDispatcher,
};
#[cfg(feature = "v8")]
use crate::lib::variant::{
    VariantElementOfImplCorpusTypeElementOfImplCorpusType, VariantElementOfImplCorpusTypeI8, VariantFlag, VariantI32,
    VariantString, VariantTimedHistogramUpdate, VariantU32ElementOfImplCorpusType,
};
#[cfg(feature = "v8")]
use crate::lib::vector::{VectorDeserializationUnit, VectorPartAllocator, VectorValueTypeAllocator};
#[cfg(feature = "v8")]
use crate::src::api::api;
#[cfg(feature = "v8")]
use crate::src::api::api::FastIterateArrayEntry;
#[cfg(feature = "v8")]
use crate::src::ast::{ast, scopes, variables};
#[cfg(feature = "v8")]
use crate::src::ast::ast::{FunctionLiteral, VariableProxy};
#[cfg(feature = "v8")]
use crate::src::base::discriminated_union::DiscriminatedUnionExternalReferenceKind;
#[cfg(feature = "v8")]
use crate::src::base::hashmap_entry::TemplateHashMapEntryMap;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::base::vector::ConstVector;
#[cfg(feature = "v8")]
use crate::src::baseline::baseline_batch_compiler::BaselineCompilerTask;
#[cfg(feature = "v8")]
use crate::src::builtins::builtins_console::FormatterState;
#[cfg(feature = "v8")]
use crate::src::codegen::assembler::JumpInfo;
#[cfg(feature = "v8")]
use crate::src::codegen::background_merge_task::NewCompiledDataForCachedSfi;
#[cfg(feature = "v8")]
use crate::src::codegen::code_comments::CodeCommentEntry;
#[cfg(feature = "v8")]
use crate::src::codegen::compiler::{
    DeferredFinalizationJobData, FinalizeUnoptimizedCompilationData, TurbofanCompilationJob,
};
#[cfg(feature = "v8")]
use crate::src::codegen::jump_table_info::JumpTableInfoEntry;
#[cfg(feature = "v8")]
use crate::src::codegen::label::Label;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
#[cfg(feature = "v8")]
use crate::src::codegen::optimized_compilation_info::InlinedFunctionHolder;
#[cfg(feature = "v8")]
use crate::src::codegen::safepoint_table::CompressedEntry;
#[cfg(feature = "v8")]
use crate::src::codegen::source_position::SourcePositionInfo;
#[cfg(feature = "v8")]
use crate::src::codegen::source_position_table::PositionTableEntry;
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
#[cfg(feature = "v8")]
use crate::src::compiler::{node, turbofan_types};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::code_generator_impl::DeoptimizationExit;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, FrameStateDescriptor, InstructionOperand, LocationOperand, MoveOperands,
    RpoNumber,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::PendingAssessment;
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_analysis::LoopStackEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_graph_builder::{ExceptionHandler, IteratorsStates};
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::{CodeAssemblerLabel, CodeAssemblerParameterizedLabel};
#[cfg(feature = "v8")]
use crate::src::compiler::control_equivalence::DFSStackEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis::EffectGraphReducerNodeState;
#[cfg(feature = "v8")]
use crate::src::compiler::feedback_source::FeedbackSource;
#[cfg(feature = "v8")]
use crate::src::compiler::graph_reducer::GraphReducerNodeState;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Edge;
#[cfg(feature = "v8")]
use crate::src::compiler::operator::Operator;
#[cfg(feature = "v8")]
use crate::src::compiler::persistent_map::PersistentMap_2;
#[cfg(feature = "v8")]
use crate::src::compiler::raw_machine_assembler::MakeReschedulableLoopHeader;
#[cfg(feature = "v8")]
use crate::src::compiler::schedule::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_lowering::RepresentationSelectorNodeState;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_operator::ElementAccess;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::{graph, types, wasm_load_elimination_reducer};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{KeyData, MapMaskAndOr};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::VariableData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry, SnapshotTableEntryNoKeyData, SnapshotTableSnapshotData,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::turbolev_graph_builder::GeneratorSplitEdge;
#[cfg(feature = "v8")]
use crate::src::compiler::zone_stats::StatsScope;
#[cfg(feature = "v8")]
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcherJob;
#[cfg(feature = "v8")]
use crate::src::d8::d8::{BundlePart, ExecutionItem, Realm};
#[cfg(feature = "v8")]
use crate::src::debug::debug;
#[cfg(feature = "v8")]
use crate::src::debug::debug_coverage::{CoverageBlock, CoverageFunction, CoverageScript, SharedFunctionInfoAndCount};
#[cfg(feature = "v8")]
use crate::src::debug::debug_evaluate::ContextChainElement;
#[cfg(feature = "v8")]
use crate::src::debug::debug_interface::{ScopeIteratorScopeType, Script, WasmScriptDebugSymbols};
#[cfg(feature = "v8")]
use crate::src::debug::interface_types::{BreakLocation, Location};
#[cfg(feature = "v8")]
use crate::src::deoptimizer::deoptimizer::ValueToMaterialize;
#[cfg(feature = "v8")]
use crate::src::deoptimizer::translated_state::{ObjectPosition, TranslatedFrameIterator};
#[cfg(feature = "v8")]
use crate::src::diagnostics::objects_printer::StackTraceDebugDetails;
#[cfg(feature = "v8")]
use crate::src::execution::isolate;
#[cfg(feature = "v8")]
use crate::src::execution::local_isolate::LocalIsolate;
#[cfg(feature = "v8")]
use crate::src::execution::microtask_queue::MicrotaskQueue;
#[cfg(feature = "v8")]
use crate::src::flags::flags_impl::Flag;
#[cfg(feature = "v8")]
use crate::src::handles::global_handles::{GlobalHandlesNode, PendingPhantomCallback};
#[cfg(feature = "v8")]
use crate::src::handles::traced_handles::TracedNodeBlock;
#[cfg(feature = "v8")]
use crate::src::heap::normal_page;
#[cfg(feature = "v8")]
use crate::src::heap::allocation_observer::AllocationObserverCounter;
#[cfg(feature = "v8")]
use crate::src::heap::base::worklist::WorklistLocal;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::free_list::FreeListBlock;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, MoveListener};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::{BasePage, NormalPage};
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_space::NormalPageSpace;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizer;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::stats_collector::StatsCollectorAllocationObserver;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::sweeper::{SweepingOnMutatorThreadObserver, SweptPageState};
#[cfg(feature = "v8")]
use crate::src::heap::gc_callbacks::{GCCallbacksCallbackData, GCCallbacksInSafepointCallbackData};
#[cfg(feature = "v8")]
use crate::src::heap::heap::HeapObjectAllocationTracker;
#[cfg(feature = "v8")]
use crate::src::heap::large_page::LargePage;
#[cfg(feature = "v8")]
use crate::src::heap::mark_compact::{MigrationObserver, ParallelItem};
#[cfg(feature = "v8")]
use crate::src::heap::marking_worklist::ContextWorklistPair;
#[cfg(feature = "v8")]
use crate::src::heap::memory_pool::{PooledPage, PooledVirtualMemory};
#[cfg(feature = "v8")]
use crate::src::heap::minor_mark_sweep::MarkingItem;
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
use crate::src::heap::object_stats::ObjectStatsObjectData;
#[cfg(feature = "v8")]
use crate::src::heap::parallel_work_item::ParallelWorkItem;
#[cfg(feature = "v8")]
use crate::src::heap::read_only_spaces::{ExternalPointerRegistryEntry, ReadOnlyPage, TrustedPointerRegistryEntry};
#[cfg(feature = "v8")]
use crate::src::heap::safepoint::PerClientSafepointData;
#[cfg(feature = "v8")]
use crate::src::heap::scavenger::PinnedObjectEntry;
#[cfg(feature = "v8")]
use crate::src::heap::slot_set::TypedSlot;
#[cfg(feature = "v8")]
use crate::src::heap::sweeper::{ConcurrentMajorSweeper, ConcurrentMinorSweeper};
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_agent_impl::{CachedScript, DisassemblyChunk};
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_heap_profiler_agent_impl::HeapSnapshotTask;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_profiler_agent_impl::ProfileDescriptor;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_stack_trace_impl::AsyncStackTrace;
#[cfg(feature = "v8")]
use crate::src::inspector::value_mirror::{EntryMirror, InternalPropertyMirror, PrivatePropertyMirror, PropertyMirror};
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_register_optimizer::RegisterInfo;
#[cfg(feature = "v8")]
use crate::src::json::json_parser::JsonContinuation;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::{DefaultForegroundTaskRunnerNestability, DelayedEntry};
#[cfg(feature = "v8")]
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunnerWorkerThread;
#[cfg(feature = "v8")]
use crate::src::libsampler::sampler::Sampler;
#[cfg(feature = "v8")]
use crate::src::logging::code_events::LogEventListener;
#[cfg(feature = "v8")]
use crate::src::maglev::{maglev_basic_block, maglev_ir};
#[cfg(feature = "v8")]
use crate::src::maglev::hamt::IteratorStackEntry;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_gen_state::DeferredCodeInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::HandlerTableEntry;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{EagerDeoptInfo, LazyDeoptInfo, NodeBase, ValueNode, VirtualObject};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LoopUsedNodes;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range::Range;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_regalloc::SpillSlotInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::{backing_store, contexts, objects, script, string};
#[cfg(feature = "v8")]
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
#[cfg(feature = "v8")]
use crate::src::objects::bigint::BigInt;
#[cfg(feature = "v8")]
use crate::src::objects::bytecode_array::BytecodeArray;
#[cfg(feature = "v8")]
use crate::src::objects::code::Code;
#[cfg(feature = "v8")]
use crate::src::objects::contexts::NativeContext;
#[cfg(feature = "v8")]
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
#[cfg(feature = "v8")]
use crate::src::objects::elements_kind::ElementsKind;
#[cfg(feature = "v8")]
use crate::src::objects::feedback_cell::FeedbackCell;
#[cfg(feature = "v8")]
use crate::src::objects::feedback_vector::FeedbackVector;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_array::{FixedArray, WeakArrayList};
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::instruction_stream::InstructionStream;
#[cfg(feature = "v8")]
use crate::src::objects::intl_objects::NumberFormatSpan;
#[cfg(feature = "v8")]
use crate::src::objects::js_array::JSArray;
#[cfg(feature = "v8")]
use crate::src::objects::js_array_buffer::JSTypedArray;
#[cfg(feature = "v8")]
use crate::src::objects::js_date_time_format::{PatternData, PatternItem};
#[cfg(feature = "v8")]
use crate::src::objects::js_duration_format::Part;
#[cfg(feature = "v8")]
use crate::src::objects::js_function::JSFunction;
#[cfg(feature = "v8")]
use crate::src::objects::js_objects::{JSMessageObject, JSObject, JSReceiver};
#[cfg(feature = "v8")]
use crate::src::objects::js_promise::JSPromise;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::module::ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync;
#[cfg(feature = "v8")]
use crate::src::objects::name::Name;
#[cfg(feature = "v8")]
use crate::src::objects::property_details::PropertyDetails;
#[cfg(feature = "v8")]
use crate::src::objects::prototype_info::PrototypeInfo;
#[cfg(feature = "v8")]
use crate::src::objects::scope_info::ScopeInfo;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
#[cfg(feature = "v8")]
use crate::src::objects::slots::ExternalPointerSlot;
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::SourceTextModule;
#[cfg(feature = "v8")]
use crate::src::objects::string::InternalizedString;
#[cfg(feature = "v8")]
use crate::src::objects::struct_::AccessorPair;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
#[cfg(feature = "v8")]
use crate::src::objects::tagged_impl::TaggedImpl;
#[cfg(feature = "v8")]
use crate::src::objects::templates::FunctionTemplateInfo;
#[cfg(feature = "v8")]
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
#[cfg(feature = "v8")]
use crate::src::objects::union::UnionCppHeapExternalObject;
#[cfg(feature = "v8")]
use crate::src::parsing::parser::Parser;
#[cfg(feature = "v8")]
use crate::src::parsing::parser_base::DeclarationParsingResultDeclaration;
#[cfg(feature = "v8")]
use crate::src::parsing::preparser::PreParser;
#[cfg(feature = "v8")]
use crate::src::parsing::scanner_character_streams::{ChunkedStreamChunk, Utf8ExternalStreamingStreamChunk};
#[cfg(feature = "v8")]
use crate::src::parsing::token::TokenValue;
#[cfg(feature = "v8")]
use crate::src::profiler::allocation_tracker::{AllocationTraceNode, AllocationTrackerFunctionInfo};
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::{
    EmbedderGraphImplEdge, EntryInfo, EntrySourceLocation, HeapEntry, HeapGraphEdge, SourceScopeInfo, SourceScopeUse,
    TimeInterval,
};
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::{
    CodeEntry, CodeEntryAndPosition, CpuProfileSampleInfo, Position, ProfileNode, SourcePositionTuple,
};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_nodes;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_bytecode_peephole::{BytecodeArgument, BytecodeArgumentCheck, BytecodeArgumentMapping};
#[cfg(feature = "v8")]
use crate::src::runtime::runtime::FunctionId;
#[cfg(feature = "v8")]
use crate::src::runtime::runtime_object::PrivateMember;
#[cfg(feature = "v8")]
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::{ExternalPointerTableEntry, SegmentsIteratorStream};
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::snapshot::deserializer::UnresolvedForwardRef;
#[cfg(feature = "v8")]
use crate::src::snapshot::serializer::BackrefLocation;
#[cfg(feature = "v8")]
use crate::src::snapshot::serializer_deserializer::SerializeEmbedderFieldsCallback;
#[cfg(feature = "v8")]
use crate::src::snapshot::snapshot::SerializableContext;
#[cfg(feature = "v8")]
use crate::src::snapshot::snapshot_data::SnapshotData;
#[cfg(feature = "v8")]
use crate::src::snapshot::sort_builtins::{BuiltinDensitySlot, Cluster};
#[cfg(feature = "v8")]
use crate::src::tasks::cancelable_task::TryAbortResult;
#[cfg(feature = "v8")]
use crate::src::utils::allocation::VirtualMemory;
#[cfg(feature = "v8")]
use crate::src::utils::utils::FeedbackSlot;
#[cfg(feature = "v8")]
use crate::src::wasm::{wasm_debug, wasm_objects};
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilderEntryBuilder;
#[cfg(feature = "v8")]
use crate::src::wasm::function_compiler::{WasmCompilationResult, WasmCompilationUnit};
#[cfg(feature = "v8")]
use crate::src::wasm::fuzzing::random_module_generation::ExportData;
#[cfg(feature = "v8")]
use crate::src::wasm::inlining_tree::InliningTree;
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::{BigUnit, NonblockingPriorityUnit};
#[cfg(feature = "v8")]
use crate::src::wasm::module_decoder::CustomSectionOffset;
#[cfg(feature = "v8")]
use crate::src::wasm::streaming_decoder::SectionBuffer;
#[cfg(feature = "v8")]
use crate::src::wasm::string_builder_multiline::{LabelInfo, MultiLineStringBuilderLine};
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{CanonicalTypeIndex, ModuleTypeIndex, RefTypeKind, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::{CodeSpaceData, NativeModule, UnpublishedWasmCode, WasmCode};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_debug::{CachedDebuggingCode, EntryValue};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_disassembler_impl::OffsetsProviderRecGroup;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_engine::WeakScriptHandle;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::{
    AdaptiveMap, AddressType, TypeDefinition, WasmDataSegment, WasmElemSegment, WasmExport, WasmFunction, WasmGlobal,
    WasmImport, WasmMemory, WasmStringRefLiteral, WasmTable, WasmTag, WireBytesRef,
};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module_builder::WasmFunctionBuilder;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_objects::{WasmExportedFunction, WasmTagObject};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_serialization::DeserializationUnit;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_tracing::{GlobalTraceEntry, MemoryTraceEntry};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_value::WasmValue;
#[cfg(feature = "v8")]
use crate::src::wasm::well_known_imports::WellKnownImport;
#[cfg(feature = "v8")]
use crate::src::zone::zone::Zone;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{
    RecyclingZoneAllocator, RecyclingZoneAllocatorOpIndexSnapshotTableEntryPtr,
    RecyclingZoneAllocatorOpIndexSnapshotTableEntryPtr_2, RecyclingZoneAllocatorOpIndexSnapshotTableEntryPtr_3,
    RecyclingZoneAllocatorPendingAssessmentPtrPairPtr, RecyclingZoneAllocatorSnapshotDataPtr_3,
    RecyclingZoneAllocatorSnapshotDataPtr_4, RecyclingZoneAllocatorSnapshotDataPtr_5,
    RecyclingZoneAllocatorSnapshotDataPtr_6, RecyclingZoneAllocatorSnapshotDataPtr_7,
    RecyclingZoneAllocatorStoreObservabilitySnapshotTableEntryPtr,
    RecyclingZoneAllocatorValueNodePtrSnapshotTableEntryPtr, ZoneAllocator,
};
#[cfg(feature = "v8")]
use crate::src::zone::zone_segment::Segment;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::cbor::EnvelopeEncoder;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::error_support::ErrorSupportSegment;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::json::State;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_pointer_layout<_Tp> {
    pub __front_cap: *mut _Tp,
    pub __begin: *mut _Tp,
    pub __end: *mut _Tp,
    pub __back_cap: *mut _Tp,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SplitBufferPointerLayoutPtrRecyclingZoneAllocator<_Tp> {
    pub __front_cap: *mut _Tp,
    pub __begin: *mut _Tp,
    pub __end: *mut _Tp,
    pub __back_cap: *mut _Tp,
    pub __alloc: RecyclingZoneAllocator<_Tp>,
}

#[cfg(feature = "v8")]
pub type SplitBufferPointerLayoutPendingAssessment =
    SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut pair<*const PendingAssessment, i32>>;

#[cfg(feature = "v8")]
pub type SplitBufferPointerLayoutI32PairPtrAllocator = __split_buffer_pointer_layout<*mut pair<i32, V8StackTraceId>>;

pub type SplitBufferPointerLayoutUsize = __split_buffer_pointer_layout<*mut pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type SplitBufferPointerLayoutDefaultForegroundTaskRunnerNestability =
    __split_buffer_pointer_layout<*mut pair<DefaultForegroundTaskRunnerNestability, UniquePtrTask>>;

#[cfg(feature = "unittests")]
pub type SplitBufferPointerLayoutSnapshotData =
    SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type SplitBufferPointerLayoutSnapshotData_2 = SplitBufferPointerLayoutPtrRecyclingZoneAllocator<
    *mut SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferPointerLayoutSnapshotData_3 =
    SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type SplitBufferPointerLayoutSnapshotData_4 =
    SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type SplitBufferPointerLayoutSnapshotData_5 = SplitBufferPointerLayoutPtrRecyclingZoneAllocator<
    *mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferPointerLayoutSnapshotData_6 = SplitBufferPointerLayoutPtrRecyclingZoneAllocator<
    *mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferPointerLayoutSnapshotData_7 =
    SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>>;

#[cfg(feature = "unittests")]
pub type SplitBufferPointerLayoutBool =
    SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableEntry<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type SplitBufferPointerLayoutI32SnapshotTableEntryPtrRecyclingZoneAllocator =
    SplitBufferPointerLayoutPtrRecyclingZoneAllocator<
        *mut SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>,
    >;

#[cfg(feature = "v8")]
pub type SplitBufferPointerLayoutOpIndex =
    SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableEntry<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type SplitBufferPointerLayoutOpIndex_2 =
    SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableEntry<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type SplitBufferPointerLayoutOpIndex_3 = SplitBufferPointerLayoutPtrRecyclingZoneAllocator<
    *mut SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferPointerLayoutStoreObservability = SplitBufferPointerLayoutPtrRecyclingZoneAllocator<
    *mut SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferPointerLayoutValueNode =
    SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut SnapshotTableEntry<*mut ValueNode, ObjectField>>;

impl<T: Copy> __split_buffer_pointer_layout<*mut T> {
    /// Can't be defaulted due to _LIBCPP_COMPRESSED_PAIR not being an aggregate in C++03 and C++11.
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __front_cap: std::ptr::null_mut::<*mut T>(),
            __begin: std::ptr::null_mut::<*mut T>(),
            __end: std::ptr::null_mut::<*mut T>(),
            __back_cap: std::ptr::null_mut::<*mut T>(),
        }
    }

    #[inline]
    pub unsafe fn with_alloc(__alloc: allocator<*mut T>) -> Self {
        Self {
            __front_cap: std::ptr::null_mut::<*mut T>(),
            __begin: std::ptr::null_mut::<*mut T>(),
            __end: std::ptr::null_mut::<*mut T>(),
            __back_cap: std::ptr::null_mut::<*mut T>(),
        }
    }

    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut T { (*this).__front_cap }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut T { (*this).__begin }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const *mut T { (*this).__begin }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut T { (*this).__end }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).__end, (*this).__begin) as usize }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__begin == (*this).__end }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).__back_cap, (*this).__front_cap) as usize
    }

    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator<*mut T> {
        &raw mut (*this).__front_cap as *mut allocator<*mut T>
    }

    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut T) { (*this).__front_cap = __new_first; }

    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut T, __new_end: *mut *mut T) {
        (*this).__begin = __new_begin;
        (*this).__end = __new_end;
    }

    #[inline]
    pub unsafe fn __set_valid_range_usize(this: *mut Self, __new_begin: *mut *mut T, __new_size: usize) {
        (*this).__begin = __new_begin;
        (*this).__end = (*this).__begin.add(__new_size);
    }

    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut T) { (*this).__end = __new_end; }

    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) {
        (*this).__back_cap = (*this).__front_cap.add(__new_capacity);
    }

    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin, (*this).__front_cap) as usize
    }

    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize { rt::ptr_diff((*this).__back_cap, (*this).__end) as usize }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut T { (*this).__end.sub(1) }

    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        swap_ref::<*mut *mut T>(&raw mut (*this).__front_cap, &raw mut (*__other).__front_cap);
        swap_ref::<*mut *mut T>(&raw mut (*this).__begin, &raw mut (*__other).__begin);
        swap_ref::<*mut *mut T>(&raw mut (*this).__back_cap, &raw mut (*__other).__back_cap);
        swap_ref::<*mut *mut T>(&raw mut (*this).__end, &raw mut (*__other).__end);
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __other: *mut Self) {
        swap_ref::<*mut *mut T>(&raw mut (*this).__front_cap, &raw mut (*__other).__front_cap);
        swap_ref::<*mut *mut T>(&raw mut (*this).__begin, &raw mut (*__other).__begin);
        swap_ref::<*mut *mut T>(&raw mut (*this).__back_cap, &raw mut (*__other).__back_cap);
        swap_ref::<*mut *mut T>(&raw mut (*this).__end, &raw mut (*__other).__end);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T> {
    #[inline]
    pub unsafe fn new(__alloc: RecyclingZoneAllocator<*mut T>) -> Self {
        Self {
            __front_cap: std::ptr::null_mut::<*mut T>(),
            __begin: std::ptr::null_mut::<*mut T>(),
            __end: std::ptr::null_mut::<*mut T>(),
            __back_cap: std::ptr::null_mut::<*mut T>(),
            __alloc,
        }
    }

    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut T { (*this).__front_cap }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut T { (*this).__begin }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const *mut T { (*this).__begin }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut T { (*this).__end }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).__end, (*this).__begin) as usize }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__begin == (*this).__end }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).__back_cap, (*this).__front_cap) as usize
    }

    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut RecyclingZoneAllocator<*mut T> { &raw mut (*this).__alloc }

    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut T) { (*this).__front_cap = __new_first; }

    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut T, __new_end: *mut *mut T) {
        (*this).__begin = __new_begin;
        (*this).__end = __new_end;
    }

    #[inline]
    pub unsafe fn __set_valid_range_usize(this: *mut Self, __new_begin: *mut *mut T, __new_size: usize) {
        (*this).__begin = __new_begin;
        (*this).__end = (*this).__begin.add(__new_size);
    }

    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut T) { (*this).__end = __new_end; }

    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) {
        (*this).__back_cap = (*this).__front_cap.add(__new_capacity);
    }

    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin, (*this).__front_cap) as usize
    }

    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize { rt::ptr_diff((*this).__back_cap, (*this).__end) as usize }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut T { (*this).__end.sub(1) }

    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        swap_ref::<*mut *mut T>(&raw mut (*this).__front_cap, &raw mut (*__other).__front_cap);
        swap_ref::<*mut *mut T>(&raw mut (*this).__begin, &raw mut (*__other).__begin);
        swap_ref::<*mut *mut T>(&raw mut (*this).__back_cap, &raw mut (*__other).__back_cap);
        swap_ref::<*mut *mut T>(&raw mut (*this).__end, &raw mut (*__other).__end);
    }

    #[inline]
    pub unsafe fn __reset(this: *mut Self) {
        (*this).__front_cap = std::ptr::null_mut::<*mut T>();
        (*this).__begin = std::ptr::null_mut::<*mut T>();
        (*this).__end = std::ptr::null_mut::<*mut T>();
        (*this).__back_cap = std::ptr::null_mut::<*mut T>();
    }
}

pub trait SetSentinel<_Tp>: Sized {
    unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut _Tp);
}

impl<T: Copy> SetSentinel<*mut T> for __split_buffer_pointer_layout<*mut T> {
    #[inline(always)]
    unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut T) {
        __split_buffer_pointer_layout::<*mut T>::__set_sentinel(this, __new_end)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> SetSentinel<*mut T> for SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T> {
    #[inline(always)]
    unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut T) {
        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__set_sentinel(this, __new_end)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout<_SplitBuffer, _Tp> {
    pub __front_cap: *mut _Tp,
    pub __begin: *mut _Tp,
    pub __size: usize,
    pub __cap: usize,
    pub _of: std::marker::PhantomData<_SplitBuffer>,
}

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutChunkSourceChunk =
    __split_buffer_size_layout<__split_buffer<ChunkSourceChunk>, ChunkSourceChunk>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutGenReturnOverrideAccessor =
    __split_buffer_size_layout<__split_buffer<GenReturnOverrideAccessor>, GenReturnOverrideAccessor>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutBooleanMethodCallCandidate =
    __split_buffer_size_layout<__split_buffer<BooleanMethodCallCandidate>, BooleanMethodCallCandidate>;

#[cfg(feature = "cctest")]
pub type SplitBufferSizeLayoutDynamicScriptCompiledEvent =
    __split_buffer_size_layout<__split_buffer<DynamicScriptCompiledEvent>, DynamicScriptCompiledEvent>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutFastIterateArrayEntry =
    __split_buffer_size_layout<__split_buffer<FastIterateArrayEntry>, FastIterateArrayEntry>;

#[cfg(feature = "shell")]
pub type SplitBufferSizeLayoutExecutionItem = __split_buffer_size_layout<__split_buffer<ExecutionItem>, ExecutionItem>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutValueAllocator = __split_buffer_size_layout<__split_buffer<Value>, Value>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutLoopHeader =
    __split_buffer_size_layout<__split_buffer<MakeReschedulableLoopHeader>, MakeReschedulableLoopHeader>;

#[cfg(feature = "cctest")]
pub type SplitBufferSizeLayoutPersistentScriptData =
    __split_buffer_size_layout<__split_buffer<PersistentScriptData>, PersistentScriptData>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutGenReturnOverrideReceiver =
    __split_buffer_size_layout<__split_buffer<GenReturnOverrideReceiver>, GenReturnOverrideReceiver>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutStackTraceDebugDetails =
    __split_buffer_size_layout<__split_buffer<StackTraceDebugDetails>, StackTraceDebugDetails>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutFnAnyInvocableAllocator =
    __split_buffer_size_layout<SplitBufferFn, AnyInvocable<Impl_2<CoreImplStringView>>>;

#[cfg(feature = "benchmarks")]
pub type SplitBufferSizeLayoutBenchmarkReporterRun =
    __split_buffer_size_layout<__split_buffer<BenchmarkReporterRun>, BenchmarkReporterRun>;

#[cfg(feature = "benchmarks")]
pub type SplitBufferSizeLayoutCacheInfo = __split_buffer_size_layout<__split_buffer<CacheInfo>, CacheInfo>;

#[cfg(feature = "benchmarks")]
pub type SplitBufferSizeLayoutBenchmarkInstance =
    __split_buffer_size_layout<__split_buffer<BenchmarkInstance>, BenchmarkInstance>;

#[cfg(feature = "benchmarks")]
pub type SplitBufferSizeLayoutBenchmarkRunner =
    __split_buffer_size_layout<__split_buffer<BenchmarkRunner>, BenchmarkRunner>;

#[cfg(feature = "benchmarks")]
pub type SplitBufferSizeLayoutStatistics = __split_buffer_size_layout<__split_buffer<Statistics>, Statistics>;

pub type SplitBufferSizeLayoutI8PtrAllocator = __split_buffer_size_layout<__split_buffer<*mut i8>, *mut i8>;

pub type SplitBufferSizeLayoutI8Allocator = __split_buffer_size_layout<__split_buffer<i8>, i8>;

pub type SplitBufferSizeLayoutU16Allocator = __split_buffer_size_layout<__split_buffer<u16>, u16>;

#[cfg(feature = "cctest")]
pub type SplitBufferSizeLayoutRegisterThreadedTest =
    __split_buffer_size_layout<__split_buffer<*const RegisterThreadedTest>, *const RegisterThreadedTest>;

pub type SplitBufferSizeLayoutStrAllocator = __split_buffer_size_layout<__split_buffer<*const i8>, *const i8>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutHeapObjectHeaderPtrAllocator =
    __split_buffer_size_layout<__split_buffer<*const HeapObjectHeader>, *const HeapObjectHeader>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutViewInfoPtrAllocator =
    __split_buffer_size_layout<__split_buffer<*const ViewInfo>, *const ViewInfo>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutBuiltinGlobalPtrAllocator =
    __split_buffer_size_layout<__split_buffer<*const BuiltinGlobal>, *const BuiltinGlobal>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutComponent =
    __split_buffer_size_layout<__split_buffer<*const Component>, *const Component>;

pub type SplitBufferSizeLayoutKnownKeyPtrAllocator =
    __split_buffer_size_layout<__split_buffer<*const KnownKey>, *const KnownKey>;

pub type SplitBufferSizeLayoutPrivateNamePtrAllocator =
    __split_buffer_size_layout<__split_buffer<*const PrivateName>, *const PrivateName>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutProgram = __split_buffer_size_layout<__split_buffer<*const Program>, *const Program>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutVariablePtrAllocator =
    __split_buffer_size_layout<__split_buffer<*const Variable>, *const Variable>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutJsonObject =
    __split_buffer_size_layout<__split_buffer<*const MapJsonValue>, *const MapJsonValue>;

pub type SplitBufferSizeLayoutStringPtrAllocator =
    __split_buffer_size_layout<__split_buffer<*const basic_string<i8>>, *const basic_string<i8>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutMatcherDescriberInterface =
    __split_buffer_size_layout<__split_buffer<*const MatcherDescriberInterface>, *const MatcherDescriberInterface>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoPtrAllocator =
    __split_buffer_size_layout<__split_buffer<*const TestInfo>, *const TestInfo>;

#[cfg(feature = "testing")]
pub type SplitBufferSizeLayoutExpectationBasePtrAllocator =
    __split_buffer_size_layout<__split_buffer<*const ExpectationBase>, *const ExpectationBase>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCpuProfileNode =
    __split_buffer_size_layout<__split_buffer<*const CpuProfileNode>, *const CpuProfileNode>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutMapUnionHandleTemplateHashMapEntryPtrAllocator =
    __split_buffer_size_layout<__split_buffer<*const TemplateHashMapEntryMap>, *const TemplateHashMapEntryMap>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutSnapshotSourceScopeDataPtrAllocator =
    __split_buffer_size_layout<__split_buffer<*const SnapshotSourceScopeData>, *const SnapshotSourceScopeData>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutHeapGraphEdge =
    __split_buffer_size_layout<__split_buffer<*const HeapGraphEdge>, *const HeapGraphEdge>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutProfileNodePtrAllocator =
    __split_buffer_size_layout<__split_buffer<*const ProfileNode>, *const ProfileNode>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutOperator = __split_buffer_size_layout<__split_buffer<*const Operator>, *const Operator>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutNodeBase = __split_buffer_size_layout<__split_buffer<*const NodeBase>, *const NodeBase>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutVirtualObject =
    __split_buffer_size_layout<__split_buffer<*const VirtualObject>, *const VirtualObject>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutAggregateTypePtrAllocator =
    __split_buffer_size_layout<__split_buffer<*const AggregateType>, *const AggregateType>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutBuiltinPointerType =
    __split_buffer_size_layout<__split_buffer<*const BuiltinPointerType>, *const BuiltinPointerType>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutClassType =
    __split_buffer_size_layout<__split_buffer<*const ClassType>, *const ClassType>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutExternMacro =
    __split_buffer_size_layout<__split_buffer<*const ExternMacro>, *const ExternMacro>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutItemPtrAllocator = __split_buffer_size_layout<__split_buffer<*const Item>, *const Item>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutTypePtrAllocator = __split_buffer_size_layout<__split_buffer<*const Type>, *const Type>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutSubTypePtrAllocator =
    __split_buffer_size_layout<__split_buffer<*const SubType>, *const SubType>;

pub type SplitBufferSizeLayoutVoidPtrAllocator =
    __split_buffer_size_layout<__split_buffer<*const rt::c_void>, *const rt::c_void>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutObjectStatsEntry =
    __split_buffer_size_layout<__split_buffer<ObjectStatsEntry>, ObjectStatsEntry>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPageStatistics =
    __split_buffer_size_layout<__split_buffer<PageStatistics>, PageStatistics>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSpaceStatistics =
    __split_buffer_size_layout<__split_buffer<SpaceStatistics>, SpaceStatistics>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutBlockAllocator = __split_buffer_size_layout<__split_buffer<Block>, Block>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSweptPageState =
    __split_buffer_size_layout<__split_buffer<SweptPageState>, SweptPageState>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestAllocationSamplerAllocation =
    __split_buffer_size_layout<__split_buffer<TestAllocationSamplerAllocation>, TestAllocationSamplerAllocation>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBasePage = __split_buffer_size_layout<__split_buffer<*mut BasePage>, *mut BasePage>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutGCedBasicCrossThreadPersistentAllocatorStrongCrossThreadPersistentPolicy =
    __split_buffer_size_layout<
        SplitBufferGCedBasicCrossThreadPersistentAllocatorStrongCrossThreadPersistentPolicy,
        BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    >;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutGCedBasicCrossThreadPersistentAllocatorWeakCrossThreadPersistentPolicy =
    __split_buffer_size_layout<
        SplitBufferGCedBasicCrossThreadPersistentAllocatorWeakCrossThreadPersistentPolicy,
        BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    >;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutGCedBasicMemberAllocator = __split_buffer_size_layout<
    __split_buffer<BasicMemberGCedConstUntracedMemberTag>,
    BasicMemberGCedConstUntracedMemberTag,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutGCedBasicPersistentAllocatorStrongPersistentPolicy = __split_buffer_size_layout<
    SplitBufferGCedBasicPersistentAllocatorStrongPersistentPolicy,
    BasicPersistent<GCed, StrongPersistentPolicy>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutGCedBasicPersistentAllocatorWeakPersistentPolicy = __split_buffer_size_layout<
    SplitBufferGCedBasicPersistentAllocatorWeakPersistentPolicy,
    BasicPersistent<GCed, WeakPersistentPolicy>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutGCedBasicPersistentAllocatorGCed =
    __split_buffer_size_layout<__split_buffer<BasicPersistent240>, BasicPersistent240>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutEphemeronKey =
    __split_buffer_size_layout<SplitBufferEphemeronKey, BasicPersistent<EphemeronKey, StrongPersistentPolicy>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutMicrotaskQueue =
    __split_buffer_size_layout<SplitBufferMicrotaskQueue, BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutFreeListBlock = __split_buffer_size_layout<__split_buffer<FreeListBlock>, FreeListBlock>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutHeapBase = __split_buffer_size_layout<__split_buffer<*mut HeapBase>, *mut HeapBase>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutHeapObjectHeaderPtrAllocator_2 =
    __split_buffer_size_layout<__split_buffer<*mut HeapObjectHeader>, *mut HeapObjectHeader>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutMoveListener =
    __split_buffer_size_layout<__split_buffer<*mut MoveListener>, *mut MoveListener>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutNormalPage = __split_buffer_size_layout<__split_buffer<*mut NormalPage>, *mut NormalPage>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutNormalPageSpace =
    __split_buffer_size_layout<__split_buffer<*mut NormalPageSpace>, *mut NormalPageSpace>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPageMemoryRegion =
    __split_buffer_size_layout<__split_buffer<*mut PageMemoryRegion>, *mut PageMemoryRegion>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPreFinalizer = __split_buffer_size_layout<__split_buffer<PreFinalizer>, PreFinalizer>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutAllocationObserver = __split_buffer_size_layout<
    __split_buffer<*mut StatsCollectorAllocationObserver>,
    *mut StatsCollectorAllocationObserver,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSweepingOnMutatorThreadObserver = __split_buffer_size_layout<
    __split_buffer<*mut SweepingOnMutatorThreadObserver>,
    *mut SweepingOnMutatorThreadObserver,
>;

pub type SplitBufferSizeLayoutF64Allocator = __split_buffer_size_layout<__split_buffer<f64>, f64>;

pub type SplitBufferSizeLayoutF32 = __split_buffer_size_layout<__split_buffer<f32>, f32>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutCopyableAnyAllocator =
    __split_buffer_size_layout<__split_buffer<CopyableAny>, CopyableAny>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutStringDictionaryEntryAllocator =
    __split_buffer_size_layout<SplitBufferStringDictionaryEntryAllocator, DictionaryEntry<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutI32VectorDictionaryEntryAllocator = __split_buffer_size_layout<
    __split_buffer<DictionaryEntry<VectorI32Allocator>>,
    DictionaryEntry<VectorI32Allocator>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutU8VectorDictionaryEntryAllocator =
    __split_buffer_size_layout<__split_buffer<DictionaryEntry<VectorWasmType>>, DictionaryEntry<VectorWasmType>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutU16VectorDictionaryEntryAllocator = __split_buffer_size_layout<
    __split_buffer<DictionaryEntry<VectorU16Allocator>>,
    DictionaryEntry<VectorU16Allocator>,
>;

pub type SplitBufferSizeLayoutElementOfImplCorpusTypeAllocator =
    __split_buffer_size_layout<__split_buffer<ElementOfImplCorpusType>, ElementOfImplCorpusType>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutFilePathAndData =
    __split_buffer_size_layout<__split_buffer<FilePathAndData>, FilePathAndData>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutFuzzTestFuzzerImplInput =
    __split_buffer_size_layout<__split_buffer<FuzzTestFuzzerImplInput>, FuzzTestFuzzerImplInput>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutRegexpDFAEdgeAllocator =
    __split_buffer_size_layout<__split_buffer<RegexpDFAEdge>, RegexpDFAEdge>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutRegexpDFAState =
    __split_buffer_size_layout<__split_buffer<RegexpDFAState>, RegexpDFAState>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutStateTransition =
    __split_buffer_size_layout<__split_buffer<StateTransition>, StateTransition>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutASTNodePtrAllocator =
    __split_buffer_size_layout<__split_buffer<*mut ASTNode>, *mut ASTNode>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutASTNodeAllocator = __split_buffer_size_layout<__split_buffer<ASTNode>, ASTNode>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutIRObject = __split_buffer_size_layout<__split_buffer<IRObject>, IRObject>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWorklistLocal =
    __split_buffer_size_layout<SplitBufferWorklistLocal, WorklistLocal<TaggedHeapObject, 64>>;

pub type SplitBufferSizeLayoutLocale = __split_buffer_size_layout<__split_buffer<Locale>, Locale>;

pub type SplitBufferSizeLayoutUnicodeString = __split_buffer_size_layout<__split_buffer<UnicodeString>, UnicodeString>;

pub type SplitBufferSizeLayoutI32Allocator = __split_buffer_size_layout<__split_buffer<i32>, i32>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_2<_Tp, _Allocator> {
    pub __front_cap: *mut _Tp,
    pub __begin: *mut _Tp,
    pub __size: usize,
    pub __cap: usize,
    pub __alloc: _Allocator,
}

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutI32RecyclingZoneAllocator =
    __split_buffer_size_layout_2<i32, RecyclingZoneAllocator<i32>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutZoneIntAllocator = __split_buffer_size_layout_2<i32, ZoneAllocator<i32>>;

pub type SplitBufferSizeLayoutIsizeAllocator = __split_buffer_size_layout<__split_buffer<isize>, isize>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutFrame = __split_buffer_size_layout<__split_buffer<Frame>, Frame>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutPrefilter = __split_buffer_size_layout<__split_buffer<*mut Prefilter>, *mut Prefilter>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutPrefilterTreeEntry =
    __split_buffer_size_layout<__split_buffer<PrefilterTreeEntry>, PrefilterTreeEntry>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutProgInst = __split_buffer_size_layout<__split_buffer<ProgInst>, ProgInst>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutRE2 = __split_buffer_size_layout<__split_buffer<*mut RE2>, *mut RE2>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutRegexp = __split_buffer_size_layout<__split_buffer<*mut Regexp>, *mut Regexp>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutRuneRange = __split_buffer_size_layout<__split_buffer<RuneRange>, RuneRange>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutSplice = __split_buffer_size_layout<__split_buffer<Splice>, Splice>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutExpressionSimplifierSlot =
    __split_buffer_size_layout<__split_buffer<ExpressionSimplifierSlot>, ExpressionSimplifierSlot>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutHit = __split_buffer_size_layout<__split_buffer<Hit>, Hit>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutHostObject = __split_buffer_size_layout<__split_buffer<HostObject>, HostObject>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutParam = __split_buffer_size_layout<__split_buffer<Param>, Param>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutRarityStateEntry =
    __split_buffer_size_layout<__split_buffer<RarityStateEntry>, RarityStateEntry>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutRuleAllocator = __split_buffer_size_layout<__split_buffer<Rule>, Rule>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutViewInfoAllocator = __split_buffer_size_layout<__split_buffer<ViewInfo>, ViewInfo>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutWasmBuilderGlobal =
    __split_buffer_size_layout<__split_buffer<WasmBuilderGlobal>, WasmBuilderGlobal>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutMemberSlot = __split_buffer_size_layout<__split_buffer<MemberSlot>, MemberSlot>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutBuilderSlotAllocator =
    __split_buffer_size_layout<__split_buffer<BuilderSlot>, BuilderSlot>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutBuiltinFunction =
    __split_buffer_size_layout<__split_buffer<BuiltinFunction>, BuiltinFunction>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutBuiltinGlobalAllocator =
    __split_buffer_size_layout<__split_buffer<BuiltinGlobal>, BuiltinGlobal>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutBuiltinType = __split_buffer_size_layout<__split_buffer<BuiltinType>, BuiltinType>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutCaptureTrigger =
    __split_buffer_size_layout<__split_buffer<CaptureTrigger>, CaptureTrigger>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutClassMemberPlanMember =
    __split_buffer_size_layout<__split_buffer<ClassMemberPlanMember>, ClassMemberPlanMember>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutCoverageMapRegion =
    __split_buffer_size_layout<__split_buffer<CoverageMapRegion>, CoverageMapRegion>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutWatchRun = __split_buffer_size_layout<__split_buffer<WatchRun>, WatchRun>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutDiscoveredApi = __split_buffer_size_layout<__split_buffer<DiscoveredApi>, DiscoveredApi>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutDiscoveredMember =
    __split_buffer_size_layout<__split_buffer<DiscoveredMember>, DiscoveredMember>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutEnumList = __split_buffer_size_layout<__split_buffer<EnumList>, EnumList>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutDiscoveredSignatureEntry =
    __split_buffer_size_layout<__split_buffer<DiscoveredSignatureEntry>, DiscoveredSignatureEntry>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutExploreArg = __split_buffer_size_layout<__split_buffer<ExploreArg>, ExploreArg>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutExploreProbe = __split_buffer_size_layout<__split_buffer<ExploreProbe>, ExploreProbe>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutTargetFlagEntry =
    __split_buffer_size_layout<__split_buffer<TargetFlagEntry>, TargetFlagEntry>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutGenContext = __split_buffer_size_layout<__split_buffer<GenContext>, GenContext>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutGeneratorPtrAllocator =
    __split_buffer_size_layout<__split_buffer<*mut Generator>, *mut Generator>;

pub type SplitBufferSizeLayoutJsType = __split_buffer_size_layout<__split_buffer<JsType>, JsType>;

pub type SplitBufferSizeLayoutJsonValue = __split_buffer_size_layout<__split_buffer<JsonValue>, JsonValue>;

pub type SplitBufferSizeLayoutKnownKeyAllocator = __split_buffer_size_layout<__split_buffer<KnownKey>, KnownKey>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutMutatorPtrAllocator =
    __split_buffer_size_layout<__split_buffer<*mut Mutator>, *mut Mutator>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutOptionsBag = __split_buffer_size_layout<__split_buffer<OptionsBag>, OptionsBag>;

pub type SplitBufferSizeLayoutPrivateNameAllocator =
    __split_buffer_size_layout<__split_buffer<PrivateName>, PrivateName>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutReducerPtrAllocator =
    __split_buffer_size_layout<__split_buffer<*mut Reducer>, *mut Reducer>;

pub type SplitBufferSizeLayoutTunable = __split_buffer_size_layout<__split_buffer<*mut Tunable>, *mut Tunable>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutVariableAllocator = __split_buffer_size_layout<__split_buffer<Variable>, Variable>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutWasmSignature = __split_buffer_size_layout<__split_buffer<WasmSignature>, WasmSignature>;

pub type SplitBufferSizeLayoutWasmType = __split_buffer_size_layout<__split_buffer<u8>, u8>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutArenaDestructor =
    __split_buffer_size_layout<__split_buffer<ArenaDestructor>, ArenaDestructor>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutArenaSegment = __split_buffer_size_layout<__split_buffer<ArenaSegment>, ArenaSegment>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutBinding = __split_buffer_size_layout<__split_buffer<*mut Binding>, *mut Binding>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutExpressionPtrAllocator =
    __split_buffer_size_layout<__split_buffer<*mut Expression>, *mut Expression>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutIdentifier = __split_buffer_size_layout<__split_buffer<*mut Identifier>, *mut Identifier>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutNodePtrAllocator = __split_buffer_size_layout<__split_buffer<*mut Node>, *mut Node>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutNodeSpan = __split_buffer_size_layout<__split_buffer<NodeSpan>, NodeSpan>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutFunctionState =
    __split_buffer_size_layout<__split_buffer<ParserFunctionState>, ParserFunctionState>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutScopePtrAllocator = __split_buffer_size_layout<__split_buffer<*mut Scope>, *mut Scope>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutAnnexBFunction =
    __split_buffer_size_layout<__split_buffer<AnnexBFunction>, AnnexBFunction>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutPendingReference =
    __split_buffer_size_layout<__split_buffer<PendingReference>, PendingReference>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutStatementPtrAllocator =
    __split_buffer_size_layout<__split_buffer<*mut Statement>, *mut Statement>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutSwitchCase = __split_buffer_size_layout<__split_buffer<*mut SwitchCase>, *mut SwitchCase>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutTemplateElement =
    __split_buffer_size_layout<__split_buffer<*mut TemplateElement>, *mut TemplateElement>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutVariableDeclarator =
    __split_buffer_size_layout<__split_buffer<*mut VariableDeclarator>, *mut VariableDeclarator>;

pub type SplitBufferSizeLayoutI16 = __split_buffer_size_layout<__split_buffer<i16>, i16>;

#[cfg(feature = "shell")]
pub type SplitBufferSizeLayoutStringPairValueTypeTreeIteratorMapIteratorAllocator = __split_buffer_size_layout<
    __split_buffer<__map_iterator<TreeIteratorModuleStringPairValueType>>,
    __map_iterator<TreeIteratorModuleStringPairValueType>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutI8StateAllocator = __split_buffer_size_layout<__split_buffer<__state>, __state>;

pub type SplitBufferSizeLayoutI32ArrayAllocator =
    __split_buffer_size_layout<SplitBufferI32ArrayAllocator, array<i32, 4>>;

pub type SplitBufferSizeLayoutU8ArrayAllocator = __split_buffer_size_layout<SplitBufferU8ArrayAllocator, array<u8, 16>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCsubMatch =
    __split_buffer_size_layout<__split_buffer<sub_match<*const i8>>, sub_match<*const i8>>;

#[cfg(feature = "testing")]
pub type SplitBufferSizeLayoutPath = __split_buffer_size_layout<__split_buffer<path>, path>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutCopyableAnyListAllocator =
    __split_buffer_size_layout<__split_buffer<ListCopyableAny>, ListCopyableAny>;

pub type SplitBufferSizeLayoutElementOfImplCorpusTypeListAllocator = __split_buffer_size_layout<
    __split_buffer<ListElementOfImplCorpusTypeAllocator>,
    ListElementOfImplCorpusTypeAllocator,
>;

pub type SplitBufferSizeLayoutI32ListAllocator =
    __split_buffer_size_layout<__split_buffer<ListI32Allocator>, ListI32Allocator>;

pub type SplitBufferSizeLayoutI8TupleListAllocator =
    __split_buffer_size_layout<__split_buffer<ListI8TupleAllocator>, ListI8TupleAllocator>;

pub type SplitBufferSizeLayoutElementOfImplCorpusTypeTupleListAllocatorElementOfImplCorpusType =
    __split_buffer_size_layout<
        __split_buffer<ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType>,
        ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
    >;

pub type SplitBufferSizeLayoutElementOfImplCorpusTypeTupleListAllocatorU8 = __split_buffer_size_layout<
    __split_buffer<ListElementOfImplCorpusTypeTupleAllocatorU8>,
    ListElementOfImplCorpusTypeTupleAllocatorU8,
>;

pub type SplitBufferSizeLayoutU8TupleListTupleListAllocator =
    __split_buffer_size_layout<__split_buffer<ListU8TupleListTupleAllocator>, ListU8TupleListTupleAllocator>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutStringTupleListAllocator =
    __split_buffer_size_layout<__split_buffer<ListString>, ListString>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutI8VariantTupleListAllocator =
    __split_buffer_size_layout<__split_buffer<ListI8VariantTupleAllocator>, ListI8VariantTupleAllocator>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeTupleVariantTupleListAllocator = __split_buffer_size_layout<
    __split_buffer<ListElementOfImplCorpusTypeTupleVariantTupleAllocator>,
    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTupleListTupleVariantTupleListAllocator =
    __split_buffer_size_layout<__split_buffer<ListVariant>, ListVariant>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTupleVariantTupleVariantTupleListAllocator = __split_buffer_size_layout<
    __split_buffer<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
>;

pub type SplitBufferSizeLayoutU8TupleListAllocator =
    __split_buffer_size_layout<__split_buffer<ListU8TupleAllocator>, ListU8TupleAllocator>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutVariantTupleListTupleVariantListAllocator =
    __split_buffer_size_layout<__split_buffer<ListTuple>, ListTuple>;

pub type SplitBufferSizeLayoutI32MapAllocator =
    __split_buffer_size_layout<__split_buffer<MapI32I32PairAllocator>, MapI32I32PairAllocator>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutTypePtrOptionalAllocator =
    __split_buffer_size_layout<__split_buffer<optional<*const Type>>, optional<*const Type>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutASTNodeOptionalAllocator =
    __split_buffer_size_layout<SplitBufferASTNode, optional_2<ASTNode, OptionalMoveBaseASTNode>>;

pub type SplitBufferSizeLayoutI8PairAllocator = __split_buffer_size_layout<SplitBufferI8PairAllocator, pair<i8, i8>>;

pub type SplitBufferSizeLayoutStrPairAllocator = __split_buffer_size_layout<SplitBufferStr, pair<*const i8, i32>>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutBuiltinGlobalPtrPairAllocator =
    __split_buffer_size_layout<SplitBufferBuiltinGlobal, pair<*const BuiltinGlobal, *const BuiltinFunction>>;

pub type SplitBufferSizeLayoutVoidPtrPairAllocator =
    __split_buffer_size_layout<SplitBufferVoid, pair<*const rt::c_void, *const rt::c_void>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutHeapObjectHeaderPtrPairAllocator =
    __split_buffer_size_layout<SplitBufferHeapObjectHeader, pair<*mut HeapObjectHeader, bool>>;

pub type SplitBufferSizeLayoutF64PairAllocator = __split_buffer_size_layout<SplitBufferF64, pair<f64, usize>>;

pub type SplitBufferSizeLayoutI32PairAllocatorI32 =
    __split_buffer_size_layout<SplitBufferI32PairAllocatorI32, pair<i32, i32>>;

pub type SplitBufferSizeLayoutI32PairAllocatorUsize =
    __split_buffer_size_layout<SplitBufferI32PairAllocatorUsize, pair<i32, usize>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutI32PairAllocatorLabel =
    __split_buffer_size_layout<SplitBufferI32PairAllocatorLabel, pair<i32, *mut Label>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutI32PairAllocatorValueNode =
    __split_buffer_size_layout<SplitBufferI32PairAllocatorValueNode, pair<i32, *mut ValueNode>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutI32PairAllocatorString16 =
    __split_buffer_size_layout<SplitBufferI32PairAllocatorString16, pair<i32, String16>>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutBuilderSlotPairAllocator =
    __split_buffer_size_layout<SplitBufferBuilderSlot, pair<BuilderSlot, *mut Statement>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutTaskRunner =
    __split_buffer_size_layout<__split_buffer<PairTaskRunnerSharedPtr>, PairTaskRunnerSharedPtr>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutNativeModuleSharedPtrPairAllocator =
    __split_buffer_size_layout<__split_buffer<PairNativeModuleSharedPtr>, PairNativeModuleSharedPtr>;

pub type SplitBufferSizeLayoutU8SpanPairAllocatorU8 =
    __split_buffer_size_layout<__split_buffer<PairU8SpanU8>, PairU8SpanU8>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutU8SpanPairAllocatorTestObject =
    __split_buffer_size_layout<__split_buffer<PairU8SpanTestObject>, PairU8SpanTestObject>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutU8SpanPairAllocatorDomainDispatcher =
    __split_buffer_size_layout<__split_buffer<PairU8SpanDomainDispatcher>, PairU8SpanDomainDispatcher>;

pub type SplitBufferSizeLayoutStringPairAllocatorF64 =
    __split_buffer_size_layout<__split_buffer<PairStringBasicStringConstF64>, PairStringBasicStringConstF64>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutStringPairAllocatorRegexp =
    __split_buffer_size_layout<__split_buffer<PairStringBasicStringRegexp>, PairStringBasicStringRegexp>;

pub type SplitBufferSizeLayoutStringPairAllocatorJsonValue =
    __split_buffer_size_layout<__split_buffer<PairStringBasicStringJsonValue>, PairStringBasicStringJsonValue>;

pub type SplitBufferSizeLayoutStringPairAllocatorString = __split_buffer_size_layout<
    __split_buffer<PairStringBasicStringConstStringBasicStringConst>,
    PairStringBasicStringConstStringBasicStringConst,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutStringPairAllocatorJsonValue_2 = __split_buffer_size_layout<
    __split_buffer<PairStringBasicStringConstJsonValue>,
    PairStringBasicStringConstJsonValue,
>;

pub type SplitBufferSizeLayoutStringViewPairAllocatorBool =
    __split_buffer_size_layout<__split_buffer<PairStringViewBasicStringViewBool>, PairStringViewBasicStringViewBool>;

pub type SplitBufferSizeLayoutStringViewPairAllocatorI32 = __split_buffer_size_layout<
    __split_buffer<PairStringViewBasicStringViewConstI32>,
    PairStringViewBasicStringViewConstI32,
>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutStringViewPairAllocatorExpression = __split_buffer_size_layout<
    __split_buffer<PairStringViewBasicStringViewExpression>,
    PairStringViewBasicStringViewExpression,
>;

pub type SplitBufferSizeLayoutU32PairAllocatorF64 =
    __split_buffer_size_layout<SplitBufferU32PairAllocatorF64, pair<u32, f64>>;

pub type SplitBufferSizeLayoutU32PairAllocatorString =
    __split_buffer_size_layout<__split_buffer<PairU32ConstString>, PairU32ConstString>;

pub type SplitBufferSizeLayoutU32PairAllocatorU8 =
    __split_buffer_size_layout<SplitBufferU32PairAllocatorU8, pair<u32, u8>>;

pub type SplitBufferSizeLayoutU32PairAllocatorU32 =
    __split_buffer_size_layout<SplitBufferU32PairAllocatorU32, pair<u32, u32>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutU32PairAllocatorCallTargetVector =
    __split_buffer_size_layout<__split_buffer<PairU32CallTargetVector>, PairU32CallTargetVector>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutU32PairAllocatorUnresolvedForwardRef =
    __split_buffer_size_layout<__split_buffer<PairU32UnresolvedForwardRef>, PairU32UnresolvedForwardRef>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutU32PairAllocatorUnresolvedForwardRef_2 =
    __split_buffer_size_layout<__split_buffer<PairU32UnresolvedForwardRef_2>, PairU32UnresolvedForwardRef_2>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutU32PairAllocatorWellKnownImport =
    __split_buffer_size_layout<SplitBufferU32PairAllocatorWellKnownImport, pair<u32, WellKnownImport>>;

pub type SplitBufferSizeLayoutFnPairAllocator = __split_buffer_size_layout<__split_buffer<PairFn>, PairFn>;

pub type SplitBufferSizeLayoutUsizePairAllocatorStr =
    __split_buffer_size_layout<SplitBufferUsizePairAllocatorStr, pair<usize, *const i8>>;

pub type SplitBufferSizeLayoutUsizePairAllocatorI32 =
    __split_buffer_size_layout<SplitBufferUsizePairAllocatorI32, pair<usize, i32>>;

pub type SplitBufferSizeLayoutUsizePairAllocatorU32 =
    __split_buffer_size_layout<SplitBufferUsizePairAllocatorU32, pair<usize, u32>>;

pub type SplitBufferSizeLayoutUsizePairAllocatorUsize =
    __split_buffer_size_layout<SplitBufferUsizePairAllocatorUsize, pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutUsizePairAllocatorNormalPage =
    __split_buffer_size_layout<SplitBufferUsizePairAllocatorNormalPage, pair<usize, *mut normal_page::NormalPage>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutContextGlobalPairAllocator =
    __split_buffer_size_layout<__split_buffer<PairContextGlobalStr>, PairContextGlobalStr>;

#[cfg(feature = "shell")]
pub type SplitBufferSizeLayoutStringGlobalPairAllocator =
    __split_buffer_size_layout<__split_buffer<PairStringGlobal>, PairStringGlobal>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutJSDispatchHandlePairAllocator =
    __split_buffer_size_layout<__split_buffer<PairJSDispatchHandleStrongAlias>, PairJSDispatchHandleStrongAlias>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutGlobalHandlesNodePtrPairAllocator =
    __split_buffer_size_layout<SplitBufferGlobalHandlesNode, pair<*mut GlobalHandlesNode, PendingPhantomCallback>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutAccessorPairHandlePairAllocator =
    __split_buffer_size_layout<__split_buffer<PairAccessorPair>, PairAccessorPair>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutObjectHandlePairAllocator =
    __split_buffer_size_layout<__split_buffer<PairObjectHandleObject>, PairObjectHandleObject>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSharedFunctionInfoHandlePairAllocator =
    __split_buffer_size_layout<__split_buffer<PairSharedFunctionInfoHandle>, PairSharedFunctionInfoHandle>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutStringHandlePairAllocator =
    __split_buffer_size_layout<__split_buffer<PairStringHandleConst>, PairStringHandleConst>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutLiteralClassLiteralProperty =
    __split_buffer_size_layout<__split_buffer<PairLiteralClassLiteralProperty>, PairLiteralClassLiteralProperty>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutLiteralObjectLiteralProperty =
    __split_buffer_size_layout<__split_buffer<PairLiteralObjectLiteralProperty>, PairLiteralObjectLiteralProperty>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutParallelWorkItem =
    __split_buffer_size_layout<SplitBufferParallelWorkItem, pair<ParallelWorkItem, *mut MutablePage>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutVariablePtrPairAllocator =
    __split_buffer_size_layout<SplitBufferVariable, pair<*mut variables::Variable, *mut variables::Variable>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutVariableProxy =
    __split_buffer_size_layout<SplitBufferVariableProxy, pair<*mut VariableProxy, i32>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutLocationOperand =
    __split_buffer_size_layout<SplitBufferLocationOperand, pair<LocationOperand, LocationOperand>>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutGenericCallablePtrPairAllocator =
    __split_buffer_size_layout<__split_buffer<PairGenericCallable>, PairGenericCallable>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutSourcePositionPairAllocator =
    __split_buffer_size_layout<SplitBufferSourcePosition, pair<SourcePosition, SourcePosition>>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutTorqueMacro =
    __split_buffer_size_layout<SplitBufferTorqueMacro, pair<*mut TorqueMacro, SourceId>>;

#[cfg(feature = "testing")]
pub type SplitBufferSizeLayoutWasmValuePairAllocator =
    __split_buffer_size_layout<SplitBufferWasmValue, pair<WasmValue, WasmValue>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutString16PairAllocator =
    __split_buffer_size_layout<SplitBufferString16, pair<String16, UniquePtrDictionaryValue>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutFnPairAllocator_2 = __split_buffer_size_layout<__split_buffer<PairFn_3>, PairFn_3>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutFnPairAllocator_3 = __split_buffer_size_layout<__split_buffer<PairFn_4>, PairFn_4>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutFnPairAllocator_4 = __split_buffer_size_layout<__split_buffer<PairFn_5>, PairFn_5>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutProgramPtr =
    __split_buffer_size_layout<SplitBufferProgramPtr, shared_ptr<Program, *const Program>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutExpectationBaseSharedPtrAllocator =
    __split_buffer_size_layout<__split_buffer<shared_ptr<ExpectationBase>>, shared_ptr<ExpectationBase>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator =
    __split_buffer_size_layout<__split_buffer<SharedPtrTestInfo>, SharedPtrTestInfo>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_2 =
    __split_buffer_size_layout<__split_buffer<SharedPtrTestInfo_2>, SharedPtrTestInfo_2>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_3 =
    __split_buffer_size_layout<__split_buffer<SharedPtrTestInfo_3>, SharedPtrTestInfo_3>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_4 =
    __split_buffer_size_layout<__split_buffer<SharedPtrTestInfo_4>, SharedPtrTestInfo_4>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_5 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoSlotConstraintTest>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfoSlotConstraintTest>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_6 =
    __split_buffer_size_layout<__split_buffer<SharedPtrTestInfo_5>, SharedPtrTestInfo_5>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_7 =
    __split_buffer_size_layout<__split_buffer<SharedPtrTestInfo_6>, SharedPtrTestInfo_6>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_8 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoMachineLoadOperatorTest>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfoMachineLoadOperatorTest>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_9 =
    __split_buffer_size_layout<__split_buffer<SharedPtrTestInfo_7>, SharedPtrTestInfo_7>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_10 =
    __split_buffer_size_layout<__split_buffer<SharedPtrTestInfo_8>, SharedPtrTestInfo_8>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_11 =
    __split_buffer_size_layout<__split_buffer<SharedPtrTestInfo_9>, SharedPtrTestInfo_9>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_12 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoLoopUnrollingAnalyzerSmallLoopTest>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfoLoopUnrollingAnalyzerSmallLoopTest>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_13 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoLoopUnrollingAnalyzerPartialUnrollTest>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfoLoopUnrollingAnalyzerPartialUnrollTest>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_14 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoMachineType>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfoMachineType>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_15 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorChangeUint32ToUint64Test>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorChangeUint32ToUint64Test>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_16 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorChangeInt32ToInt64Test>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorChangeInt32ToInt64Test>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_17 = __split_buffer_size_layout<
    __split_buffer<
        shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorElidedChangeUint32ToUint64Test>,
    >,
    shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorElidedChangeUint32ToUint64Test>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_18 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorMemoryAccessTest>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorMemoryAccessTest>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_19 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorAddSub128Test>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorAddSub128Test>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_20 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorSIMDArchShuffleTest>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorSIMDArchShuffleTest>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_21 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorBranchIfOverflowTest>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorBranchIfOverflowTest>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_22 = __split_buffer_size_layout<
    __split_buffer<
        shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest>,
    >,
    shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_23 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorSIMDSwizzleConstantTest>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfoTurboshaftInstructionSelectorSIMDSwizzleConstantTest>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_24 =
    __split_buffer_size_layout<__split_buffer<SharedPtrTestInfo_10>, SharedPtrTestInfo_10>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_25 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoSourcePositionTest>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfoSourcePositionTest>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_26 =
    __split_buffer_size_layout<__split_buffer<SharedPtrTestInfo_11>, SharedPtrTestInfo_11>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_27 =
    __split_buffer_size_layout<__split_buffer<SharedPtrTestInfo_12>, SharedPtrTestInfo_12>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_28 =
    __split_buffer_size_layout<__split_buffer<SharedPtrTestInfo_13>, SharedPtrTestInfo_13>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_29 =
    __split_buffer_size_layout<__split_buffer<SharedPtrTestInfo_14>, SharedPtrTestInfo_14>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_30 =
    __split_buffer_size_layout<__split_buffer<SharedPtrTestInfo_15>, SharedPtrTestInfo_15>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_31 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<ParameterizedTestSuiteInfoTestInfoParameterizedMemoryProtectionTestWithSignalHandling>>,
    shared_ptr<ParameterizedTestSuiteInfoTestInfoParameterizedMemoryProtectionTestWithSignalHandling>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_32 =
    __split_buffer_size_layout<__split_buffer<SharedPtrTestInfo_16>, SharedPtrTestInfo_16>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTestInfoSharedPtrAllocator_33 =
    __split_buffer_size_layout<__split_buffer<SharedPtrTestInfo_17>, SharedPtrTestInfo_17>;

#[cfg(feature = "shell")]
pub type SplitBufferSizeLayoutAsyncHooksWrap =
    __split_buffer_size_layout<__split_buffer<shared_ptr<AsyncHooksWrap>>, shared_ptr<AsyncHooksWrap>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBackingStore =
    __split_buffer_size_layout<__split_buffer<shared_ptr<BackingStore>>, shared_ptr<BackingStore>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutValueGlobalSharedPtrAllocator =
    __split_buffer_size_layout<SplitBufferValue, shared_ptr<Global<v8_value::Value>>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBackingStore_2 = __split_buffer_size_layout<
    __split_buffer<shared_ptr<backing_store::BackingStore>>,
    shared_ptr<backing_store::BackingStore>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutNativeModuleSharedPtrAllocator =
    __split_buffer_size_layout<__split_buffer<shared_ptr<NativeModule>>, shared_ptr<NativeModule>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSectionBuffer =
    __split_buffer_size_layout<__split_buffer<shared_ptr<SectionBuffer>>, shared_ptr<SectionBuffer>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutAsyncStackTrace =
    __split_buffer_size_layout<__split_buffer<shared_ptr<AsyncStackTrace>>, shared_ptr<AsyncStackTrace>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutV8DebuggerScriptSharedPtrAllocator =
    __split_buffer_size_layout<__split_buffer<shared_ptr<V8DebuggerScript>>, shared_ptr<V8DebuggerScript>>;

pub type SplitBufferSizeLayoutI8SpanAllocator =
    __split_buffer_size_layout<SplitBufferI8SpanAllocator, span<i8, *const i8>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSsubMatch =
    __split_buffer_size_layout<SplitBufferSsubMatch, sub_match<__wrap_iter<*const i8>>>;

pub type SplitBufferSizeLayoutStringAllocator =
    __split_buffer_size_layout<__split_buffer<basic_string<i8>>, basic_string<i8>>;

pub type SplitBufferSizeLayoutStringViewAllocator =
    __split_buffer_size_layout<SplitBufferStringView, basic_string_view<i8, CharTraitsI8>>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutThread = __split_buffer_size_layout<__split_buffer<thread>, thread>;

pub type SplitBufferSizeLayoutBool = __split_buffer_size_layout<__split_buffer<tuple<bool>>, tuple<bool>>;

pub type SplitBufferSizeLayoutI8TupleAllocator = __split_buffer_size_layout<__split_buffer<tuple<i8>>, tuple<i8>>;

pub type SplitBufferSizeLayoutF64TupleAllocator = __split_buffer_size_layout<__split_buffer<tuple<f64>>, tuple<f64>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutCopyableAnyTupleAllocatorCopyableAnyCopyableAny = __split_buffer_size_layout<
    __split_buffer<TupleCopyableAnyCopyableAnyCopyableAny_2>,
    TupleCopyableAnyCopyableAnyCopyableAny_2,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutCopyableAnyTupleAllocatorCopyableAnyTuple =
    __split_buffer_size_layout<__split_buffer<TupleCopyableAnyCopyableAny_2>, TupleCopyableAnyCopyableAny_2>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutCopyableAnyTupleAllocatorCopyableAnyCopyableAnyTuple =
    __split_buffer_size_layout<SplitBufferCopyableAnyTupleAllocator, tuple_2<CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutCopyableAnyTupleAllocator =
    __split_buffer_size_layout<__split_buffer<tuple<CopyableAny>>, tuple<CopyableAny>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny =
    __split_buffer_size_layout<
        __split_buffer<TupleCopyableAnyElementOfImplCorpusType_2>,
        TupleCopyableAnyElementOfImplCorpusType_2,
    >;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyCopyableAny = __split_buffer_size_layout<
    SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny,
    tuple_2<ElementOfImplCorpusType, CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorCopyableAnyElementOfImplCorpusType =
    __split_buffer_size_layout<
        __split_buffer<TupleElementOfImplCorpusTypeCopyableAny_2>,
        TupleElementOfImplCorpusTypeCopyableAny_2,
    >;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32ElementOfImplCorpusType =
    __split_buffer_size_layout<
        __split_buffer<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    >;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorU8Array = __split_buffer_size_layout<
    __split_buffer<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
>;

pub type SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType = __split_buffer_size_layout<
    __split_buffer<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2>,
    TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
>;

pub type SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorU8ElementOfImplCorpusType =
    __split_buffer_size_layout<__split_buffer<TupleElementOfImplCorpusTypeU8U8>, TupleElementOfImplCorpusTypeU8U8>;

pub type SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleElementOfImplCorpusType =
    __split_buffer_size_layout<
        __split_buffer<TupleElementOfImplCorpusTypeElementOfImplCorpusType_3>,
        TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
    >;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorI32CopyableAny =
    __split_buffer_size_layout<__split_buffer<TupleCopyableAnyTupleCopyableAny>, TupleCopyableAnyTupleCopyableAny>;

pub type SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocatorU8U8 = __split_buffer_size_layout<
    SplitBufferElementOfImplCorpusTypeTupleAllocatorU8,
    tuple_2<ElementOfImplCorpusType, u8>,
>;

pub type SplitBufferSizeLayoutElementOfImplCorpusTypeTupleAllocator =
    __split_buffer_size_layout<__split_buffer<tuple<usize>>, tuple<usize>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutASTNodeTupleAllocator =
    __split_buffer_size_layout<__split_buffer<TupleCopyableAnyASTNode_2>, TupleCopyableAnyASTNode_2>;

pub type SplitBufferSizeLayoutI32TupleAllocatorI32Tuple =
    __split_buffer_size_layout<__split_buffer<TupleI32I32Tuple>, TupleI32I32Tuple>;

pub type SplitBufferSizeLayoutI32TupleAllocatorI32 =
    __split_buffer_size_layout<__split_buffer<TupleI32U8U8>, TupleI32U8U8>;

pub type SplitBufferSizeLayoutI32TupleAllocatorU8 =
    __split_buffer_size_layout<__split_buffer<TupleI32U8U8Allocator>, TupleI32U8U8Allocator>;

pub type SplitBufferSizeLayoutI32TupleAllocator = __split_buffer_size_layout<__split_buffer<tuple<i32>>, tuple<i32>>;

pub type SplitBufferSizeLayoutI32ArrayTupleAllocator =
    __split_buffer_size_layout<__split_buffer<TupleI32Array>, TupleI32Array>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutCopyableAnyListTupleAllocator =
    __split_buffer_size_layout<__split_buffer<tuple<ListCopyableAny>>, tuple<ListCopyableAny>>;

pub type SplitBufferSizeLayoutI32ListTupleAllocator =
    __split_buffer_size_layout<SplitBufferI32ListTupleAllocator, tuple_2<ListI32Allocator, ListI32Allocator>>;

pub type SplitBufferSizeLayoutU8TupleListTupleListTupleAllocator =
    __split_buffer_size_layout<__split_buffer<TupleElementOfImplCorpusTypeListU8>, TupleElementOfImplCorpusTypeListU8>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutStringTupleListTupleAllocator =
    __split_buffer_size_layout<__split_buffer<tuple<ListString>>, tuple<ListString>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeTupleVariantTupleListTupleAllocator = __split_buffer_size_layout<
    SplitBufferElementOfImplCorpusTypeTupleVariantTupleListTupleAllocator,
    tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutList =
    __split_buffer_size_layout<SplitBufferList, tuple_2<ListVariant, ElementOfImplCorpusType>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutVariantTupleVariantTupleListTupleAllocator = __split_buffer_size_layout<
    __split_buffer<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>>,
    tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
>;

pub type SplitBufferSizeLayoutU8TupleListTupleAllocator = __split_buffer_size_layout<
    __split_buffer<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTupleListTupleVariantListTupleAllocator =
    __split_buffer_size_layout<__split_buffer<tuple<ListTuple>>, tuple<ListTuple>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutStringTupleAllocatorCopyableAny =
    __split_buffer_size_layout<__split_buffer<TupleCopyableAnyStringBasicString>, TupleCopyableAnyStringBasicString>;

pub type SplitBufferSizeLayoutStringTupleAllocatorStringBasicString =
    __split_buffer_size_layout<__split_buffer<TupleStringBasicStringString>, TupleStringBasicStringString>;

pub type SplitBufferSizeLayoutStringTupleAllocatorStringTuple =
    __split_buffer_size_layout<SplitBufferStringTupleAllocator, tuple<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAny = __split_buffer_size_layout<
    __split_buffer<TupleCopyableAnyCopyableAnyTupleCopyableAny>,
    TupleCopyableAnyCopyableAnyTupleCopyableAny,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutCopyableAnyTupleTupleAllocatorCopyableAnyTupleTuple =
    __split_buffer_size_layout<SplitBufferCopyableAnyTupleTupleAllocator, tuple<tuple<CopyableAny>>>;

pub type SplitBufferSizeLayoutElementOfImplCorpusTypeTupleTupleAllocator =
    __split_buffer_size_layout<SplitBufferElementOfImplCorpusTypeTupleTupleAllocator, tuple<tuple<usize>>>;

pub type SplitBufferSizeLayoutTupleListTupleListTupleTupleAllocator = __split_buffer_size_layout<
    __split_buffer<tuple<TupleElementOfImplCorpusTypeListU8>>,
    tuple<TupleElementOfImplCorpusTypeListU8>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTupleVariantTupleVariantTupleTupleAllocator = __split_buffer_size_layout<
    __split_buffer<TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType>,
    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutI8VariantTupleAllocator = __split_buffer_size_layout<
    __split_buffer<tuple<VariantElementOfImplCorpusTypeI8>>,
    tuple<VariantElementOfImplCorpusTypeI8>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeVariantTupleAllocator = __split_buffer_size_layout<
    __split_buffer<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant>,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeTupleVariantTupleAllocator = __split_buffer_size_layout<
    __split_buffer<tuple<VariantElementOfImplCorpusTypeVariantTuple>>,
    tuple<VariantElementOfImplCorpusTypeVariantTuple>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutVariantTupleListTupleVariantTupleAllocator =
    __split_buffer_size_layout<__split_buffer<TupleBoolElementOfImplCorpusType>, TupleBoolElementOfImplCorpusType>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator =
    __split_buffer_size_layout<
        SplitBufferElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
        tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
    >;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutFlagVariantTupleAllocator =
    __split_buffer_size_layout<__split_buffer<tuple<VariantFlag>>, tuple<VariantFlag>>;

pub type SplitBufferSizeLayoutI32VectorTupleAllocator =
    __split_buffer_size_layout<SplitBufferI32VectorTupleAllocator, tuple_2<VectorI32Allocator, i32>>;

pub type SplitBufferSizeLayoutU8TupleAllocator =
    __split_buffer_size_layout<SplitBufferU8TupleAllocator, tuple_2<u8, ElementOfImplCorpusType>>;

pub type SplitBufferSizeLayoutU32TupleAllocatorU32 =
    __split_buffer_size_layout<__split_buffer<TupleU32U32U32>, TupleU32U32U32>;

pub type SplitBufferSizeLayoutU32TupleAllocatorU32Tuple =
    __split_buffer_size_layout<__split_buffer<tuple<u32>>, tuple<u32>>;

#[cfg(feature = "shell")]
pub type SplitBufferSizeLayoutPromise = __split_buffer_size_layout<__split_buffer<TupleMessage>, TupleMessage>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutFlagPtrTupleAllocator =
    __split_buffer_size_layout<SplitBufferFlag, tuple_2<*mut Flag, *mut Flag>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutHeapObjectTaggedTupleAllocator =
    __split_buffer_size_layout<__split_buffer<TupleSlotType>, TupleSlotType>;

#[cfg(feature = "cctest")]
pub type SplitBufferSizeLayoutMockTraceObject =
    __split_buffer_size_layout<__split_buffer<UniquePtrMockTraceObject>, UniquePtrMockTraceObject>;

#[cfg(feature = "cctest")]
pub type SplitBufferSizeLayoutApiTestFuzzer =
    __split_buffer_size_layout<__split_buffer<UniquePtrApiTestFuzzer>, UniquePtrApiTestFuzzer>;

#[cfg(feature = "benchmarks")]
pub type SplitBufferSizeLayoutBenchmark =
    __split_buffer_size_layout<__split_buffer<UniquePtrBenchmark>, UniquePtrBenchmark>;

pub type SplitBufferSizeLayoutI8ArrayUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrI8Array>, UniquePtrI8Array>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutCustomSpaceBase =
    __split_buffer_size_layout<__split_buffer<UniquePtrCustomSpaceBase>, UniquePtrCustomSpaceBase>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBaseSpace =
    __split_buffer_size_layout<__split_buffer<UniquePtrBaseSpace>, UniquePtrBaseSpace>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutGeneratorUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrGenerator>, UniquePtrGenerator>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutMutatorUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrMutator>, UniquePtrMutator>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutReducerUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrReducer>, UniquePtrReducer>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutWorker = __split_buffer_size_layout<__split_buffer<UniquePtrWorker>, UniquePtrWorker>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPersistentNode =
    __split_buffer_size_layout<__split_buffer<UniquePtrPersistentNode>, UniquePtrPersistentNode>;

pub type SplitBufferSizeLayoutU8ArrayUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrU8ArrayU8>, UniquePtrU8ArrayU8>;

pub type SplitBufferSizeLayoutU32UniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrU32U32DefaultDelete>, UniquePtrU32U32DefaultDelete>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutDeserializeThread =
    __split_buffer_size_layout<__split_buffer<UniquePtrDeserializeThread>, UniquePtrDeserializeThread>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutEmbedderGraphNode =
    __split_buffer_size_layout<__split_buffer<UniquePtrEmbedderGraphNode>, UniquePtrEmbedderGraphNode>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutMergeThread =
    __split_buffer_size_layout<__split_buffer<UniquePtrMergeThread>, UniquePtrMergeThread>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutCachedData =
    __split_buffer_size_layout<__split_buffer<UniquePtrCachedData>, UniquePtrCachedData>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutConsumeCodeCacheTask =
    __split_buffer_size_layout<__split_buffer<UniquePtrConsumeCodeCacheTask>, UniquePtrConsumeCodeCacheTask>;

#[cfg(feature = "shell")]
pub type SplitBufferSizeLayoutSerializationData =
    __split_buffer_size_layout<__split_buffer<UniquePtrSerializationData>, UniquePtrSerializationData>;

pub type SplitBufferSizeLayoutTask = __split_buffer_size_layout<__split_buffer<UniquePtrTask>, UniquePtrTask>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutConcurrentAllocationThread = __split_buffer_size_layout<
    __split_buffer<UniquePtrConcurrentAllocationThread>,
    UniquePtrConcurrentAllocationThread,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutIdentityMapOnClientThread =
    __split_buffer_size_layout<__split_buffer<UniquePtrIdentityMapOnClientThread>, UniquePtrIdentityMapOnClientThread>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInfiniteLooperThread =
    __split_buffer_size_layout<__split_buffer<UniquePtrInfiniteLooperThread>, UniquePtrInfiniteLooperThread>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutLargeObjectConcurrentAllocationThread = __split_buffer_size_layout<
    __split_buffer<UniquePtrLargeObjectConcurrentAllocationThread>,
    UniquePtrLargeObjectConcurrentAllocationThread,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutParallelItemUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrParallelItem>, UniquePtrParallelItem>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutSharedFixedArrayAllocationThread = __split_buffer_size_layout<
    __split_buffer<UniquePtrSharedFixedArrayAllocationThread>,
    UniquePtrSharedFixedArrayAllocationThread,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutSharedLargeOldSpaceAllocationThread = __split_buffer_size_layout<
    __split_buffer<UniquePtrSharedLargeOldSpaceAllocationThread>,
    UniquePtrSharedLargeOldSpaceAllocationThread,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutSharedMapSpaceAllocationThread = __split_buffer_size_layout<
    __split_buffer<UniquePtrSharedMapSpaceAllocationThread>,
    UniquePtrSharedMapSpaceAllocationThread,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutSharedOldSpaceAllocationThread = __split_buffer_size_layout<
    __split_buffer<UniquePtrSharedOldSpaceAllocationThread>,
    UniquePtrSharedOldSpaceAllocationThread,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutSharedTrustedLargeObjectSpaceAllocationThread = __split_buffer_size_layout<
    __split_buffer<UniquePtrSharedTrustedLargeObjectSpaceAllocationThread>,
    UniquePtrSharedTrustedLargeObjectSpaceAllocationThread,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutSharedTrustedSpaceAllocationThread = __split_buffer_size_layout<
    __split_buffer<UniquePtrSharedTrustedSpaceAllocationThread>,
    UniquePtrSharedTrustedSpaceAllocationThread,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTrustedToSharedTrustedPointerOnClient = __split_buffer_size_layout<
    __split_buffer<UniquePtrTrustedToSharedTrustedPointerOnClient>,
    UniquePtrTrustedToSharedTrustedPointerOnClient,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutTaskState =
    __split_buffer_size_layout<__split_buffer<UniquePtrTaskState>, UniquePtrTaskState>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCpuProfile =
    __split_buffer_size_layout<__split_buffer<UniquePtrCpuProfile>, UniquePtrCpuProfile>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutEvacuator =
    __split_buffer_size_layout<__split_buffer<UniquePtrEvacuator>, UniquePtrEvacuator>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutHeapSnapshot =
    __split_buffer_size_layout<__split_buffer<UniquePtrHeapSnapshot>, UniquePtrHeapSnapshot>;

#[cfg(feature = "testing")]
pub type SplitBufferSizeLayoutSetupGlobalTask =
    __split_buffer_size_layout<__split_buffer<UniquePtrSetupGlobalTask>, UniquePtrSetupGlobalTask>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutScavenger =
    __split_buffer_size_layout<__split_buffer<UniquePtrScavenger>, UniquePtrScavenger>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBlockVector =
    __split_buffer_size_layout<__split_buffer<UniquePtrBlockVector>, UniquePtrBlockVector>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutTurbofanCompilationJob =
    __split_buffer_size_layout<__split_buffer<UniquePtrTurbofanCompilationJob>, UniquePtrTurbofanCompilationJob>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutUpdatingItem =
    __split_buffer_size_layout<__split_buffer<UniquePtrUpdatingItem>, UniquePtrUpdatingItem>;

#[cfg(feature = "builtins")]
pub type SplitBufferSizeLayoutCodeAssemblerLabelUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrCodeAssemblerLabel>, UniquePtrCodeAssemblerLabel>;

#[cfg(feature = "debug_helper")]
pub type SplitBufferSizeLayoutObjectPropertyUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrObjectProperty>, UniquePtrObjectProperty>;

#[cfg(feature = "debug_helper")]
pub type SplitBufferSizeLayoutStructPropertyUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrStructProperty>, UniquePtrStructProperty>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutIsolateAllocatingThread =
    __split_buffer_size_layout<__split_buffer<UniquePtrIsolateAllocatingThread>, UniquePtrIsolateAllocatingThread>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutInstanceTypeTree =
    __split_buffer_size_layout<__split_buffer<UniquePtrInstanceTypeTree>, UniquePtrInstanceTypeTree>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutAggregateTypeUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrAggregateType>, UniquePtrAggregateType>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutAstNode = __split_buffer_size_layout<__split_buffer<UniquePtrAstNode>, UniquePtrAstNode>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutLocalLabelBindingUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrLocalLabel>, UniquePtrLocalLabel>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutLocalValue =
    __split_buffer_size_layout<__split_buffer<UniquePtrLocalValue>, UniquePtrLocalValue>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutBitFieldStructType =
    __split_buffer_size_layout<__split_buffer<UniquePtrBitFieldStructType>, UniquePtrBitFieldStructType>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutDeclarableUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrDeclarable>, UniquePtrDeclarable>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutNamespaceUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrNamespace>, UniquePtrNamespace>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutRuleUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrRule>, UniquePtrRule>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutSymbolUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrSymbol>, UniquePtrSymbol>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutTypeUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrType>, UniquePtrType>;

#[cfg(feature = "builtins")]
pub type SplitBufferSizeLayoutBlockUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrBlock>, UniquePtrBlock>;

#[cfg(feature = "builtins")]
pub type SplitBufferSizeLayoutHandler = __split_buffer_size_layout<__split_buffer<UniquePtrHandler>, UniquePtrHandler>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutQueueImpl =
    __split_buffer_size_layout<__split_buffer<UniquePtrQueueImpl>, UniquePtrQueueImpl>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutAsyncCompileJob =
    __split_buffer_size_layout<__split_buffer<UniquePtrAsyncCompileJob>, UniquePtrAsyncCompileJob>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCompilationEventCallback =
    __split_buffer_size_layout<__split_buffer<UniquePtrCompilationEventCallback>, UniquePtrCompilationEventCallback>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutStackMemory =
    __split_buffer_size_layout<__split_buffer<UniquePtrStackMemory>, UniquePtrStackMemory>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWasmCodeUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrWasmCode>, UniquePtrWasmCode>;

#[cfg(feature = "tests")]
pub type SplitBufferSizeLayoutWasmFunctionCompiler =
    __split_buffer_size_layout<__split_buffer<UniquePtrWasmFunctionCompiler>, UniquePtrWasmFunctionCompiler>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWorkerThreadUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrWorkerThread>, UniquePtrWorkerThread>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutTraceBufferChunk =
    __split_buffer_size_layout<__split_buffer<UniquePtrTraceBufferChunk>, UniquePtrTraceBufferChunk>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutV8DebuggerScriptUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrV8DebuggerScript>, UniquePtrV8DebuggerScript>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutV8InspectorSessionInspectable = __split_buffer_size_layout<
    __split_buffer<UniquePtrV8InspectorSessionInspectable>,
    UniquePtrV8InspectorSessionInspectable,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSearchMatch =
    __split_buffer_size_layout<__split_buffer<UniquePtrSearchMatch>, UniquePtrSearchMatch>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBreakLocationUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrBreakLocation>, UniquePtrBreakLocation>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCallFrame =
    __split_buffer_size_layout<__split_buffer<UniquePtrCallFrame>, UniquePtrCallFrame>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutDebugSymbolsUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrDebugSymbols>, UniquePtrDebugSymbols>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutLocationUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrLocation>, UniquePtrLocation>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutLocationRange =
    __split_buffer_size_layout<__split_buffer<UniquePtrLocationRange>, UniquePtrLocationRange>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutResolvedBreakpoint =
    __split_buffer_size_layout<__split_buffer<UniquePtrResolvedBreakpoint>, UniquePtrResolvedBreakpoint>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutScopeUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrScope>, UniquePtrScope>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutScriptPosition =
    __split_buffer_size_layout<__split_buffer<UniquePtrScriptPosition>, UniquePtrScriptPosition>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSearchMatch_2 =
    __split_buffer_size_layout<__split_buffer<UniquePtrSearchMatch_2>, UniquePtrSearchMatch_2>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCollectGarbageCallback =
    __split_buffer_size_layout<__split_buffer<UniquePtrCollectGarbageCallback>, UniquePtrCollectGarbageCallback>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSamplingHeapProfileNode =
    __split_buffer_size_layout<__split_buffer<UniquePtrSamplingHeapProfileNode>, UniquePtrSamplingHeapProfileNode>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSamplingHeapProfileSample =
    __split_buffer_size_layout<__split_buffer<UniquePtrSamplingHeapProfileSample>, UniquePtrSamplingHeapProfileSample>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCoverageRange =
    __split_buffer_size_layout<__split_buffer<UniquePtrCoverageRange>, UniquePtrCoverageRange>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutFunctionCoverage =
    __split_buffer_size_layout<__split_buffer<UniquePtrFunctionCoverage>, UniquePtrFunctionCoverage>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPositionTickInfo =
    __split_buffer_size_layout<__split_buffer<UniquePtrPositionTickInfo>, UniquePtrPositionTickInfo>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutProfileNodeUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrProfileNode>, UniquePtrProfileNode>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutScriptCoverage =
    __split_buffer_size_layout<__split_buffer<UniquePtrScriptCoverage>, UniquePtrScriptCoverage>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCallArgument =
    __split_buffer_size_layout<__split_buffer<UniquePtrCallArgument>, UniquePtrCallArgument>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCallFrame_2 =
    __split_buffer_size_layout<__split_buffer<UniquePtrCallFrame_2>, UniquePtrCallFrame_2>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutEntryPreview =
    __split_buffer_size_layout<__split_buffer<UniquePtrEntryPreview>, UniquePtrEntryPreview>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutInternalPropertyDescriptor = __split_buffer_size_layout<
    __split_buffer<UniquePtrInternalPropertyDescriptor>,
    UniquePtrInternalPropertyDescriptor,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPrivatePropertyDescriptor =
    __split_buffer_size_layout<__split_buffer<UniquePtrPrivatePropertyDescriptor>, UniquePtrPrivatePropertyDescriptor>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPropertyDescriptor =
    __split_buffer_size_layout<__split_buffer<UniquePtrPropertyDescriptor_2>, UniquePtrPropertyDescriptor_2>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPropertyPreview =
    __split_buffer_size_layout<__split_buffer<UniquePtrPropertyPreview>, UniquePtrPropertyPreview>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutRemoteObject =
    __split_buffer_size_layout<__split_buffer<UniquePtrRemoteObject_2>, UniquePtrRemoteObject_2>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutDomain = __split_buffer_size_layout<__split_buffer<UniquePtrDomain>, UniquePtrDomain>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutDomain_2 =
    __split_buffer_size_layout<__split_buffer<UniquePtrDomain_2>, UniquePtrDomain_2>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutValueUniquePtrAllocator =
    __split_buffer_size_layout<__split_buffer<UniquePtrValue>, UniquePtrValue>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutHeapObjectTaggedUnorderedMapAllocator =
    __split_buffer_size_layout<__split_buffer<UnorderedMapMap>, UnorderedMapMap>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutI8VariantAllocator =
    __split_buffer_size_layout<__split_buffer<VariantElementOfImplCorpusTypeI8>, VariantElementOfImplCorpusTypeI8>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutCopyableAnyVariantAllocatorCopyableAny =
    __split_buffer_size_layout<__split_buffer<VariantCopyableAny>, VariantCopyableAny>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutCopyableAnyVariantAllocatorCopyableAnyListTuple =
    __split_buffer_size_layout<__split_buffer<VariantCopyableAnyListTuple>, VariantCopyableAnyListTuple>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeVariantAllocatorElementOfImplCorpusType =
    __split_buffer_size_layout<
        __split_buffer<VariantElementOfImplCorpusTypeElementOfImplCorpusType>,
        VariantElementOfImplCorpusTypeElementOfImplCorpusType,
    >;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeVariantAllocatorI32 =
    __split_buffer_size_layout<__split_buffer<VariantI32>, VariantI32>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeVariantAllocatorI8U8 =
    __split_buffer_size_layout<__split_buffer<VariantI8U8>, VariantI8U8>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeVariantAllocatorI8U16 =
    __split_buffer_size_layout<__split_buffer<VariantI8U16>, VariantI8U16>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeVariantAllocatorU32 =
    __split_buffer_size_layout<__split_buffer<VariantU32ElementOfImplCorpusType>, VariantU32ElementOfImplCorpusType>;

#[cfg(feature = "fuzzers")]
pub type SplitBufferSizeLayoutI32VariantAllocator =
    __split_buffer_size_layout<__split_buffer<VariantString>, VariantString>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeTupleVariantAllocator = __split_buffer_size_layout<
    __split_buffer<VariantElementOfImplCorpusTypeVariantTuple>,
    VariantElementOfImplCorpusTypeVariantTuple,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTupleVariantTupleListTupleVariantAllocatorElementOfImplCorpusType =
    __split_buffer_size_layout<
        __split_buffer<VariantTupleVariantTupleVariantTupleListTuple>,
        VariantTupleVariantTupleVariantTupleListTuple,
    >;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutElementOfImplCorpusTypeTupleVariantTupleVariantAllocator = __split_buffer_size_layout<
    __split_buffer<VariantElementOfImplCorpusTypeTupleTuple>,
    VariantElementOfImplCorpusTypeTupleTuple,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutHistogramUpdate =
    __split_buffer_size_layout<__split_buffer<VariantTimedHistogramUpdate>, VariantTimedHistogramUpdate>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutFlagVariantAllocator =
    __split_buffer_size_layout<__split_buffer<VariantFlag>, VariantFlag>;

#[cfg(feature = "testing")]
pub type SplitBufferSizeLayoutWasmValueVariantAllocator =
    __split_buffer_size_layout<__split_buffer<VariantPrintSymbol>, VariantPrintSymbol>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutRegexpDFAEdgeVectorAllocator =
    __split_buffer_size_layout<__split_buffer<VectorRegexpDFAEdgeAllocator>, VectorRegexpDFAEdgeAllocator>;

pub type SplitBufferSizeLayoutI32VectorAllocator =
    __split_buffer_size_layout<__split_buffer<VectorI32Allocator>, VectorI32Allocator>;

pub type SplitBufferSizeLayoutIsizeVectorAllocator =
    __split_buffer_size_layout<__split_buffer<VectorIsizeAllocator>, VectorIsizeAllocator>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutExpressionPtrVectorAllocator =
    __split_buffer_size_layout<__split_buffer<VectorExpressionPtrAllocator>, VectorExpressionPtrAllocator>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutStatementPtrVectorPtrAllocator =
    __split_buffer_size_layout<__split_buffer<*mut VectorStatementPtrAllocator>, *mut VectorStatementPtrAllocator>;

#[cfg(feature = "redline")]
pub type SplitBufferSizeLayoutStatementPtrVectorAllocator =
    __split_buffer_size_layout<__split_buffer<VectorStatementPtrAllocator>, VectorStatementPtrAllocator>;

pub type SplitBufferSizeLayoutStringVectorAllocator =
    __split_buffer_size_layout<__split_buffer<VectorStringAllocator>, VectorStringAllocator>;

pub type SplitBufferSizeLayoutU8VectorAllocator =
    __split_buffer_size_layout<__split_buffer<VectorWasmType>, VectorWasmType>;

pub type SplitBufferSizeLayoutUsizeVectorAllocator = __split_buffer_size_layout<
    __split_buffer<VectorElementOfImplCorpusTypeAllocator>,
    VectorElementOfImplCorpusTypeAllocator,
>;

pub type SplitBufferSizeLayoutU16VectorAllocator =
    __split_buffer_size_layout<__split_buffer<VectorU16Allocator>, VectorU16Allocator>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPartVectorAllocator =
    __split_buffer_size_layout<__split_buffer<VectorPartAllocator>, VectorPartAllocator>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutDeclarationPtrVectorAllocator =
    __split_buffer_size_layout<__split_buffer<VectorDeclarationPtrAllocator>, VectorDeclarationPtrAllocator>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutValueTypeVectorAllocator =
    __split_buffer_size_layout<__split_buffer<VectorValueTypeAllocator>, VectorValueTypeAllocator>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutNativeModuleWeakPtrAllocator =
    __split_buffer_size_layout<__split_buffer<weak_ptr<NativeModule>>, weak_ptr<NativeModule>>;

#[cfg(feature = "testing")]
pub type SplitBufferSizeLayoutEnvironment =
    __split_buffer_size_layout<__split_buffer<*mut Environment>, *mut Environment>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutI32MatcherAllocator =
    __split_buffer_size_layout<SplitBufferI32MatcherAllocator, Matcher<*const i32, i32>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutUseCounterFeature =
    __split_buffer_size_layout<__split_buffer<MatcherUseCounterFeature>, MatcherUseCounterFeature>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutStringMatcherAllocator =
    __split_buffer_size_layout<__split_buffer<MatcherString>, MatcherString>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutU8MatcherAllocator =
    __split_buffer_size_layout<SplitBufferU8MatcherAllocator, Matcher<*const u8, u8>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutU32MatcherAllocator =
    __split_buffer_size_layout<SplitBufferU32MatcherAllocator, Matcher<*const u32, u32>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutU16MatcherAllocator =
    __split_buffer_size_layout<SplitBufferU16, Matcher<*const u16, u16>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTryAbortResult =
    __split_buffer_size_layout<SplitBufferTryAbortResult, Matcher<*const TryAbortResult, TryAbortResult>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutBasicBlockPtrMatcherAllocator =
    __split_buffer_size_layout<SplitBufferBasicBlock, Matcher<*const *mut BasicBlock, *mut BasicBlock>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutNodePtrMatcherAllocator =
    __split_buffer_size_layout<__split_buffer<Matcher<*mut node::Node>>, Matcher<*mut node::Node>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutNodePtrMatcherAllocator_2 =
    __split_buffer_size_layout<SplitBufferNode, Matcher<*const *mut node::Node, *mut node::Node>>;

#[cfg(feature = "testing")]
pub type SplitBufferSizeLayoutTestEventListener =
    __split_buffer_size_layout<__split_buffer<*mut TestEventListener>, *mut TestEventListener>;

#[cfg(feature = "testing")]
pub type SplitBufferSizeLayoutTestInfoPtrAllocator_2 =
    __split_buffer_size_layout<__split_buffer<*mut TestInfo>, *mut TestInfo>;

#[cfg(feature = "testing")]
pub type SplitBufferSizeLayoutTestPartResult =
    __split_buffer_size_layout<__split_buffer<TestPartResult>, TestPartResult>;

#[cfg(feature = "testing")]
pub type SplitBufferSizeLayoutTestProperty = __split_buffer_size_layout<__split_buffer<TestProperty>, TestProperty>;

#[cfg(feature = "testing")]
pub type SplitBufferSizeLayoutTestSuite = __split_buffer_size_layout<__split_buffer<*mut TestSuite>, *mut TestSuite>;

#[cfg(feature = "testing")]
pub type SplitBufferSizeLayoutExpectationBasePtrAllocator_2 =
    __split_buffer_size_layout<__split_buffer<*mut ExpectationBase>, *mut ExpectationBase>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo = __split_buffer_size_layout<
    SplitBufferInstantiationInfo,
    ParameterizedTestSuiteInfoInstantiationInfo<RandomNumberGeneratorTest, i32>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_2 = __split_buffer_size_layout<
    SplitBufferInstantiationInfo_2,
    ParameterizedTestSuiteInfoInstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_3 = __split_buffer_size_layout<
    SplitBufferInstantiationInfo_3,
    ParameterizedTestSuiteInfoInstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_4 = __split_buffer_size_layout<
    SplitBufferInstantiationInfo_4,
    ParameterizedTestSuiteInfoInstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_5 = __split_buffer_size_layout<
    __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoSlotConstraintTest>,
    ParameterizedTestSuiteInfoInstantiationInfoSlotConstraintTest,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_6 = __split_buffer_size_layout<
    SplitBufferInstantiationInfo_5,
    ParameterizedTestSuiteInfoInstantiationInfo<CommonSharedOperatorTest, SharedOperator>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_7 = __split_buffer_size_layout<
    SplitBufferInstantiationInfo_6,
    ParameterizedTestSuiteInfoInstantiationInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_8 = __split_buffer_size_layout<
    __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoMachineLoadOperatorTest>,
    ParameterizedTestSuiteInfoInstantiationInfoMachineLoadOperatorTest,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_9 = __split_buffer_size_layout<
    SplitBufferInstantiationInfo_7,
    ParameterizedTestSuiteInfoInstantiationInfo<MachineStoreOperatorTest, TupleMachineRepresentationTuple>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_10 = __split_buffer_size_layout<
    SplitBufferInstantiationInfo_8,
    ParameterizedTestSuiteInfoInstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_11 = __split_buffer_size_layout<
    SplitBufferInstantiationInfo_9,
    ParameterizedTestSuiteInfoInstantiationInfo<SimplifiedPureOperatorTest, PureOperator>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_12 = __split_buffer_size_layout<
    __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoLoopUnrollingAnalyzerSmallLoopTest>,
    ParameterizedTestSuiteInfoInstantiationInfoLoopUnrollingAnalyzerSmallLoopTest,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_13 = __split_buffer_size_layout<
    __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoLoopUnrollingAnalyzerPartialUnrollTest>,
    ParameterizedTestSuiteInfoInstantiationInfoLoopUnrollingAnalyzerPartialUnrollTest,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_14 = __split_buffer_size_layout<
    __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoMachineType>,
    ParameterizedTestSuiteInfoInstantiationInfoMachineType,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_15 = __split_buffer_size_layout<
    __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorChangeUint32ToUint64Test>,
    ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorChangeUint32ToUint64Test,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_16 = __split_buffer_size_layout<
    __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorChangeInt32ToInt64Test>,
    ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorChangeInt32ToInt64Test,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_17 = __split_buffer_size_layout<
    __split_buffer<
        ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
    >,
    ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_18 = __split_buffer_size_layout<
    __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorMemoryAccessTest>,
    ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorMemoryAccessTest,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_19 = __split_buffer_size_layout<
    __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorAddSub128Test>,
    ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorAddSub128Test,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_20 = __split_buffer_size_layout<
    __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorSIMDArchShuffleTest>,
    ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorSIMDArchShuffleTest,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_21 = __split_buffer_size_layout<
    __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorBranchIfOverflowTest>,
    ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorBranchIfOverflowTest,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_22 = __split_buffer_size_layout<
    __split_buffer<
        ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
    >,
    ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_23 = __split_buffer_size_layout<
    __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorSIMDSwizzleConstantTest>,
    ParameterizedTestSuiteInfoInstantiationInfoTurboshaftInstructionSelectorSIMDSwizzleConstantTest,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_24 = __split_buffer_size_layout<
    SplitBufferInstantiationInfo_10,
    ParameterizedTestSuiteInfoInstantiationInfo<BytecodeGeneratorTest, path>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_25 = __split_buffer_size_layout<
    __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoSourcePositionTest>,
    ParameterizedTestSuiteInfoInstantiationInfoSourcePositionTest,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_26 = __split_buffer_size_layout<
    SplitBufferInstantiationInfo_11,
    ParameterizedTestSuiteInfoInstantiationInfo<FunctionBodyDecoderTestAtomicInvalid, TupleBoolValueType>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_27 = __split_buffer_size_layout<
    SplitBufferInstantiationInfo_12,
    ParameterizedTestSuiteInfoInstantiationInfo<
        FunctionBodyDecoderTestAtomicInvalidPacked,
        TupleSharedFlagStrongAliasValueType,
    >,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_28 = __split_buffer_size_layout<
    SplitBufferInstantiationInfo_13,
    ParameterizedTestSuiteInfoInstantiationInfo<FunctionBodyDecoderTestAtomicRMWInvalid, TupleBoolValueType>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_29 = __split_buffer_size_layout<
    SplitBufferInstantiationInfo_14,
    ParameterizedTestSuiteInfoInstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_30 = __split_buffer_size_layout<
    SplitBufferInstantiationInfo_15,
    ParameterizedTestSuiteInfoInstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_31 = __split_buffer_size_layout<
    __split_buffer<ParameterizedTestSuiteInfoInstantiationInfoParameterizedMemoryProtectionTestWithSignalHandling>,
    ParameterizedTestSuiteInfoInstantiationInfoParameterizedMemoryProtectionTestWithSignalHandling,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_32 = __split_buffer_size_layout<
    SplitBufferInstantiationInfo_16,
    ParameterizedTestSuiteInfoInstantiationInfo<TrapHandlerTest, TrapHandlerStyle>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstantiationInfo_33 = __split_buffer_size_layout<
    SplitBufferInstantiationInfo_17,
    ParameterizedTestSuiteInfoInstantiationInfo<WasmUseCounterTest, CompileType>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutParameterizedTestSuiteInfoBase = __split_buffer_size_layout<
    __split_buffer<*mut ParameterizedTestSuiteInfoBase>,
    *mut ParameterizedTestSuiteInfoBase,
>;

#[cfg(feature = "testing")]
pub type SplitBufferSizeLayoutTraceInfo = __split_buffer_size_layout<__split_buffer<TraceInfo>, TraceInfo>;

#[cfg(feature = "testing")]
pub type SplitBufferSizeLayoutEditType = __split_buffer_size_layout<__split_buffer<EditType>, EditType>;

pub type SplitBufferSizeLayoutU32Allocator = __split_buffer_size_layout<__split_buffer<u32>, u32>;

pub type SplitBufferSizeLayoutUsizePtrAllocator = __split_buffer_size_layout<__split_buffer<*mut usize>, *mut usize>;

pub type SplitBufferSizeLayoutDriverActionSpec =
    __split_buffer_size_layout<__split_buffer<DriverActionSpec>, DriverActionSpec>;

pub type SplitBufferSizeLayoutEdgeSpec = __split_buffer_size_layout<__split_buffer<EdgeSpec>, EdgeSpec>;

pub type SplitBufferSizeLayoutSourceModuleSpec =
    __split_buffer_size_layout<__split_buffer<SourceModuleSpec>, SourceModuleSpec>;

pub type SplitBufferSizeLayoutStmtSpec = __split_buffer_size_layout<__split_buffer<StmtSpec>, StmtSpec>;

pub type SplitBufferSizeLayoutSyntheticModuleKind =
    __split_buffer_size_layout<__split_buffer<SyntheticModuleKind>, SyntheticModuleKind>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutAllocationProfileAllocation =
    __split_buffer_size_layout<__split_buffer<AllocationProfileAllocation>, AllocationProfileAllocation>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutAllocationProfileNode =
    __split_buffer_size_layout<__split_buffer<*mut AllocationProfileNode>, *mut AllocationProfileNode>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutAllocationProfileSample =
    __split_buffer_size_layout<__split_buffer<AllocationProfileSample>, AllocationProfileSample>;

#[cfg(feature = "shell")]
pub type SplitBufferSizeLayoutBundlePart = __split_buffer_size_layout<__split_buffer<BundlePart>, BundlePart>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCompiledWasmModule =
    __split_buffer_size_layout<__split_buffer<CompiledWasmModule>, CompiledWasmModule>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCpuProfileDeoptFrame =
    __split_buffer_size_layout<__split_buffer<CpuProfileDeoptFrame>, CpuProfileDeoptFrame>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCpuProfileDeoptInfo =
    __split_buffer_size_layout<__split_buffer<CpuProfileDeoptInfo>, CpuProfileDeoptInfo>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutArrayBuffer =
    __split_buffer_size_layout<__split_buffer<Global<ArrayBuffer>>, Global<ArrayBuffer>>;

#[cfg(feature = "testing")]
pub type SplitBufferSizeLayoutContextGlobalAllocator =
    __split_buffer_size_layout<__split_buffer<Global<Context>>, Global<Context>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutModuleGlobalAllocator =
    __split_buffer_size_layout<__split_buffer<Global<Module>>, Global<Module>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutObjectGlobalAllocator =
    __split_buffer_size_layout<__split_buffer<Global<Object>>, Global<Object>>;

#[cfg(feature = "shell")]
pub type SplitBufferSizeLayoutSharedArrayBuffer =
    __split_buffer_size_layout<__split_buffer<Global<SharedArrayBuffer>>, Global<SharedArrayBuffer>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutStringGlobalAllocator =
    __split_buffer_size_layout<__split_buffer<Global<String>>, Global<String>>;

#[cfg(feature = "shell")]
pub type SplitBufferSizeLayoutWasmModuleObjectGlobalAllocator =
    __split_buffer_size_layout<__split_buffer<Global<WasmModuleObject>>, Global<WasmModuleObject>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutScriptGlobalAllocator =
    __split_buffer_size_layout<__split_buffer<Global<Script>>, Global<Script>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutHeapStatsUpdate =
    __split_buffer_size_layout<__split_buffer<HeapStatsUpdate>, HeapStatsUpdate>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutIsolate = __split_buffer_size_layout<__split_buffer<*mut Isolate>, *mut Isolate>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutLineInfoT = __split_buffer_size_layout<__split_buffer<line_info_t>, line_info_t>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutStringLocalAllocator =
    __split_buffer_size_layout<__split_buffer<Local<String>>, Local<String>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutValueLocalAllocator =
    __split_buffer_size_layout<__split_buffer<Local<v8_value::Value>>, Local<v8_value::Value>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutMemoryRange = __split_buffer_size_layout<__split_buffer<MemoryRange>, MemoryRange>;

#[cfg(feature = "shell")]
pub type SplitBufferSizeLayoutRealm = __split_buffer_size_layout<__split_buffer<Realm>, Realm>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutFlexibleExternalSourceStreamChunk =
    __split_buffer_size_layout<__split_buffer<FlexibleExternalSourceStreamChunk>, FlexibleExternalSourceStreamChunk>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutStartupData = __split_buffer_size_layout<__split_buffer<StartupData>, StartupData>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutObjectTracedReferenceAllocator =
    __split_buffer_size_layout<__split_buffer<TracedReference<Object>>, TracedReference<Object>>;

pub type SplitBufferSizeLayoutAddressRegion = __split_buffer_size_layout<__split_buffer<AddressRegion>, AddressRegion>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutExternalReferenceKind = __split_buffer_size_layout<
    __split_buffer<DiscriminatedUnionExternalReferenceKind>,
    DiscriminatedUnionExternalReferenceKind,
>;

pub type SplitBufferSizeLayoutMemoryRegion = __split_buffer_size_layout<__split_buffer<MemoryRegion>, MemoryRegion>;

pub type SplitBufferSizeLayoutSharedLibraryAddress =
    __split_buffer_size_layout<__split_buffer<SharedLibraryAddress>, SharedLibraryAddress>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutJSDispatchHandleAllocator =
    __split_buffer_size_layout<SplitBufferJSDispatchHandle, StrongAlias<JSDispatchHandleAliasTag, u32>>;

pub type SplitBufferSizeLayoutI8UniqueArrayAllocator =
    __split_buffer_size_layout<__split_buffer<UniqueArray<i8>>, UniqueArray<i8>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutI8VectorAllocator =
    __split_buffer_size_layout<__split_buffer<ConstVector<i8>>, ConstVector<i8>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBreakLocationAllocator =
    __split_buffer_size_layout<__split_buffer<BreakLocation>, BreakLocation>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutLocationAllocator = __split_buffer_size_layout<__split_buffer<Location>, Location>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutScopeType =
    __split_buffer_size_layout<__split_buffer<ScopeIteratorScopeType>, ScopeIteratorScopeType>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutDebugSymbolsAllocator =
    __split_buffer_size_layout<__split_buffer<WasmScriptDebugSymbols>, WasmScriptDebugSymbols>;

#[cfg(feature = "debug_helper")]
pub type SplitBufferSizeLayoutObjectPropertyPtrAllocator =
    __split_buffer_size_layout<__split_buffer<*mut ObjectProperty>, *mut ObjectProperty>;

#[cfg(feature = "debug_helper")]
pub type SplitBufferSizeLayoutStructPropertyPtrAllocator =
    __split_buffer_size_layout<__split_buffer<*mut StructProperty>, *mut StructProperty>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutObjectRequest = __split_buffer_size_layout<__split_buffer<ObjectRequest>, ObjectRequest>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutParallelItemPtrAllocator =
    __split_buffer_size_layout<__split_buffer<*mut ParallelItem>, *mut ParallelItem>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPartAllocator = __split_buffer_size_layout<__split_buffer<Part>, Part>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPatternData = __split_buffer_size_layout<__split_buffer<PatternData>, PatternData>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPatternItem = __split_buffer_size_layout<__split_buffer<PatternItem>, PatternItem>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSharedFunctionInfoAndCount =
    __split_buffer_size_layout<__split_buffer<SharedFunctionInfoAndCount>, SharedFunctionInfoAndCount>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutSnapshotScopeId =
    __split_buffer_size_layout<__split_buffer<SnapshotScopeId>, SnapshotScopeId>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutSnapshotSourceScopeDataPtrAllocator_2 =
    __split_buffer_size_layout<__split_buffer<*mut SnapshotSourceScopeData>, *mut SnapshotSourceScopeData>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutSnapshotSourceScopeDataAllocator =
    __split_buffer_size_layout<__split_buffer<SnapshotSourceScopeData>, SnapshotSourceScopeData>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTracedReferenceWrapper =
    __split_buffer_size_layout<__split_buffer<*mut TracedReferenceWrapper>, *mut TracedReferenceWrapper>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutVariableDefinition =
    __split_buffer_size_layout<__split_buffer<VariableDefinition>, VariableDefinition>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutAllocationObserverCounter =
    __split_buffer_size_layout<__split_buffer<AllocationObserverCounter>, AllocationObserverCounter>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutAllocationTraceNode =
    __split_buffer_size_layout<__split_buffer<*mut AllocationTraceNode>, *mut AllocationTraceNode>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutFunctionInfo =
    __split_buffer_size_layout<__split_buffer<*mut AllocationTrackerFunctionInfo>, *mut AllocationTrackerFunctionInfo>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutNewCompiledDataForCachedSfi =
    __split_buffer_size_layout<__split_buffer<NewCompiledDataForCachedSfi>, NewCompiledDataForCachedSfi>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBreakLocationAllocator_2 =
    __split_buffer_size_layout<__split_buffer<debug::BreakLocation>, debug::BreakLocation>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBuiltinDensitySlot =
    __split_buffer_size_layout<__split_buffer<BuiltinDensitySlot>, BuiltinDensitySlot>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutChunkedStreamChunk =
    __split_buffer_size_layout<__split_buffer<ChunkedStreamChunk<u8>>, ChunkedStreamChunk<u8>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutChunkedStreamChunk_2 =
    __split_buffer_size_layout<__split_buffer<ChunkedStreamChunk<u16>>, ChunkedStreamChunk<u16>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCluster = __split_buffer_size_layout<__split_buffer<*mut Cluster>, *mut Cluster>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCodeCommentEntry =
    __split_buffer_size_layout<__split_buffer<CodeCommentEntry>, CodeCommentEntry>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCodeEntry = __split_buffer_size_layout<__split_buffer<*mut CodeEntry>, *mut CodeEntry>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCodeEntryAndPosition =
    __split_buffer_size_layout<__split_buffer<CodeEntryAndPosition>, CodeEntryAndPosition>;

#[cfg(feature = "tests")]
pub type SplitBufferSizeLayoutCollectorChunk =
    __split_buffer_size_layout<__split_buffer<CollectorChunk<i8>>, CollectorChunk<i8>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutCollectorChunk_2 =
    __split_buffer_size_layout<__split_buffer<CollectorChunk<i32>>, CollectorChunk<i32>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutContextWorklistPair =
    __split_buffer_size_layout<__split_buffer<ContextWorklistPair>, ContextWorklistPair>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCoverageBlock = __split_buffer_size_layout<__split_buffer<CoverageBlock>, CoverageBlock>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCoverageFunction =
    __split_buffer_size_layout<__split_buffer<CoverageFunction>, CoverageFunction>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCoverageScript =
    __split_buffer_size_layout<__split_buffer<CoverageScript>, CoverageScript>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutContextChainElement =
    __split_buffer_size_layout<__split_buffer<ContextChainElement>, ContextChainElement>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutDeferredFinalizationJobData =
    __split_buffer_size_layout<__split_buffer<DeferredFinalizationJobData>, DeferredFinalizationJobData>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutValueToMaterialize =
    __split_buffer_size_layout<__split_buffer<ValueToMaterialize>, ValueToMaterialize>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutUnresolvedForwardRef = __split_buffer_size_layout<
    __split_buffer<UnresolvedForwardRef<isolate::Isolate>>,
    UnresolvedForwardRef<isolate::Isolate>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutUnresolvedForwardRef_2 =
    __split_buffer_size_layout<__split_buffer<UnresolvedForwardRef<LocalIsolate>>, UnresolvedForwardRef<LocalIsolate>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutAccessorInfo = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<AccessorInfo>>,
    DirectHandleUnchecked<AccessorInfo>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutAccessorPairDirectHandleUncheckedAllocator = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<AccessorPair>>,
    DirectHandleUnchecked<AccessorPair>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBigInt =
    __split_buffer_size_layout<__split_buffer<DirectHandleUnchecked<BigInt>>, DirectHandleUnchecked<BigInt>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutExposedTrustedObject = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<ExposedTrustedObject>>,
    DirectHandleUnchecked<ExposedTrustedObject>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutFeedbackCell = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<FeedbackCell>>,
    DirectHandleUnchecked<FeedbackCell>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutFeedbackVector = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<FeedbackVector>>,
    DirectHandleUnchecked<FeedbackVector>,
>;

#[cfg(feature = "cctest")]
pub type SplitBufferSizeLayoutFixedArrayDirectHandleUncheckedAllocator =
    __split_buffer_size_layout<__split_buffer<DirectHandleUnchecked<FixedArray>>, DirectHandleUnchecked<FixedArray>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutFunctionTemplateInfo = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<FunctionTemplateInfo>>,
    DirectHandleUnchecked<FunctionTemplateInfo>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutHeapNumberDirectHandleUncheckedAllocator =
    __split_buffer_size_layout<__split_buffer<DirectHandleUnchecked<HeapNumber>>, DirectHandleUnchecked<HeapNumber>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutHeapObjectDirectHandleUncheckedAllocator =
    __split_buffer_size_layout<__split_buffer<DirectHandleUnchecked<HeapObject>>, DirectHandleUnchecked<HeapObject>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutInstructionStream = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<InstructionStream>>,
    DirectHandleUnchecked<InstructionStream>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutInterceptorInfo = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<InterceptorInfo>>,
    DirectHandleUnchecked<InterceptorInfo>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutInternalizedString = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<InternalizedString>>,
    DirectHandleUnchecked<InternalizedString>,
>;

#[cfg(feature = "tests")]
pub type SplitBufferSizeLayoutJSFunctionDirectHandleUncheckedAllocator =
    __split_buffer_size_layout<__split_buffer<DirectHandleUnchecked<JSFunction>>, DirectHandleUnchecked<JSFunction>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutJSMessageObject = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<JSMessageObject>>,
    DirectHandleUnchecked<JSMessageObject>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutJSObjectDirectHandleUncheckedAllocator =
    __split_buffer_size_layout<__split_buffer<DirectHandleUnchecked<JSObject>>, DirectHandleUnchecked<JSObject>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutJSPromise =
    __split_buffer_size_layout<__split_buffer<DirectHandleUnchecked<JSPromise>>, DirectHandleUnchecked<JSPromise>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutJSReceiver =
    __split_buffer_size_layout<__split_buffer<DirectHandleUnchecked<JSReceiver>>, DirectHandleUnchecked<JSReceiver>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutMapDirectHandleUncheckedAllocator =
    __split_buffer_size_layout<__split_buffer<DirectHandleUnchecked<Map>>, DirectHandleUnchecked<Map>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutObjectDirectHandleUncheckedAllocator = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<objects::Object>>,
    DirectHandleUnchecked<objects::Object>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutScriptDirectHandleUncheckedAllocator = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<script::Script>>,
    DirectHandleUnchecked<script::Script>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSourceTextModule = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<SourceTextModule>>,
    DirectHandleUnchecked<SourceTextModule>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutStringDirectHandleUncheckedAllocator = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<string::String>>,
    DirectHandleUnchecked<string::String>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWasmModuleObjectDirectHandleUncheckedAllocator = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<wasm_objects::WasmModuleObject>>,
    DirectHandleUnchecked<wasm_objects::WasmModuleObject>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWasmTagObject = __split_buffer_size_layout<
    __split_buffer<DirectHandleUnchecked<WasmTagObject>>,
    DirectHandleUnchecked<WasmTagObject>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutElementsKind = __split_buffer_size_layout<__split_buffer<ElementsKind>, ElementsKind>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutEmbedderGraphImplEdge =
    __split_buffer_size_layout<__split_buffer<EmbedderGraphImplEdge>, EmbedderGraphImplEdge>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutEntrySourceLocation =
    __split_buffer_size_layout<__split_buffer<EntrySourceLocation>, EntrySourceLocation>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutExternalPointerSlot =
    __split_buffer_size_layout<__split_buffer<ExternalPointerSlot>, ExternalPointerSlot>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutFeedbackSlot = __split_buffer_size_layout<__split_buffer<FeedbackSlot>, FeedbackSlot>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutFinalizeUnoptimizedCompilationData =
    __split_buffer_size_layout<__split_buffer<FinalizeUnoptimizedCompilationData>, FinalizeUnoptimizedCompilationData>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutFlagPtrAllocator = __split_buffer_size_layout<__split_buffer<*mut Flag>, *mut Flag>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutFunctionLiteral =
    __split_buffer_size_layout<__split_buffer<*mut FunctionLiteral>, *mut FunctionLiteral>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCallbackData =
    __split_buffer_size_layout<__split_buffer<GCCallbacksCallbackData>, GCCallbacksCallbackData>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCallbackData_2 =
    __split_buffer_size_layout<__split_buffer<GCCallbacksInSafepointCallbackData>, GCCallbacksInSafepointCallbackData>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutGlobalHandlesNodePtrAllocator =
    __split_buffer_size_layout<__split_buffer<*mut GlobalHandlesNode>, *mut GlobalHandlesNode>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPendingPhantomCallback =
    __split_buffer_size_layout<__split_buffer<PendingPhantomCallback>, PendingPhantomCallback>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBytecodeArray =
    __split_buffer_size_layout<__split_buffer<Handle<BytecodeArray>>, Handle<BytecodeArray>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCode = __split_buffer_size_layout<__split_buffer<Handle<Code>>, Handle<Code>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutFixedArrayHandleAllocator =
    __split_buffer_size_layout<__split_buffer<Handle<FixedArray>>, Handle<FixedArray>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutHeapNumberHandleAllocator =
    __split_buffer_size_layout<__split_buffer<Handle<HeapNumber>>, Handle<HeapNumber>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutHeapObjectHandleAllocator =
    __split_buffer_size_layout<__split_buffer<Handle<HeapObject>>, Handle<HeapObject>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutJSArray = __split_buffer_size_layout<__split_buffer<Handle<JSArray>>, Handle<JSArray>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutJSFunctionHandleAllocator =
    __split_buffer_size_layout<__split_buffer<Handle<JSFunction>>, Handle<JSFunction>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutJSObjectHandleAllocator =
    __split_buffer_size_layout<__split_buffer<Handle<JSObject>>, Handle<JSObject>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutJSTypedArray =
    __split_buffer_size_layout<__split_buffer<Handle<JSTypedArray>>, Handle<JSTypedArray>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutMapHandleAllocator = __split_buffer_size_layout<__split_buffer<Handle<Map>>, Handle<Map>>;

#[cfg(feature = "tests")]
pub type SplitBufferSizeLayoutNameHandleAllocator =
    __split_buffer_size_layout<__split_buffer<Handle<Name>>, Handle<Name>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutNativeContext =
    __split_buffer_size_layout<__split_buffer<Handle<NativeContext>>, Handle<NativeContext>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutObjectHandleAllocator =
    __split_buffer_size_layout<__split_buffer<Handle<objects::Object>>, Handle<objects::Object>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPrototypeInfo =
    __split_buffer_size_layout<__split_buffer<Handle<PrototypeInfo>>, Handle<PrototypeInfo>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutScopeInfo =
    __split_buffer_size_layout<__split_buffer<Handle<ScopeInfo>>, Handle<ScopeInfo>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutScriptHandleAllocator =
    __split_buffer_size_layout<__split_buffer<Handle<script::Script>>, Handle<script::Script>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSharedFunctionInfoHandleAllocator =
    __split_buffer_size_layout<__split_buffer<Handle<SharedFunctionInfo>>, Handle<SharedFunctionInfo>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutStringHandleAllocator =
    __split_buffer_size_layout<__split_buffer<Handle<string::String>>, Handle<string::String>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutJSObjectUnionHandleAllocator =
    __split_buffer_size_layout<__split_buffer<Handle<UnionCppHeapExternalObject>>, Handle<UnionCppHeapExternalObject>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutWasmExportedFunction =
    __split_buffer_size_layout<__split_buffer<Handle<WasmExportedFunction>>, Handle<WasmExportedFunction>>;

#[cfg(feature = "tests")]
pub type SplitBufferSizeLayoutHeapEntry = __split_buffer_size_layout<__split_buffer<*mut HeapEntry>, *mut HeapEntry>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutHeapGraphEdge_2 =
    __split_buffer_size_layout<__split_buffer<*mut HeapGraphEdge>, *mut HeapGraphEdge>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutHeapObjectAllocationTracker =
    __split_buffer_size_layout<__split_buffer<*mut HeapObjectAllocationTracker>, *mut HeapObjectAllocationTracker>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutEntryInfo = __split_buffer_size_layout<__split_buffer<EntryInfo>, EntryInfo>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutTimeInterval = __split_buffer_size_layout<__split_buffer<TimeInterval>, TimeInterval>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutIsCompiledScope =
    __split_buffer_size_layout<__split_buffer<IsCompiledScope>, IsCompiledScope>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutIsolate_2 =
    __split_buffer_size_layout<__split_buffer<*mut isolate::Isolate>, *mut isolate::Isolate>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutJsonContinuation =
    __split_buffer_size_layout<__split_buffer<JsonContinuation<u8>>, JsonContinuation<u8>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutJsonContinuation_2 =
    __split_buffer_size_layout<__split_buffer<JsonContinuation<u16>>, JsonContinuation<u16>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutJumpInfo = __split_buffer_size_layout<__split_buffer<JumpInfo>, JumpInfo>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutJumpTableInfoEntry =
    __split_buffer_size_layout<__split_buffer<JumpTableInfoEntry>, JumpTableInfoEntry>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutLargePage = __split_buffer_size_layout<__split_buffer<*mut LargePage>, *mut LargePage>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutLazyCompileDispatcherJob =
    __split_buffer_size_layout<__split_buffer<*mut LazyCompileDispatcherJob>, *mut LazyCompileDispatcherJob>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutArray =
    __split_buffer_size_layout<__split_buffer<LocalUnchecked<Array>>, LocalUnchecked<Array>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutContextLocalUncheckedAllocator =
    __split_buffer_size_layout<__split_buffer<LocalUnchecked<Context>>, LocalUnchecked<Context>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutMessage =
    __split_buffer_size_layout<__split_buffer<LocalUnchecked<Message>>, LocalUnchecked<Message>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutModuleLocalUncheckedAllocator =
    __split_buffer_size_layout<__split_buffer<LocalUnchecked<Module>>, LocalUnchecked<Module>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutNameLocalUncheckedAllocator =
    __split_buffer_size_layout<__split_buffer<LocalUnchecked<v8_primitive::Name>>, LocalUnchecked<v8_primitive::Name>>;

#[cfg(feature = "cctest")]
pub type SplitBufferSizeLayoutObjectLocalUncheckedAllocator =
    __split_buffer_size_layout<__split_buffer<LocalUnchecked<Object>>, LocalUnchecked<Object>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutValueLocalUncheckedAllocator =
    __split_buffer_size_layout<__split_buffer<LocalUnchecked<v8_value::Value>>, LocalUnchecked<v8_value::Value>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutLogEventListener =
    __split_buffer_size_layout<__split_buffer<*mut LogEventListener>, *mut LogEventListener>;

#[cfg(feature = "builtins")]
pub type SplitBufferSizeLayoutMachineRepresentation =
    __split_buffer_size_layout<__split_buffer<MachineRepresentation>, MachineRepresentation>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutMachineType = __split_buffer_size_layout<__split_buffer<MachineType>, MachineType>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPooledVirtualMemory =
    __split_buffer_size_layout<__split_buffer<PooledVirtualMemory>, PooledVirtualMemory>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutMigrationObserver =
    __split_buffer_size_layout<__split_buffer<*mut MigrationObserver>, *mut MigrationObserver>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutMutablePage =
    __split_buffer_size_layout<__split_buffer<*mut MutablePage>, *mut MutablePage>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutNormalPage_2 =
    __split_buffer_size_layout<__split_buffer<*mut normal_page::NormalPage>, *mut normal_page::NormalPage>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutNumberFormatSpan =
    __split_buffer_size_layout<__split_buffer<NumberFormatSpan>, NumberFormatSpan>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutObjectData =
    __split_buffer_size_layout<__split_buffer<ObjectStatsObjectData>, ObjectStatsObjectData>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutInlinedFunctionHolder =
    __split_buffer_size_layout<__split_buffer<InlinedFunctionHolder>, InlinedFunctionHolder>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutParkedThread =
    __split_buffer_size_layout<__split_buffer<*mut ParkedThread>, *mut ParkedThread>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutDeclarationParsingResultDeclaration = __split_buffer_size_layout<
    SplitBufferDeclarationParsingResultDeclaration,
    DeclarationParsingResultDeclaration<Parser, *mut ast::Expression>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutDeclarationParsingResultDeclaration_2 = __split_buffer_size_layout<
    __split_buffer<DeclarationParsingResultDeclaration<PreParser>>,
    DeclarationParsingResultDeclaration<PreParser>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPerClientSafepointData =
    __split_buffer_size_layout<__split_buffer<PerClientSafepointData>, PerClientSafepointData>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPinnedObjectEntry =
    __split_buffer_size_layout<__split_buffer<PinnedObjectEntry>, PinnedObjectEntry>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPooledPage = __split_buffer_size_layout<__split_buffer<PooledPage>, PooledPage>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPosition = __split_buffer_size_layout<__split_buffer<Position>, Position>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutPositionTableEntry =
    __split_buffer_size_layout<__split_buffer<PositionTableEntry>, PositionTableEntry>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPrivateMember = __split_buffer_size_layout<__split_buffer<PrivateMember>, PrivateMember>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutProfileNodePtrAllocator_2 =
    __split_buffer_size_layout<__split_buffer<*mut ProfileNode>, *mut ProfileNode>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutPropertyDetails =
    __split_buffer_size_layout<__split_buffer<PropertyDetails>, PropertyDetails>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutExternalPointerRegistryEntry =
    __split_buffer_size_layout<__split_buffer<ExternalPointerRegistryEntry>, ExternalPointerRegistryEntry>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutTrustedPointerRegistryEntry =
    __split_buffer_size_layout<__split_buffer<TrustedPointerRegistryEntry>, TrustedPointerRegistryEntry>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutReadOnlyPage =
    __split_buffer_size_layout<__split_buffer<*mut ReadOnlyPage>, *mut ReadOnlyPage>;

#[cfg(feature = "cctest")]
pub type SplitBufferSizeLayoutSymbolVectorElem =
    __split_buffer_size_layout<__split_buffer<SymbolVectorElem>, SymbolVectorElem>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutRegister = __split_buffer_size_layout<__split_buffer<Register>, Register>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutRunningThread =
    __split_buffer_size_layout<__split_buffer<*mut RunningThread>, *mut RunningThread>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutScopePtrAllocator_2 =
    __split_buffer_size_layout<__split_buffer<*mut scopes::Scope>, *mut scopes::Scope>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutSegment = __split_buffer_size_layout<__split_buffer<*mut Segment>, *mut Segment>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSegmentedTableSegment = __split_buffer_size_layout<
    SplitBufferSegmentedTableSegment,
    SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSegmentedTableSegment_2 = __split_buffer_size_layout<
    SplitBufferSegmentedTableSegment_2,
    SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSegmentedTableSegment_3 =
    __split_buffer_size_layout<SplitBufferSegmentedTableSegment_3, SegmentedTableSegment<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSegmentedTableSegment_4 = __split_buffer_size_layout<
    SplitBufferSegmentedTableSegment_4,
    SegmentedTableSegment<TrustedPointerTableEntry, 67108864>,
>;

pub type SplitBufferSizeLayoutSegmentBase =
    __split_buffer_size_layout<__split_buffer<SegmentedTableBaseSegmentBase>, SegmentedTableBaseSegmentBase>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSegmentsIteratorStream =
    __split_buffer_size_layout<__split_buffer<SegmentsIteratorStream>, SegmentsIteratorStream>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSerializeEmbedderFieldsCallback =
    __split_buffer_size_layout<__split_buffer<SerializeEmbedderFieldsCallback>, SerializeEmbedderFieldsCallback>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBackrefLocation =
    __split_buffer_size_layout<__split_buffer<BackrefLocation>, BackrefLocation>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSerializableContext =
    __split_buffer_size_layout<__split_buffer<SerializableContext>, SerializableContext>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSnapshotData =
    __split_buffer_size_layout<__split_buffer<*mut SnapshotData>, *mut SnapshotData>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSourcePositionInfo =
    __split_buffer_size_layout<__split_buffer<SourcePositionInfo>, SourcePositionInfo>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSourcePositionTuple =
    __split_buffer_size_layout<__split_buffer<SourcePositionTuple>, SourcePositionTuple>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSourceScopeInfo =
    __split_buffer_size_layout<__split_buffer<SourceScopeInfo>, SourceScopeInfo>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSourceScopeUse =
    __split_buffer_size_layout<__split_buffer<SourceScopeUse>, SourceScopeUse>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutConcurrentMajorSweeper =
    __split_buffer_size_layout<__split_buffer<ConcurrentMajorSweeper>, ConcurrentMajorSweeper>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutConcurrentMinorSweeper =
    __split_buffer_size_layout<__split_buffer<ConcurrentMinorSweeper>, ConcurrentMinorSweeper>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutContextTaggedAllocator =
    __split_buffer_size_layout<__split_buffer<Tagged<contexts::Context>>, Tagged<contexts::Context>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutFixedArrayTaggedAllocator =
    __split_buffer_size_layout<__split_buffer<Tagged<FixedArray>>, Tagged<FixedArray>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutHeapObjectTaggedAllocator =
    __split_buffer_size_layout<__split_buffer<TaggedHeapObject>, TaggedHeapObject>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutObjectTaggedAllocator =
    __split_buffer_size_layout<__split_buffer<TaggedObject>, TaggedObject>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSharedFunctionInfoTaggedAllocator =
    __split_buffer_size_layout<__split_buffer<Tagged<SharedFunctionInfo>>, Tagged<SharedFunctionInfo>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWeakArrayList =
    __split_buffer_size_layout<__split_buffer<Tagged<WeakArrayList>>, Tagged<WeakArrayList>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutTaggedImpl =
    __split_buffer_size_layout<SplitBufferTaggedImpl, TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTokenValue = __split_buffer_size_layout<__split_buffer<TokenValue>, TokenValue>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutTracedNodeBlock =
    __split_buffer_size_layout<__split_buffer<*mut TracedNodeBlock>, *mut TracedNodeBlock>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutTranslatedFrameIterator =
    __split_buffer_size_layout<__split_buffer<TranslatedFrameIterator>, TranslatedFrameIterator>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutObjectPosition =
    __split_buffer_size_layout<__split_buffer<ObjectPosition>, ObjectPosition>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutTrustedPointerTableEntry =
    __split_buffer_size_layout<__split_buffer<*mut TrustedPointerTableEntry>, *mut TrustedPointerTableEntry>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutTypedSlot = __split_buffer_size_layout<__split_buffer<TypedSlot>, TypedSlot>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutUtf8ExternalStreamingStreamChunk =
    __split_buffer_size_layout<__split_buffer<Utf8ExternalStreamingStreamChunk>, Utf8ExternalStreamingStreamChunk>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutVariablePtrAllocator_2 =
    __split_buffer_size_layout<__split_buffer<*mut variables::Variable>, *mut variables::Variable>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutVirtualMemory = __split_buffer_size_layout<__split_buffer<VirtualMemory>, VirtualMemory>;

pub type SplitBufferSizeLayoutWasmCodePointer =
    __split_buffer_size_layout<__split_buffer<WasmCodePointer>, WasmCodePointer>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutXMMRegister = __split_buffer_size_layout<__split_buffer<XMMRegister>, XMMRegister>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutMarkingItem = __split_buffer_size_layout<__split_buffer<MarkingItem>, MarkingItem>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutZone = __split_buffer_size_layout<__split_buffer<*mut Zone>, *mut Zone>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBaselineCompilerTask =
    __split_buffer_size_layout<__split_buffer<BaselineCompilerTask>, BaselineCompilerTask>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutAllocatedOperand =
    __split_buffer_size_layout<__split_buffer<AllocatedOperand>, AllocatedOperand>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBasicBlockPtrAllocator =
    __split_buffer_size_layout<__split_buffer<*mut BasicBlock>, *mut BasicBlock>;

#[cfg(feature = "builtins")]
pub type SplitBufferSizeLayoutCodeAssemblerLabelPtrAllocator =
    __split_buffer_size_layout<__split_buffer<*mut CodeAssemblerLabel>, *mut CodeAssemblerLabel>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCodeAssemblerExceptionHandlerLabel = __split_buffer_size_layout<
    __split_buffer<*mut CodeAssemblerParameterizedLabel>,
    *mut CodeAssemblerParameterizedLabel,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutConstantOperand =
    __split_buffer_size_layout<__split_buffer<ConstantOperand>, ConstantOperand>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutEdge = __split_buffer_size_layout<__split_buffer<Edge>, Edge>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutFeedbackSource =
    __split_buffer_size_layout<__split_buffer<FeedbackSource>, FeedbackSource>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInstructionOperand =
    __split_buffer_size_layout<__split_buffer<InstructionOperand>, InstructionOperand>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutBlockCompletion =
    __split_buffer_size_layout<__split_buffer<BlockCompletion>, BlockCompletion>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutLoopData = __split_buffer_size_layout<__split_buffer<LoopData>, LoopData>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutMoveOperands =
    __split_buffer_size_layout<__split_buffer<*mut MoveOperands>, *mut MoveOperands>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutNodePtrAllocator_2 =
    __split_buffer_size_layout<__split_buffer<*mut node::Node>, *mut node::Node>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutI32PersistentMapAllocator =
    __split_buffer_size_layout<__split_buffer<PersistentMap_2<i32>>, PersistentMap_2<i32>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTypeAllocator =
    __split_buffer_size_layout<__split_buffer<turbofan_types::Type>, turbofan_types::Type>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutStatsScope = __split_buffer_size_layout<__split_buffer<*mut StatsScope>, *mut StatsScope>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutBlockPtrAllocator =
    __split_buffer_size_layout<__split_buffer<*mut graph::Block>, *mut graph::Block>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutGeneratorSplitEdge =
    __split_buffer_size_layout<__split_buffer<GeneratorSplitEdge>, GeneratorSplitEdge>;

#[cfg(feature = "debug_helper")]
pub type SplitBufferSizeLayoutTypedObject = __split_buffer_size_layout<__split_buffer<TypedObject>, TypedObject>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutRegisterTransfer =
    __split_buffer_size_layout<__split_buffer<RegisterTransfer>, RegisterTransfer>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutGoldenCase = __split_buffer_size_layout<__split_buffer<GoldenCase>, GoldenCase>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBasicBlockPtrAllocator_2 = __split_buffer_size_layout<
    __split_buffer<*mut maglev_basic_block::BasicBlock>,
    *mut maglev_basic_block::BasicBlock,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutDeferredCodeInfo =
    __split_buffer_size_layout<__split_buffer<*mut DeferredCodeInfo>, *mut DeferredCodeInfo>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutEagerDeoptInfo =
    __split_buffer_size_layout<__split_buffer<*mut EagerDeoptInfo>, *mut EagerDeoptInfo>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutStackEntry =
    __split_buffer_size_layout<SplitBufferStackEntry, IteratorStackEntry<i32, i32>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutStackEntry_2 =
    __split_buffer_size_layout<SplitBufferStackEntry_2, IteratorStackEntry<*mut ValueNode, Range>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutLazyDeoptInfo =
    __split_buffer_size_layout<__split_buffer<*mut LazyDeoptInfo>, *mut LazyDeoptInfo>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutLoopUsedNodes = __split_buffer_size_layout<__split_buffer<LoopUsedNodes>, LoopUsedNodes>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutNodePtrAllocator_3 =
    __split_buffer_size_layout<__split_buffer<*mut maglev_ir::Node>, *mut maglev_ir::Node>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutNodeBase_2 = __split_buffer_size_layout<__split_buffer<*mut NodeBase>, *mut NodeBase>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSpillSlotInfo = __split_buffer_size_layout<__split_buffer<SpillSlotInfo>, SpillSlotInfo>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutVirtualObject_2 =
    __split_buffer_size_layout<__split_buffer<*mut VirtualObject>, *mut VirtualObject>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBytecodeArgument =
    __split_buffer_size_layout<__split_buffer<BytecodeArgument>, BytecodeArgument>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBytecodeArgumentCheck =
    __split_buffer_size_layout<__split_buffer<BytecodeArgumentCheck>, BytecodeArgumentCheck>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBytecodeArgumentMapping =
    __split_buffer_size_layout<__split_buffer<BytecodeArgumentMapping>, BytecodeArgumentMapping>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutNodePtrAllocator_4 =
    __split_buffer_size_layout<__split_buffer<*mut regexp_nodes::Node>, *mut regexp_nodes::Node>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutInternalFieldData =
    __split_buffer_size_layout<__split_buffer<*mut InternalFieldData>, *mut InternalFieldData>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutOneByteResource =
    __split_buffer_size_layout<__split_buffer<*mut OneByteResource>, *mut OneByteResource>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutTwoByteResource =
    __split_buffer_size_layout<__split_buffer<*mut TwoByteResource>, *mut TwoByteResource>;

#[cfg(feature = "cctest")]
pub type SplitBufferSizeLayoutJoinableThread =
    __split_buffer_size_layout<__split_buffer<*mut JoinableThread>, *mut JoinableThread>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutAnnotation = __split_buffer_size_layout<__split_buffer<Annotation>, Annotation>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutLocalLabelBindingPtrAllocator = __split_buffer_size_layout<
    __split_buffer<*mut implementation_visitor::Binding<LocalLabel>>,
    *mut implementation_visitor::Binding<LocalLabel>,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutBitField = __split_buffer_size_layout<__split_buffer<BitField>, BitField>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutBitFieldDeclaration =
    __split_buffer_size_layout<__split_buffer<BitFieldDeclaration>, BitFieldDeclaration>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutBlockPtrAllocator_2 =
    __split_buffer_size_layout<__split_buffer<*mut cfg::Block>, *mut cfg::Block>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutBuiltin = __split_buffer_size_layout<__split_buffer<*mut Builtin>, *mut Builtin>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutClassFieldExpression =
    __split_buffer_size_layout<__split_buffer<ClassFieldExpression>, ClassFieldExpression>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutConditionalAnnotation =
    __split_buffer_size_layout<__split_buffer<ConditionalAnnotation>, ConditionalAnnotation>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutDeclarablePtrAllocator =
    __split_buffer_size_layout<__split_buffer<*mut Declarable>, *mut Declarable>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutDeclarationPtrAllocator =
    __split_buffer_size_layout<__split_buffer<*mut Declaration>, *mut Declaration>;

pub type SplitBufferSizeLayoutDefinitionLocation =
    __split_buffer_size_layout<__split_buffer<DefinitionLocation>, DefinitionLocation>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutEnumDescription =
    __split_buffer_size_layout<__split_buffer<EnumDescription>, EnumDescription>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutEnumDescriptionEntry =
    __split_buffer_size_layout<__split_buffer<EnumDescriptionEntry>, EnumDescriptionEntry>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutEnumEntry = __split_buffer_size_layout<__split_buffer<EnumEntry>, EnumEntry>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutExpressionPtrAllocator_2 = __split_buffer_size_layout<
    __split_buffer<*mut crate::src::torque::ast::Expression>,
    *mut crate::src::torque::ast::Expression,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutField = __split_buffer_size_layout<__split_buffer<Field>, Field>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutGenericCallablePtrAllocator =
    __split_buffer_size_layout<__split_buffer<*mut GenericCallable>, *mut GenericCallable>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutGenericParameter =
    __split_buffer_size_layout<__split_buffer<GenericParameter>, GenericParameter>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutGenericType =
    __split_buffer_size_layout<__split_buffer<*mut GenericType>, *mut GenericType>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutKytheInlineMetadata =
    __split_buffer_size_layout<__split_buffer<KytheInlineMetadata>, KytheInlineMetadata>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutIdentifier_2 = __split_buffer_size_layout<
    __split_buffer<*mut crate::src::torque::ast::Identifier>,
    *mut crate::src::torque::ast::Identifier,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutInstruction = __split_buffer_size_layout<__split_buffer<Instruction>, Instruction>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutItemAllocator = __split_buffer_size_layout<__split_buffer<Item>, Item>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutLabelAndTypes = __split_buffer_size_layout<__split_buffer<LabelAndTypes>, LabelAndTypes>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutLabelDeclaration =
    __split_buffer_size_layout<__split_buffer<LabelDeclaration>, LabelDeclaration>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutMacro = __split_buffer_size_layout<__split_buffer<*mut Macro>, *mut Macro>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutMatchedInput = __split_buffer_size_layout<__split_buffer<MatchedInput>, MatchedInput>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutMethod = __split_buffer_size_layout<__split_buffer<*mut Method>, *mut Method>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutNameAndExpression =
    __split_buffer_size_layout<__split_buffer<NameAndExpression>, NameAndExpression>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutNameAndTypeExpression =
    __split_buffer_size_layout<__split_buffer<NameAndTypeExpression>, NameAndTypeExpression>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutNamespacePtrAllocator =
    __split_buffer_size_layout<__split_buffer<*mut Namespace>, *mut Namespace>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutObjectSlotKind =
    __split_buffer_size_layout<__split_buffer<ObjectSlotKind>, ObjectSlotKind>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutParseResult = __split_buffer_size_layout<__split_buffer<ParseResult>, ParseResult>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutRuntimeFunction =
    __split_buffer_size_layout<__split_buffer<*mut RuntimeFunction>, *mut RuntimeFunction>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutSignature = __split_buffer_size_layout<__split_buffer<Signature>, Signature>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutSourceId = __split_buffer_size_layout<__split_buffer<SourceId>, SourceId>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutSourcePositionAllocator =
    __split_buffer_size_layout<__split_buffer<SourcePosition>, SourcePosition>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutStatementPtrAllocator_2 = __split_buffer_size_layout<
    __split_buffer<*mut crate::src::torque::ast::Statement>,
    *mut crate::src::torque::ast::Statement,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutStructFieldExpression =
    __split_buffer_size_layout<__split_buffer<StructFieldExpression>, StructFieldExpression>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutSymbolPtrAllocator = __split_buffer_size_layout<__split_buffer<*mut Symbol>, *mut Symbol>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutTorqueMessage = __split_buffer_size_layout<__split_buffer<TorqueMessage>, TorqueMessage>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutTryHandler = __split_buffer_size_layout<__split_buffer<*mut TryHandler>, *mut TryHandler>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutTypeAlias = __split_buffer_size_layout<__split_buffer<*mut TypeAlias>, *mut TypeAlias>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutTypeChecker = __split_buffer_size_layout<__split_buffer<TypeChecker>, TypeChecker>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutTypeConstraint =
    __split_buffer_size_layout<__split_buffer<TypeConstraint>, TypeConstraint>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutTypeExpression =
    __split_buffer_size_layout<__split_buffer<*mut TypeExpression>, *mut TypeExpression>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutTypeswitchCase =
    __split_buffer_size_layout<__split_buffer<TypeswitchCase>, TypeswitchCase>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutValuePtrAllocator =
    __split_buffer_size_layout<__split_buffer<*mut declarable::Value>, *mut declarable::Value>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutVisitResult = __split_buffer_size_layout<__split_buffer<VisitResult>, VisitResult>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutFunctionParameter =
    __split_buffer_size_layout<__split_buffer<FunctionParameter>, FunctionParameter>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSizeLayoutJsonValue_2 =
    __split_buffer_size_layout<__split_buffer<json::JsonValue>, json::JsonValue>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutBigUnit = __split_buffer_size_layout<__split_buffer<BigUnit>, BigUnit>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutNonblockingPriorityUnit =
    __split_buffer_size_layout<__split_buffer<NonblockingPriorityUnit>, NonblockingPriorityUnit>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutEntryBuilder =
    __split_buffer_size_layout<__split_buffer<DebugSideTableBuilderEntryBuilder>, DebugSideTableBuilderEntryBuilder>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutDebugSideTableEntry =
    __split_buffer_size_layout<__split_buffer<DebugSideTableEntry>, DebugSideTableEntry>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWeakScriptHandle =
    __split_buffer_size_layout<__split_buffer<WeakScriptHandle>, WeakScriptHandle>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutNameMap =
    __split_buffer_size_layout<__split_buffer<AdaptiveMap<WireBytesRef>>, AdaptiveMap<WireBytesRef>>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCanonicalTypeIndex =
    __split_buffer_size_layout<__split_buffer<CanonicalTypeIndex>, CanonicalTypeIndex>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCustomSectionOffset =
    __split_buffer_size_layout<__split_buffer<CustomSectionOffset>, CustomSectionOffset>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCachedDebuggingCode =
    __split_buffer_size_layout<__split_buffer<CachedDebuggingCode>, CachedDebuggingCode>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutDebugSideTableEntry_2 =
    __split_buffer_size_layout<__split_buffer<wasm_debug::DebugSideTableEntry>, wasm_debug::DebugSideTableEntry>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutEntryValue = __split_buffer_size_layout<__split_buffer<EntryValue>, EntryValue>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutDeserializationUnit =
    __split_buffer_size_layout<__split_buffer<DeserializationUnit>, DeserializationUnit>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutFuzzBinopOp = __split_buffer_size_layout<__split_buffer<FuzzBinopOp>, FuzzBinopOp>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutGlobalTraceEntry =
    __split_buffer_size_layout<__split_buffer<GlobalTraceEntry>, GlobalTraceEntry>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutInliningTree =
    __split_buffer_size_layout<__split_buffer<*mut InliningTree>, *mut InliningTree>;

#[cfg(feature = "testing")]
pub type SplitBufferSizeLayoutInstructionStatisticsEntry =
    __split_buffer_size_layout<__split_buffer<InstructionStatisticsEntry>, InstructionStatisticsEntry>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutLabelInfo = __split_buffer_size_layout<__split_buffer<LabelInfo>, LabelInfo>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutMemoryTraceEntry =
    __split_buffer_size_layout<__split_buffer<MemoryTraceEntry>, MemoryTraceEntry>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutModuleTypeIndex =
    __split_buffer_size_layout<__split_buffer<ModuleTypeIndex>, ModuleTypeIndex>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutMultiLineStringBuilderLine =
    __split_buffer_size_layout<__split_buffer<MultiLineStringBuilderLine>, MultiLineStringBuilderLine>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutCodeSpaceData = __split_buffer_size_layout<__split_buffer<CodeSpaceData>, CodeSpaceData>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutRecGroup =
    __split_buffer_size_layout<__split_buffer<OffsetsProviderRecGroup>, OffsetsProviderRecGroup>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutRefTypeKind = __split_buffer_size_layout<__split_buffer<RefTypeKind>, RefTypeKind>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutTypeDefinition =
    __split_buffer_size_layout<__split_buffer<TypeDefinition>, TypeDefinition>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutUnpublishedWasmCode =
    __split_buffer_size_layout<__split_buffer<UnpublishedWasmCode>, UnpublishedWasmCode>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutValueTypeAllocator = __split_buffer_size_layout<__split_buffer<ValueType>, ValueType>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWasmCodePtrAllocator =
    __split_buffer_size_layout<__split_buffer<*mut WasmCode>, *mut WasmCode>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWasmCompilationResult =
    __split_buffer_size_layout<__split_buffer<WasmCompilationResult>, WasmCompilationResult>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWasmCompilationUnit =
    __split_buffer_size_layout<__split_buffer<WasmCompilationUnit>, WasmCompilationUnit>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWasmDataSegment =
    __split_buffer_size_layout<__split_buffer<WasmDataSegment>, WasmDataSegment>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWasmElemSegment =
    __split_buffer_size_layout<__split_buffer<WasmElemSegment>, WasmElemSegment>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWasmExport = __split_buffer_size_layout<__split_buffer<WasmExport>, WasmExport>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWasmFunction = __split_buffer_size_layout<__split_buffer<WasmFunction>, WasmFunction>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWasmFunctionBuilder =
    __split_buffer_size_layout<__split_buffer<*mut WasmFunctionBuilder>, *mut WasmFunctionBuilder>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWasmGlobal = __split_buffer_size_layout<__split_buffer<WasmGlobal>, WasmGlobal>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWasmImport = __split_buffer_size_layout<__split_buffer<WasmImport>, WasmImport>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWasmInitExpr = __split_buffer_size_layout<__split_buffer<WasmInitExpr>, WasmInitExpr>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWasmMemory = __split_buffer_size_layout<__split_buffer<WasmMemory>, WasmMemory>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWasmStringRefLiteral =
    __split_buffer_size_layout<__split_buffer<WasmStringRefLiteral>, WasmStringRefLiteral>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWasmTable = __split_buffer_size_layout<__split_buffer<WasmTable>, WasmTable>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWasmTag = __split_buffer_size_layout<__split_buffer<WasmTag>, WasmTag>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWellKnownImport =
    __split_buffer_size_layout<__split_buffer<WellKnownImport>, WellKnownImport>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWireBytesRef = __split_buffer_size_layout<__split_buffer<WireBytesRef>, WireBytesRef>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutExportData = __split_buffer_size_layout<__split_buffer<ExportData>, ExportData>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutFieldType = __split_buffer_size_layout<__split_buffer<FieldType>, FieldType>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutModuleAllocator = __split_buffer_size_layout<
    __split_buffer<type_canonicalization_fuzztest::Module>,
    type_canonicalization_fuzztest::Module,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutRecursionGroup =
    __split_buffer_size_layout<__split_buffer<RecursionGroup>, RecursionGroup>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutSubTypeAllocator = __split_buffer_size_layout<__split_buffer<SubType>, SubType>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutValType = __split_buffer_size_layout<__split_buffer<ValType>, ValType>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutGarbageCollectionFullMainThreadIncrementalMark = __split_buffer_size_layout<
    __split_buffer<GarbageCollectionFullMainThreadIncrementalMark>,
    GarbageCollectionFullMainThreadIncrementalMark,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutGarbageCollectionFullMainThreadIncrementalSweep = __split_buffer_size_layout<
    __split_buffer<GarbageCollectionFullMainThreadIncrementalSweep>,
    GarbageCollectionFullMainThreadIncrementalSweep,
>;

#[cfg(feature = "cctest")]
pub type SplitBufferSizeLayoutContextId =
    __split_buffer_size_layout<__split_buffer<RecorderContextId>, RecorderContextId>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutWasmModuleCompiled =
    __split_buffer_size_layout<__split_buffer<WasmModuleCompiled>, WasmModuleCompiled>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutWasmModuleDecoded =
    __split_buffer_size_layout<__split_buffer<WasmModuleDecoded>, WasmModuleDecoded>;

#[cfg(feature = "unittests")]
pub type SplitBufferSizeLayoutWasmModuleInstantiated =
    __split_buffer_size_layout<__split_buffer<WasmModuleInstantiated>, WasmModuleInstantiated>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutDelayedEntry = __split_buffer_size_layout<__split_buffer<DelayedEntry>, DelayedEntry>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutWorkerThreadPtrAllocator = __split_buffer_size_layout<
    __split_buffer<*mut DefaultWorkerThreadsTaskRunnerWorkerThread>,
    *mut DefaultWorkerThreadsTaskRunnerWorkerThread,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutSampler = __split_buffer_size_layout<__split_buffer<*mut Sampler>, *mut Sampler>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutErrorSupportSegment =
    __split_buffer_size_layout<__split_buffer<ErrorSupportSegment>, ErrorSupportSegment>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutEnvelopeEncoder =
    __split_buffer_size_layout<__split_buffer<EnvelopeEncoder>, EnvelopeEncoder>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutEntryMirror = __split_buffer_size_layout<__split_buffer<EntryMirror>, EntryMirror>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutDisassemblyChunk =
    __split_buffer_size_layout<__split_buffer<DisassemblyChunk>, DisassemblyChunk>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutInternalPropertyMirror =
    __split_buffer_size_layout<__split_buffer<InternalPropertyMirror>, InternalPropertyMirror>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPrivatePropertyMirror =
    __split_buffer_size_layout<__split_buffer<PrivatePropertyMirror>, PrivatePropertyMirror>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutPropertyMirror =
    __split_buffer_size_layout<__split_buffer<PropertyMirror>, PropertyMirror>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutString16Allocator = __split_buffer_size_layout<__split_buffer<String16>, String16>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutHeapSnapshotTask =
    __split_buffer_size_layout<__split_buffer<*mut HeapSnapshotTask>, *mut HeapSnapshotTask>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutProfileDescriptor =
    __split_buffer_size_layout<__split_buffer<ProfileDescriptor>, ProfileDescriptor>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutV8StackFrame = __split_buffer_size_layout<__split_buffer<V8StackFrame>, V8StackFrame>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutV8StackTraceId =
    __split_buffer_size_layout<__split_buffer<V8StackTraceId>, V8StackTraceId>;

#[cfg(feature = "testing")]
pub type SplitBufferSizeLayoutV8URLBreakpoint =
    __split_buffer_size_layout<__split_buffer<V8URLBreakpoint>, V8URLBreakpoint>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutContainerState =
    __split_buffer_size_layout<__split_buffer<ContainerState>, ContainerState>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutDictionaryValue =
    __split_buffer_size_layout<__split_buffer<*mut DictionaryValue>, *mut DictionaryValue>;

#[cfg(feature = "v8")]
pub type SplitBufferSizeLayoutFnAllocator =
    __split_buffer_size_layout<__split_buffer<Option<unsafe fn(*mut Isolate)>>, Option<unsafe fn(*mut Isolate)>>;

pub type SplitBufferSizeLayoutVoidPtrAllocator_2 =
    __split_buffer_size_layout<__split_buffer<*mut rt::c_void>, *mut rt::c_void>;

impl<_SplitBuffer: Copy, _Tp: Copy> __split_buffer_size_layout<_SplitBuffer, _Tp> {
    #[inline]
    pub unsafe fn new(__alloc: allocator<_Tp>) -> Self {
        Self {
            __front_cap: std::ptr::null_mut::<_Tp>(),
            __begin: std::ptr::null_mut::<_Tp>(),
            __size: 0,
            __cap: 0,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut _Tp { (*this).__front_cap }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut _Tp { (*this).__begin }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut _Tp { (*this).__begin.add((*this).__size) }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap }

    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator<_Tp> {
        &raw mut (*this).__front_cap as *mut allocator<_Tp>
    }

    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut _Tp) { (*this).__front_cap = __new_first; }

    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut _Tp, __new_end: *mut _Tp) {
        (*this).__begin = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }

    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut _Tp) {
        (*this).__size = rt::ptr_diff(__new_end, (*this).__begin) as usize;
    }

    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap = __new_capacity; }

    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin, (*this).__front_cap) as usize
    }

    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        // `__cap_ - __end_` tells us the total number of spares when in size-mode. We need to remove
        // the __front_spare from the count.
        (*this).__cap.wrapping_sub((*this).__size).wrapping_sub(Self::__front_spare(this))
    }

    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        swap_ref::<*mut _Tp>(&raw mut (*this).__front_cap, &raw mut (*__other).__front_cap);
        swap_ref::<*mut _Tp>(&raw mut (*this).__begin, &raw mut (*__other).__begin);
        swap_ref::<usize>(&raw mut (*this).__cap, &raw mut (*__other).__cap);
        swap_ref::<usize>(&raw mut (*this).__size, &raw mut (*__other).__size);
    }

    #[inline]
    pub unsafe fn __swap_layouts(this: *mut Self, __begin: *mut *mut _Tp, __size: *mut usize, __capacity: *mut usize) {
        swap_ref::<*mut _Tp>(&raw mut (*this).__begin, __begin);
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
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut _Tp, __n: *mut usize, __capacity: *mut usize) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate::<allocator<_Tp>, _Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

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
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __pivot: *mut _Tp,
        __first: *mut *mut _Tp,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut _Tp {
        let result = (*this).__begin;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate::<allocator<_Tp>, _Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size = (*this).__size.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate::<allocator<_Tp>, _Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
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

impl<_Tp: Copy, _Allocator: Copy> __split_buffer_size_layout_2<_Tp, _Allocator> {
    #[inline]
    pub unsafe fn new(__alloc: _Allocator) -> Self {
        Self {
            __front_cap: std::ptr::null_mut::<_Tp>(),
            __begin: std::ptr::null_mut::<_Tp>(),
            __size: 0,
            __cap: 0,
            __alloc,
        }
    }

    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut _Tp { (*this).__front_cap }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut _Tp { (*this).__begin }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut _Tp { (*this).__begin.add((*this).__size) }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap }

    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut _Allocator { &raw mut (*this).__alloc }

    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut _Tp) { (*this).__front_cap = __new_first; }

    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut _Tp, __new_end: *mut _Tp) {
        (*this).__begin = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }

    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut _Tp) {
        (*this).__size = rt::ptr_diff(__new_end, (*this).__begin) as usize;
    }

    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap = __new_capacity; }

    #[inline]
    pub unsafe fn __swap_layouts(this: *mut Self, __begin: *mut *mut _Tp, __size: *mut usize, __capacity: *mut usize) {
        swap_ref::<*mut _Tp>(&raw mut (*this).__begin, __begin);
        swap_ref::<usize>(&raw mut (*this).__size, __size);
        swap_ref::<usize>(&raw mut (*this).__cap, __capacity);
    }

    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut _Tp, __n: *mut usize, __capacity: *mut usize) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate::<_Allocator, _Tp>(&raw mut (*this).__alloc, *__first, last, new_begin);
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }
}

impl<_Tp: Copy> __split_buffer_size_layout<__split_buffer<_Tp>, _Tp> {
    #[inline]
    pub unsafe fn __relocate_ptr_ref(this: *mut Self, __first: *mut *mut _Tp, __n: *mut usize, __capacity: *mut usize)
    where
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0> + Destroy<(), (), (), 0, 0, 0>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator::<_Tp, AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[inline]
    pub unsafe fn __relocate_ptr_ref_2(
        this: *mut Self,
        __first: *mut *mut _Tp,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_2::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[inline]
    pub unsafe fn __relocate_ptr_ref_3(this: *mut Self, __first: *mut *mut _Tp, __n: *mut usize, __capacity: *mut usize)
    where
        _Tp: New<*mut _Tp, false, (), (), (), false> + Destroy<(), (), (), 0, 0, 0>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_3::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[inline]
    pub unsafe fn __relocate_ptr_ref_4(this: *mut Self, __first: *mut *mut _Tp, __n: *mut usize, __capacity: *mut usize)
    where
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0> + Destroy<(), (), (), 0, 0, 0>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_4::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[inline]
    pub unsafe fn __relocate_ptr_ref_5(this: *mut Self, __first: *mut *mut _Tp, __n: *mut usize, __capacity: *mut usize)
    where
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_5::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[inline]
    pub unsafe fn __relocate_ptr_ref_6(this: *mut Self, __first: *mut *mut _Tp, __n: *mut usize, __capacity: *mut usize)
    where
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0> + Destroy<(), (), (), 0, 0, 0>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_6::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[inline]
    pub unsafe fn __relocate_ptr_ref_7(
        this: *mut Self,
        __first: *mut *mut _Tp,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_7::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[inline]
    pub unsafe fn __relocate_list_ptr_ref(
        this: *mut Self,
        __first: *mut *mut _Tp,
        __n: *mut usize,
        __capacity: *mut usize,
    ) where
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0> + Destroy<(), (), (), 0, 0, 0>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_list_allocator::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[inline]
    pub unsafe fn __relocate_ptr_ref_8<const N: usize, const M: usize>(
        this: *mut Self,
        __first: *mut *mut _Tp,
        __n: *mut usize,
        __capacity: *mut usize,
    ) where
        _Tp: ConstructCopy<*mut _Tp, N, (), (), (), (), (), (), (), (), (), (), M> + Destroy<(), (), (), 0, 0, 0>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_8::<_Tp, N, M>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __relocate_ptr_ref_9(this: *mut Self, __first: *mut *mut _Tp, __n: *mut usize, __capacity: *mut usize)
    where
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>: rt::Destroy,
        _Tp: Destroy<(), (), (), 0, 0, 0> + ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_9::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __relocate_ptr_ref_10(
        this: *mut Self,
        __first: *mut *mut _Tp,
        __n: *mut usize,
        __capacity: *mut usize,
    ) where
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>: rt::Destroy,
        _Tp: New<*mut _Tp, false, (), (), (), false> + Destroy<(), (), (), 0, 0, 0>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_10::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot_ptr(
        this: *mut Self,
        __pivot: *mut _Tp,
        __first: *mut *mut _Tp,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut _Tp
    where
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0> + Destroy<(), (), (), 0, 0, 0>,
    {
        let result = (*this).__begin;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator::<_Tp, AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size = (*this).__size.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator::<_Tp, AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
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

    #[inline]
    pub unsafe fn __relocate_with_pivot_ptr_2(
        this: *mut Self,
        __pivot: *mut _Tp,
        __first: *mut *mut _Tp,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut _Tp
    where
        _Tp: New<*mut _Tp, false, (), (), (), false> + Destroy<(), (), (), 0, 0, 0>,
    {
        let result = (*this).__begin;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator_3::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size = (*this).__size.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator_3::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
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

    #[inline]
    pub unsafe fn __relocate_with_pivot_ptr_3(
        this: *mut Self,
        __pivot: *mut _Tp,
        __first: *mut *mut _Tp,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut _Tp {
        let result = (*this).__begin;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator_2::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size = (*this).__size.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator_2::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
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

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __relocate_with_pivot_ptr_4(
        this: *mut Self,
        __pivot: *mut _Tp,
        __first: *mut *mut _Tp,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut _Tp
    where
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<_Tp>, *mut _Tp>>: rt::Destroy,
        _Tp: Destroy<(), (), (), 0, 0, 0> + ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        let result = (*this).__begin;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator_9::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size = (*this).__size.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator_9::<_Tp>(
            &raw mut (*this).__front_cap as *mut allocator<_Tp>,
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

impl<T: Copy> __split_buffer_size_layout<__split_buffer<list<T, allocator<T>>>, list<T, allocator<T>>> {
    #[inline]
    pub unsafe fn __relocate_list_ptr_ref_2(
        this: *mut Self,
        __first: *mut *mut list<T, allocator<T>>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_list_allocator_2::<T>(
            &raw mut (*this).__front_cap as *mut allocator<list<T, allocator<T>>>,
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

impl<T: Copy, U: Copy> __split_buffer_size_layout<__split_buffer<pair<T, U>>, pair<T, U>> {
    #[inline]
    pub unsafe fn __relocate_pair_ptr_ref(
        this: *mut Self,
        __first: *mut *mut pair<T, U>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) where
        pair<T, U>: ConstructCopy<*mut pair<T, U>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        U: Destroy<(), (), (), 0, 0, 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_pair_allocator::<T, U>(
            &raw mut (*this).__front_cap as *mut allocator<pair<T, U>>,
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

impl<T: Copy>
    __split_buffer_size_layout<
        __split_buffer<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
        tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
    >
{
    #[inline]
    pub unsafe fn __relocate_list_tuple_ptr_ref(
        this: *mut Self,
        __first: *mut *mut tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) where
        tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>: ConstructCopy<
                *mut tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                0,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                0,
            >,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_list_tuple_allocator::<T>(
            &raw mut (*this).__front_cap as *mut allocator<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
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

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy> __split_buffer_size_layout<__split_buffer<Matcher<T, U>>, Matcher<T, U>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __relocate_matcher_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Matcher<T, U>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) where
        Matcher<T, U>: New<*mut Matcher<T, U>, false, (), (), (), false>,
    {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_matcher_allocator::<T, U>(
            &raw mut (*this).__front_cap as *mut allocator<Matcher<T, U>>,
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

impl<_Tp: Copy, _SplitBuffer: Copy> SetSentinel<_Tp> for __split_buffer_size_layout<_SplitBuffer, _Tp> {
    #[inline(always)]
    unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut _Tp) {
        __split_buffer_size_layout::<_SplitBuffer, _Tp>::__set_sentinel(this, __new_end)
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
pub struct __split_buffer<_Tp> {
    pub base: __split_buffer_size_layout<__split_buffer<_Tp>, _Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SplitBufferPtrAllocator<_Tp> {
    pub base: __split_buffer_pointer_layout<_Tp>,
}

#[cfg(feature = "unittests")]
pub type SplitBufferFn = __split_buffer<AnyInvocable<Impl_2<CoreImplStringView>>>;

#[cfg(feature = "unittests")]
pub type SplitBufferGCedBasicCrossThreadPersistentAllocatorStrongCrossThreadPersistentPolicy =
    __split_buffer<BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type SplitBufferGCedBasicCrossThreadPersistentAllocatorWeakCrossThreadPersistentPolicy =
    __split_buffer<BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type SplitBufferGCedBasicPersistentAllocatorStrongPersistentPolicy =
    __split_buffer<BasicPersistent<GCed, StrongPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type SplitBufferGCedBasicPersistentAllocatorWeakPersistentPolicy =
    __split_buffer<BasicPersistent<GCed, WeakPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type SplitBufferEphemeronKey = __split_buffer<BasicPersistent<EphemeronKey, StrongPersistentPolicy>>;

#[cfg(feature = "v8")]
pub type SplitBufferMicrotaskQueue = __split_buffer<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>;

#[cfg(feature = "unittests")]
pub type SplitBufferStringDictionaryEntryAllocator = __split_buffer<DictionaryEntry<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type SplitBufferWorklistLocal = __split_buffer<WorklistLocal<TaggedHeapObject, 64>>;

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SplitBufferPtrRecyclingZoneAllocator<_Tp> {
    pub base: SplitBufferPointerLayoutPtrRecyclingZoneAllocator<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_2<_Tp, _Allocator> {
    pub base: __split_buffer_size_layout_2<_Tp, _Allocator>,
}

#[cfg(feature = "unittests")]
pub type SplitBufferI32RecyclingZoneAllocator = __split_buffer_2<i32, RecyclingZoneAllocator<i32>>;

#[cfg(feature = "unittests")]
pub type SplitBufferZoneIntAllocator = __split_buffer_2<i32, ZoneAllocator<i32>>;

pub type SplitBufferI32ArrayAllocator = __split_buffer<array<i32, 4>>;

pub type SplitBufferU8ArrayAllocator = __split_buffer<array<u8, 16>>;

#[cfg(feature = "unittests")]
pub type SplitBufferASTNode = __split_buffer<optional_2<ASTNode, OptionalMoveBaseASTNode>>;

pub type SplitBufferI8PairAllocator = __split_buffer<pair<i8, i8>>;

pub type SplitBufferStr = __split_buffer<pair<*const i8, i32>>;

#[cfg(feature = "redline")]
pub type SplitBufferBuiltinGlobal = __split_buffer<pair<*const BuiltinGlobal, *const BuiltinFunction>>;

#[cfg(feature = "v8")]
pub type SplitBufferPendingAssessment = SplitBufferPtrRecyclingZoneAllocator<*mut pair<*const PendingAssessment, i32>>;

pub type SplitBufferVoid = __split_buffer<pair<*const rt::c_void, *const rt::c_void>>;

#[cfg(feature = "unittests")]
pub type SplitBufferHeapObjectHeader = __split_buffer<pair<*mut HeapObjectHeader, bool>>;

pub type SplitBufferF64 = __split_buffer<pair<f64, usize>>;

pub type SplitBufferI32PairAllocatorI32 = __split_buffer<pair<i32, i32>>;

pub type SplitBufferI32PairAllocatorUsize = __split_buffer<pair<i32, usize>>;

#[cfg(feature = "v8")]
pub type SplitBufferI32PairAllocatorLabel = __split_buffer<pair<i32, *mut Label>>;

#[cfg(feature = "v8")]
pub type SplitBufferI32PairAllocatorValueNode = __split_buffer<pair<i32, *mut ValueNode>>;

#[cfg(feature = "v8")]
pub type SplitBufferI32PairAllocatorString16 = __split_buffer<pair<i32, String16>>;

#[cfg(feature = "v8")]
pub type SplitBufferI32PairPtrAllocator = SplitBufferPtrAllocator<*mut pair<i32, V8StackTraceId>>;

#[cfg(feature = "redline")]
pub type SplitBufferBuilderSlot = __split_buffer<pair<BuilderSlot, *mut Statement>>;

pub type SplitBufferU32PairAllocatorF64 = __split_buffer<pair<u32, f64>>;

pub type SplitBufferU32PairAllocatorU8 = __split_buffer<pair<u32, u8>>;

pub type SplitBufferU32PairAllocatorU32 = __split_buffer<pair<u32, u32>>;

#[cfg(feature = "v8")]
pub type SplitBufferU32PairAllocatorWellKnownImport = __split_buffer<pair<u32, WellKnownImport>>;

pub type SplitBufferUsizePairAllocatorStr = __split_buffer<pair<usize, *const i8>>;

pub type SplitBufferUsizePairAllocatorI32 = __split_buffer<pair<usize, i32>>;

pub type SplitBufferUsizePairAllocatorU32 = __split_buffer<pair<usize, u32>>;

pub type SplitBufferUsizePairPtrAllocator = SplitBufferPtrAllocator<*mut pair<usize, usize>>;

pub type SplitBufferUsizePairAllocatorUsize = __split_buffer<pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type SplitBufferUsizePairAllocatorNormalPage = __split_buffer<pair<usize, *mut normal_page::NormalPage>>;

#[cfg(feature = "v8")]
pub type SplitBufferGlobalHandlesNode = __split_buffer<pair<*mut GlobalHandlesNode, PendingPhantomCallback>>;

#[cfg(feature = "v8")]
pub type SplitBufferParallelWorkItem = __split_buffer<pair<ParallelWorkItem, *mut MutablePage>>;

#[cfg(feature = "v8")]
pub type SplitBufferVariable = __split_buffer<pair<*mut variables::Variable, *mut variables::Variable>>;

#[cfg(feature = "v8")]
pub type SplitBufferVariableProxy = __split_buffer<pair<*mut VariableProxy, i32>>;

#[cfg(feature = "unittests")]
pub type SplitBufferLocationOperand = __split_buffer<pair<LocationOperand, LocationOperand>>;

#[cfg(feature = "torque_base")]
pub type SplitBufferSourcePosition = __split_buffer<pair<SourcePosition, SourcePosition>>;

#[cfg(feature = "torque_base")]
pub type SplitBufferTorqueMacro = __split_buffer<pair<*mut TorqueMacro, SourceId>>;

#[cfg(feature = "testing")]
pub type SplitBufferWasmValue = __split_buffer<pair<WasmValue, WasmValue>>;

#[cfg(feature = "v8")]
pub type SplitBufferDefaultForegroundTaskRunnerNestability =
    SplitBufferPtrAllocator<*mut pair<DefaultForegroundTaskRunnerNestability, UniquePtrTask>>;

#[cfg(feature = "v8")]
pub type SplitBufferString16 = __split_buffer<pair<String16, UniquePtrDictionaryValue>>;

#[cfg(feature = "redline")]
pub type SplitBufferProgramPtr = __split_buffer<shared_ptr<Program, *const Program>>;

#[cfg(feature = "v8")]
pub type SplitBufferValue = __split_buffer<shared_ptr<Global<v8_value::Value>>>;

pub type SplitBufferI8SpanAllocator = __split_buffer<span<i8, *const i8>>;

#[cfg(feature = "v8")]
pub type SplitBufferSsubMatch = __split_buffer<sub_match<__wrap_iter<*const i8>>>;

pub type SplitBufferStringView = __split_buffer<basic_string_view<i8, CharTraitsI8>>;

#[cfg(feature = "unittests")]
pub type SplitBufferCopyableAnyTupleAllocator = __split_buffer<tuple_2<CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type SplitBufferElementOfImplCorpusTypeTupleAllocatorCopyableAny =
    __split_buffer<tuple_2<ElementOfImplCorpusType, CopyableAny>>;

pub type SplitBufferElementOfImplCorpusTypeTupleAllocatorU8 = __split_buffer<tuple_2<ElementOfImplCorpusType, u8>>;

pub type SplitBufferI32ListTupleAllocator = __split_buffer<tuple_2<ListI32Allocator, ListI32Allocator>>;

#[cfg(feature = "unittests")]
pub type SplitBufferElementOfImplCorpusTypeTupleVariantTupleListTupleAllocator = __split_buffer<
    tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferList = __split_buffer<tuple_2<ListVariant, ElementOfImplCorpusType>>;

pub type SplitBufferStringTupleAllocator = __split_buffer<tuple<basic_string<i8>>>;

#[cfg(feature = "unittests")]
pub type SplitBufferCopyableAnyTupleTupleAllocator = __split_buffer<tuple<tuple<CopyableAny>>>;

pub type SplitBufferElementOfImplCorpusTypeTupleTupleAllocator = __split_buffer<tuple<tuple<usize>>>;

#[cfg(feature = "unittests")]
pub type SplitBufferElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator =
    __split_buffer<tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>>;

pub type SplitBufferI32VectorTupleAllocator = __split_buffer<tuple_2<VectorI32Allocator, i32>>;

pub type SplitBufferU8TupleAllocator = __split_buffer<tuple_2<u8, ElementOfImplCorpusType>>;

#[cfg(feature = "v8")]
pub type SplitBufferFlag = __split_buffer<tuple_2<*mut Flag, *mut Flag>>;

#[cfg(feature = "unittests")]
pub type SplitBufferI32MatcherAllocator = __split_buffer<Matcher<*const i32, i32>>;

#[cfg(feature = "unittests")]
pub type SplitBufferU8MatcherAllocator = __split_buffer<Matcher<*const u8, u8>>;

#[cfg(feature = "unittests")]
pub type SplitBufferU32MatcherAllocator = __split_buffer<Matcher<*const u32, u32>>;

#[cfg(feature = "unittests")]
pub type SplitBufferU16 = __split_buffer<Matcher<*const u16, u16>>;

#[cfg(feature = "unittests")]
pub type SplitBufferTryAbortResult = __split_buffer<Matcher<*const TryAbortResult, TryAbortResult>>;

#[cfg(feature = "unittests")]
pub type SplitBufferBasicBlock = __split_buffer<Matcher<*const *mut BasicBlock, *mut BasicBlock>>;

#[cfg(feature = "unittests")]
pub type SplitBufferNode = __split_buffer<Matcher<*const *mut node::Node, *mut node::Node>>;

#[cfg(feature = "unittests")]
pub type SplitBufferInstantiationInfo =
    __split_buffer<ParameterizedTestSuiteInfoInstantiationInfo<RandomNumberGeneratorTest, i32>>;

#[cfg(feature = "unittests")]
pub type SplitBufferInstantiationInfo_2 = __split_buffer<
    ParameterizedTestSuiteInfoInstantiationInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, FunctionId>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferInstantiationInfo_3 =
    __split_buffer<ParameterizedTestSuiteInfoInstantiationInfo<ExperimentalFlagImplicationTest, FlagAndName>>;

#[cfg(feature = "unittests")]
pub type SplitBufferInstantiationInfo_4 =
    __split_buffer<ParameterizedTestSuiteInfoInstantiationInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>>;

#[cfg(feature = "unittests")]
pub type SplitBufferInstantiationInfo_5 =
    __split_buffer<ParameterizedTestSuiteInfoInstantiationInfo<CommonSharedOperatorTest, SharedOperator>>;

#[cfg(feature = "unittests")]
pub type SplitBufferInstantiationInfo_6 = __split_buffer<
    ParameterizedTestSuiteInfoInstantiationInfo<JSSharedOperatorTest, js_operator_unittest::SharedOperator>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferInstantiationInfo_7 = __split_buffer<
    ParameterizedTestSuiteInfoInstantiationInfo<MachineStoreOperatorTest, TupleMachineRepresentationTuple>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferInstantiationInfo_8 =
    __split_buffer<ParameterizedTestSuiteInfoInstantiationInfo<SimplifiedElementAccessOperatorTest, ElementAccess>>;

#[cfg(feature = "unittests")]
pub type SplitBufferInstantiationInfo_9 =
    __split_buffer<ParameterizedTestSuiteInfoInstantiationInfo<SimplifiedPureOperatorTest, PureOperator>>;

#[cfg(feature = "unittests")]
pub type SplitBufferInstantiationInfo_10 =
    __split_buffer<ParameterizedTestSuiteInfoInstantiationInfo<BytecodeGeneratorTest, path>>;

#[cfg(feature = "unittests")]
pub type SplitBufferInstantiationInfo_11 = __split_buffer<
    ParameterizedTestSuiteInfoInstantiationInfo<FunctionBodyDecoderTestAtomicInvalid, TupleBoolValueType>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferInstantiationInfo_12 = __split_buffer<
    ParameterizedTestSuiteInfoInstantiationInfo<
        FunctionBodyDecoderTestAtomicInvalidPacked,
        TupleSharedFlagStrongAliasValueType,
    >,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferInstantiationInfo_13 = __split_buffer<
    ParameterizedTestSuiteInfoInstantiationInfo<FunctionBodyDecoderTestAtomicRMWInvalid, TupleBoolValueType>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferInstantiationInfo_14 =
    __split_buffer<ParameterizedTestSuiteInfoInstantiationInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>>;

#[cfg(feature = "unittests")]
pub type SplitBufferInstantiationInfo_15 =
    __split_buffer<ParameterizedTestSuiteInfoInstantiationInfo<FunctionBodyDecoderTestTable64, AddressType>>;

#[cfg(feature = "unittests")]
pub type SplitBufferInstantiationInfo_16 =
    __split_buffer<ParameterizedTestSuiteInfoInstantiationInfo<TrapHandlerTest, TrapHandlerStyle>>;

#[cfg(feature = "unittests")]
pub type SplitBufferInstantiationInfo_17 =
    __split_buffer<ParameterizedTestSuiteInfoInstantiationInfo<WasmUseCounterTest, CompileType>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SplitBufferUsizeAllocator {
    pub base: __split_buffer_size_layout<SplitBufferUsizeAllocator, usize>,
}

#[cfg(feature = "v8")]
pub type SplitBufferJSDispatchHandle = __split_buffer<StrongAlias<JSDispatchHandleAliasTag, u32>>;

#[cfg(feature = "v8")]
pub type SplitBufferDeclarationParsingResultDeclaration =
    __split_buffer<DeclarationParsingResultDeclaration<Parser, *mut ast::Expression>>;

#[cfg(feature = "v8")]
pub type SplitBufferSegmentedTableSegment = __split_buffer<SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type SplitBufferSegmentedTableSegment_2 =
    __split_buffer<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type SplitBufferSegmentedTableSegment_3 = __split_buffer<SegmentedTableSegment<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type SplitBufferSegmentedTableSegment_4 = __split_buffer<SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "v8")]
pub type SplitBufferTaggedImpl = __split_buffer<TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSnapshotData =
    SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type SplitBufferSnapshotData_2 =
    SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>>;

#[cfg(feature = "v8")]
pub type SplitBufferSnapshotData_3 =
    SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type SplitBufferSnapshotData_4 =
    SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type SplitBufferSnapshotData_5 = SplitBufferPtrRecyclingZoneAllocator<
    *mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSnapshotData_6 = SplitBufferPtrRecyclingZoneAllocator<
    *mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferSnapshotData_7 =
    SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>>;

#[cfg(feature = "unittests")]
pub type SplitBufferBool = SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableEntry<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type SplitBufferI32SnapshotTableEntryPtrRecyclingZoneAllocator =
    SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>>;

#[cfg(feature = "v8")]
pub type SplitBufferOpIndex = SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableEntry<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type SplitBufferOpIndex_2 = SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableEntry<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type SplitBufferOpIndex_3 =
    SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>>;

#[cfg(feature = "v8")]
pub type SplitBufferStoreObservability =
    SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type SplitBufferValueNode =
    SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableEntry<*mut ValueNode, ObjectField>>;

#[cfg(feature = "unittests")]
pub type SplitBufferStackEntry = __split_buffer<IteratorStackEntry<i32, i32>>;

#[cfg(feature = "v8")]
pub type SplitBufferStackEntry_2 = __split_buffer<IteratorStackEntry<*mut ValueNode, Range>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SplitBufferConstructTransaction<_Tp, _Allocator, T> {
    pub __pos: *mut _Tp,
    pub __end: *mut _Tp,
    pub __parent: *mut T,
    pub _of: std::marker::PhantomData<_Allocator>,
}

impl<_Tp: Copy, _Allocator: Copy, T: Copy> SplitBufferConstructTransaction<_Tp, _Allocator, T> {
    #[inline]
    pub unsafe fn new(__parent: *mut T, __p: *mut _Tp, __n: usize) -> Self {
        Self { __pos: __p, __end: __p.add(__n), __parent, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy<U: Copy>(this: *mut Self)
    where
        U: SetSentinel<_Tp>,
    {
        <U as SetSentinel<_Tp>>::__set_sentinel((*this).__parent as *mut U, (*this).__pos);
    }
}

impl rt::Destroy for SplitBufferConstructTransactionStringPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionStringPtrAllocator) {
        SplitBufferConstructTransactionStringPtrAllocator::destroy::<__split_buffer_pointer_layout<*mut basic_string<i8>>>(
            this,
        )
    }
}

impl rt::Destroy for SplitBufferConstructTransactionStringAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionStringAllocator) {
        SplitBufferConstructTransactionStringAllocator::destroy::<SplitBufferSizeLayoutStringAllocator>(this)
    }
}

impl<T: Copy> SplitBufferPtrAllocator<*mut T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __split_buffer_pointer_layout::<*mut T>::new() } }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_pointer_layout::<*mut T>::begin(this as *mut __split_buffer_pointer_layout<*mut T>),
        );
    }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut *mut T {
        __split_buffer_pointer_layout::<*mut T>::begin(this as *mut __split_buffer_pointer_layout<*mut T>)
    }

    #[inline]
    pub unsafe fn pop_front(this: *mut Self) {
        Self::__destruct_at_begin(
            this,
            __split_buffer_pointer_layout::<*mut T>::begin(this as *mut __split_buffer_pointer_layout<*mut T>).add(1),
        );
    }

    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_pointer_layout::<*mut T>::end(this as *mut __split_buffer_pointer_layout<*mut T>).sub(1),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_begin(this: *mut Self, __new_begin: *mut *mut T) {
        Self::__destruct_at_begin_with_true_type(
            this,
            __new_begin,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut T) {
        Self::__destruct_at_end_with_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        __split_buffer_pointer_layout::<*mut T>::__swap_without_allocator(
            this as *mut __split_buffer_pointer_layout<*mut T>,
            &raw mut (*__other).base,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end(
        this: *mut Self,
        __first: move_iterator<*mut *mut T>,
        __last: move_iterator<*mut *mut T>,
    ) where
        SplitBufferConstructTransaction<*mut T, allocator<*mut T>, Self>: rt::Destroy,
    {
        Self::__construct_at_end_with_size(
            this,
            __first,
            distance::<move_iterator<*mut *mut T>>(__first, __last) as usize,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_2(
        this: *mut Self,
        __first: move_iterator<*mut *mut T>,
        __last: move_iterator<*mut *mut T>,
    ) where
        SplitBufferConstructTransaction<*mut T, allocator<*mut T>, Self>: rt::Destroy,
    {
        Self::__construct_at_end_with_size_2(
            this,
            __first,
            distance::<move_iterator<*mut *mut T>>(__first, __last) as usize,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_with_size(this: *mut Self, mut __first: move_iterator<*mut *mut T>, __n: usize)
    where
        SplitBufferConstructTransaction<*mut T, allocator<*mut T>, Self>: rt::Destroy,
    {
        rt::scoped!(
            SplitBufferConstructTransaction<*mut T, allocator<*mut T>, Self>,
            tx = SplitBufferConstructTransaction::<*mut T, allocator<*mut T>, SplitBufferPtrAllocator<*mut T>>::new(
                this,
                __split_buffer_pointer_layout::<*mut T>::end(this as *mut __split_buffer_pointer_layout<*mut T>),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<*mut T>>::construct_ref_3::<allocator<*mut T>, *mut T>(
                *__split_buffer_pointer_layout::<*mut T>::__get_allocator(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                ),
                tx.__pos,
                *move_iterator::<*mut *mut T>::deref(&raw const __first),
            );
            tx.__pos = tx.__pos.add(1);
            move_iterator::<*mut *mut T>::inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_2(this: *mut Self, mut __first: move_iterator<*mut *mut T>, __n: usize)
    where
        SplitBufferConstructTransaction<*mut T, allocator<*mut T>, Self>: rt::Destroy,
    {
        rt::scoped!(
            SplitBufferConstructTransaction<*mut T, allocator<*mut T>, Self>,
            tx = SplitBufferConstructTransaction::<*mut T, allocator<*mut T>, SplitBufferPtrAllocator<*mut T>>::new(
                this,
                __split_buffer_pointer_layout::<*mut T>::end(this as *mut __split_buffer_pointer_layout<*mut T>),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<*mut T>>::construct_allocator_ref_8::<*mut T>(
                *__split_buffer_pointer_layout::<*mut T>::__get_allocator(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                ),
                tx.__pos,
                *move_iterator::<*mut *mut T>::deref(&raw const __first),
            );
            tx.__pos = tx.__pos.add(1);
            move_iterator::<*mut *mut T>::inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_begin_with_true_type(
        this: *mut Self,
        __new_begin: *mut *mut T,
        p2: integral_constant<bool>,
    ) {
        __split_buffer_pointer_layout::<*mut T>::__set_valid_range(
            this as *mut __split_buffer_pointer_layout<*mut T>,
            __new_begin,
            __split_buffer_pointer_layout::<*mut T>::end(this as *mut __split_buffer_pointer_layout<*mut T>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type(
        this: *mut Self,
        __new_last: *mut *mut T,
        p2: integral_constant<bool>,
    ) {
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        let end = __new_last;
        __split_buffer_pointer_layout::<*mut T>::__set_sentinel(
            this as *mut __split_buffer_pointer_layout<*mut T>,
            end,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator<*mut T>) {
        *(this as *mut __split_buffer_pointer_layout<*mut T>) =
            __split_buffer_pointer_layout::<*mut T>::with_alloc(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_ref::<allocator<*mut T>, *mut T>(
                __split_buffer_pointer_layout::<*mut T>::__get_allocator(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                ),
                __cap,
            );
            __split_buffer_pointer_layout::<*mut T>::__set_data(
                this as *mut __split_buffer_pointer_layout<*mut T>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin =
            __split_buffer_pointer_layout::<*mut T>::__front_cap(this as *mut __split_buffer_pointer_layout<*mut T>)
                .add(__start);
        __split_buffer_pointer_layout::<*mut T>::__set_valid_range(
            this as *mut __split_buffer_pointer_layout<*mut T>,
            begin,
            begin,
        );
        __split_buffer_pointer_layout::<*mut T>::__set_capacity(
            this as *mut __split_buffer_pointer_layout<*mut T>,
            __cap,
        );
    }

    #[inline]
    pub unsafe fn construct_2(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator<*mut T>) {
        *(this as *mut __split_buffer_pointer_layout<*mut T>) =
            __split_buffer_pointer_layout::<*mut T>::with_alloc(__a);
        if __cap > 0 {
            let allocation: __allocation_result<*mut *mut T> = __allocate_at_least_ref_allocator_2::<*mut T>(
                __split_buffer_pointer_layout::<*mut T>::__get_allocator(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                ),
                __cap,
            );
            __split_buffer_pointer_layout::<*mut T>::__set_data(
                this as *mut __split_buffer_pointer_layout<*mut T>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin: *mut *mut T =
            __split_buffer_pointer_layout::<*mut T>::__front_cap(this as *mut __split_buffer_pointer_layout<*mut T>)
                .add(__start);
        __split_buffer_pointer_layout::<*mut T>::__set_valid_range(
            this as *mut __split_buffer_pointer_layout<*mut T>,
            begin,
            begin,
        );
        __split_buffer_pointer_layout::<*mut T>::__set_capacity(
            this as *mut __split_buffer_pointer_layout<*mut T>,
            __cap,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_pointer_layout::<*mut T>::__front_cap(this as *mut __split_buffer_pointer_layout<*mut T>)
            .is_null()
        {
            allocator_traits::<allocator<*mut T>>::deallocate::<*mut T>(
                __split_buffer_pointer_layout::<*mut T>::__get_allocator(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                ),
                __split_buffer_pointer_layout::<*mut T>::__front_cap(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                ),
                __split_buffer_pointer_layout::<*mut T>::capacity(this as *const __split_buffer_pointer_layout<*mut T>),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_pointer_layout::<*mut T>::__front_cap(this as *mut __split_buffer_pointer_layout<*mut T>)
            .is_null()
        {
            allocator_traits::<allocator<*mut T>>::deallocate_allocator_ref(
                __split_buffer_pointer_layout::<*mut T>::__get_allocator(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                ),
                __split_buffer_pointer_layout::<*mut T>::__front_cap(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                ),
                __split_buffer_pointer_layout::<*mut T>::capacity(this as *const __split_buffer_pointer_layout<*mut T>),
            );
        }
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __x: *mut Self) {
        __split_buffer_pointer_layout::<*mut T>::swap(
            this as *mut __split_buffer_pointer_layout<*mut T>,
            __x as *mut __split_buffer_pointer_layout<*mut T>,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_front(this: *mut Self, __args: *mut *mut T)
    where
        SplitBufferConstructTransaction<*mut T, allocator<*mut T>, Self>: rt::Destroy,
        Self: rt::Destroy,
    {
        if __split_buffer_pointer_layout::<*mut T>::__front_spare(this as *const __split_buffer_pointer_layout<*mut T>)
            == 0
        {
            let end = __split_buffer_pointer_layout::<*mut T>::end(this as *mut __split_buffer_pointer_layout<*mut T>);
            if __split_buffer_pointer_layout::<*mut T>::__back_spare(
                this as *const __split_buffer_pointer_layout<*mut T>,
            ) > 0
            {
                // The elements are pressed up against the front of the buffer: we need to move them back a
                // little bit to make `emplace_front` have amortised O(1) complexity.
                let mut d = __split_buffer_pointer_layout::<*mut T>::__back_spare(
                    this as *const __split_buffer_pointer_layout<*mut T>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                let new_end = end.offset(d);
                __split_buffer_pointer_layout::<*mut T>::__set_valid_range(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                    move_backward::<*mut *mut T, 0>(
                        __split_buffer_pointer_layout::<*mut T>::begin(
                            this as *mut __split_buffer_pointer_layout<*mut T>,
                        ),
                        end,
                        new_end,
                    ),
                    new_end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout::<*mut T>::capacity(
                        this as *const __split_buffer_pointer_layout<*mut T>,
                    ))
                    .max(1);
                rt::object!(
                    t = Self::construct(
                        c,
                        c.wrapping_add(3) / 4,
                        *__split_buffer_pointer_layout::<*mut T>::__get_allocator(
                            this as *mut __split_buffer_pointer_layout<*mut T>
                        )
                    )
                );
                Self::__construct_at_end(
                    t,
                    move_iterator::<*mut *mut T>::new(__split_buffer_pointer_layout::<*mut T>::begin(
                        this as *mut __split_buffer_pointer_layout<*mut T>,
                    )),
                    move_iterator::<*mut *mut T>::new(end),
                );
                __split_buffer_pointer_layout::<*mut T>::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                    t as *mut __split_buffer_pointer_layout<*mut T>,
                );
            }
        }
        allocator_traits::<allocator<*mut T>>::construct_ref_3::<allocator<*mut T>, *mut T>(
            *__split_buffer_pointer_layout::<*mut T>::__get_allocator(
                this as *mut __split_buffer_pointer_layout<*mut T>,
            ),
            __split_buffer_pointer_layout::<*mut T>::begin(this as *mut __split_buffer_pointer_layout<*mut T>).sub(1),
            *__args,
        );
        __split_buffer_pointer_layout::<*mut T>::__set_valid_range_usize(
            this as *mut __split_buffer_pointer_layout<*mut T>,
            __split_buffer_pointer_layout::<*mut T>::begin(this as *mut __split_buffer_pointer_layout<*mut T>).sub(1),
            __split_buffer_pointer_layout::<*mut T>::size(this as *const __split_buffer_pointer_layout<*mut T>)
                .wrapping_add(1),
        );
    }

    #[inline]
    pub unsafe fn emplace_front_2(this: *mut Self, __args: *mut *mut T)
    where
        SplitBufferConstructTransaction<*mut T, allocator<*mut T>, Self>: rt::Destroy,
        Self: rt::Destroy,
    {
        if __split_buffer_pointer_layout::<*mut T>::__front_spare(this as *const __split_buffer_pointer_layout<*mut T>)
            == 0
        {
            let end: *mut *mut T =
                __split_buffer_pointer_layout::<*mut T>::end(this as *mut __split_buffer_pointer_layout<*mut T>);
            if __split_buffer_pointer_layout::<*mut T>::__back_spare(
                this as *const __split_buffer_pointer_layout<*mut T>,
            ) > 0
            {
                // The elements are pressed up against the front of the buffer: we need to move them back a
                // little bit to make `emplace_front` have amortised O(1) complexity.
                let mut d = __split_buffer_pointer_layout::<*mut T>::__back_spare(
                    this as *const __split_buffer_pointer_layout<*mut T>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                let new_end = end.offset(d);
                __split_buffer_pointer_layout::<*mut T>::__set_valid_range(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                    move_backward_ptr_ptr::<*mut T>(
                        __split_buffer_pointer_layout::<*mut T>::begin(
                            this as *mut __split_buffer_pointer_layout<*mut T>,
                        ),
                        end,
                        new_end,
                    ),
                    new_end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout::<*mut T>::capacity(
                        this as *const __split_buffer_pointer_layout<*mut T>,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::construct_2(
                    t,
                    c,
                    c.wrapping_add(3) / 4,
                    *__split_buffer_pointer_layout::<*mut T>::__get_allocator(
                        this as *mut __split_buffer_pointer_layout<*mut T>,
                    ),
                );
                let _t = rt::guard(t);
                Self::__construct_at_end_2(
                    t,
                    move_iterator::<*mut *mut T>::new(__split_buffer_pointer_layout::<*mut T>::begin(
                        this as *mut __split_buffer_pointer_layout<*mut T>,
                    )),
                    move_iterator::<*mut *mut T>::new(end),
                );
                __split_buffer_pointer_layout::<*mut T>::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                    t as *mut __split_buffer_pointer_layout<*mut T>,
                );
            }
        }
        allocator_traits::<allocator<*mut T>>::construct_allocator_ref_8::<*mut T>(
            *__split_buffer_pointer_layout::<*mut T>::__get_allocator(
                this as *mut __split_buffer_pointer_layout<*mut T>,
            ),
            __split_buffer_pointer_layout::<*mut T>::begin(this as *mut __split_buffer_pointer_layout<*mut T>).sub(1),
            *__args,
        );
        __split_buffer_pointer_layout::<*mut T>::__set_valid_range_usize(
            this as *mut __split_buffer_pointer_layout<*mut T>,
            __split_buffer_pointer_layout::<*mut T>::begin(this as *mut __split_buffer_pointer_layout<*mut T>).sub(1),
            __split_buffer_pointer_layout::<*mut T>::size(this as *const __split_buffer_pointer_layout<*mut T>)
                .wrapping_add(1),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back(this: *mut Self, __args: *mut *mut T)
    where
        SplitBufferConstructTransaction<*mut T, allocator<*mut T>, Self>: rt::Destroy,
        Self: rt::Destroy,
    {
        let mut end = __split_buffer_pointer_layout::<*mut T>::end(this as *mut __split_buffer_pointer_layout<*mut T>);
        if __split_buffer_pointer_layout::<*mut T>::__back_spare(this as *const __split_buffer_pointer_layout<*mut T>)
            == 0
        {
            if __split_buffer_pointer_layout::<*mut T>::__front_spare(
                this as *const __split_buffer_pointer_layout<*mut T>,
            ) > 0
            {
                let mut d = __split_buffer_pointer_layout::<*mut T>::__front_spare(
                    this as *const __split_buffer_pointer_layout<*mut T>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move_::<*mut *mut T, *mut *mut T, 0>(
                    __split_buffer_pointer_layout::<*mut T>::begin(this as *mut __split_buffer_pointer_layout<*mut T>),
                    end,
                    __split_buffer_pointer_layout::<*mut T>::begin(this as *mut __split_buffer_pointer_layout<*mut T>)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_pointer_layout::<*mut T>::__set_valid_range(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                    __split_buffer_pointer_layout::<*mut T>::begin(this as *mut __split_buffer_pointer_layout<*mut T>)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout::<*mut T>::capacity(
                        this as *const __split_buffer_pointer_layout<*mut T>,
                    ))
                    .max(1);
                rt::object!(
                    t = Self::construct(
                        c,
                        c / 4,
                        *__split_buffer_pointer_layout::<*mut T>::__get_allocator(
                            this as *mut __split_buffer_pointer_layout<*mut T>
                        )
                    )
                );
                Self::__construct_at_end(
                    t,
                    move_iterator::<*mut *mut T>::new(__split_buffer_pointer_layout::<*mut T>::begin(
                        this as *mut __split_buffer_pointer_layout<*mut T>,
                    )),
                    move_iterator::<*mut *mut T>::new(end),
                );
                __split_buffer_pointer_layout::<*mut T>::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                    t as *mut __split_buffer_pointer_layout<*mut T>,
                );
            }
        }
        allocator_traits::<allocator<*mut T>>::construct_ref_3::<allocator<*mut T>, *mut T>(
            *__split_buffer_pointer_layout::<*mut T>::__get_allocator(
                this as *mut __split_buffer_pointer_layout<*mut T>,
            ),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_pointer_layout::<*mut T>::__set_sentinel(
            this as *mut __split_buffer_pointer_layout<*mut T>,
            end,
        );
    }

    #[inline]
    pub unsafe fn emplace_back_2(this: *mut Self, __args: *mut *mut T)
    where
        SplitBufferConstructTransaction<*mut T, allocator<*mut T>, Self>: rt::Destroy,
        Self: rt::Destroy,
    {
        let mut end: *mut *mut T =
            __split_buffer_pointer_layout::<*mut T>::end(this as *mut __split_buffer_pointer_layout<*mut T>);
        if __split_buffer_pointer_layout::<*mut T>::__back_spare(this as *const __split_buffer_pointer_layout<*mut T>)
            == 0
        {
            if __split_buffer_pointer_layout::<*mut T>::__front_spare(
                this as *const __split_buffer_pointer_layout<*mut T>,
            ) > 0
            {
                let mut d = __split_buffer_pointer_layout::<*mut T>::__front_spare(
                    this as *const __split_buffer_pointer_layout<*mut T>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move_ptr_ptr::<*mut T>(
                    __split_buffer_pointer_layout::<*mut T>::begin(this as *mut __split_buffer_pointer_layout<*mut T>),
                    end,
                    __split_buffer_pointer_layout::<*mut T>::begin(this as *mut __split_buffer_pointer_layout<*mut T>)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_pointer_layout::<*mut T>::__set_valid_range(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                    __split_buffer_pointer_layout::<*mut T>::begin(this as *mut __split_buffer_pointer_layout<*mut T>)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout::<*mut T>::capacity(
                        this as *const __split_buffer_pointer_layout<*mut T>,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::construct_2(
                    t,
                    c,
                    c / 4,
                    *__split_buffer_pointer_layout::<*mut T>::__get_allocator(
                        this as *mut __split_buffer_pointer_layout<*mut T>,
                    ),
                );
                let _t = rt::guard(t);
                Self::__construct_at_end_2(
                    t,
                    move_iterator::<*mut *mut T>::new(__split_buffer_pointer_layout::<*mut T>::begin(
                        this as *mut __split_buffer_pointer_layout<*mut T>,
                    )),
                    move_iterator::<*mut *mut T>::new(end),
                );
                __split_buffer_pointer_layout::<*mut T>::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout<*mut T>,
                    t as *mut __split_buffer_pointer_layout<*mut T>,
                );
            }
        }
        allocator_traits::<allocator<*mut T>>::construct_allocator_ref_8::<*mut T>(
            *__split_buffer_pointer_layout::<*mut T>::__get_allocator(
                this as *mut __split_buffer_pointer_layout<*mut T>,
            ),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_pointer_layout::<*mut T>::__set_sentinel(
            this as *mut __split_buffer_pointer_layout<*mut T>,
            end,
        );
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> SplitBufferPtrRecyclingZoneAllocator<*mut T> {
    #[inline]
    pub unsafe fn new(__a: RecyclingZoneAllocator<*mut T>) -> Self {
        Self { base: SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::new(__a) }
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::begin(
                this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            ),
        );
    }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut *mut T {
        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::begin(
            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
        )
    }

    #[inline]
    pub unsafe fn pop_front(this: *mut Self) {
        Self::__destruct_at_begin(
            this,
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::begin(
                this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            )
            .add(1),
        );
    }

    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::end(
                this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            )
            .sub(1),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_begin(this: *mut Self, __new_begin: *mut *mut T) {
        Self::__destruct_at_begin_with_true_type(
            this,
            __new_begin,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut T) {
        Self::__destruct_at_end_with_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__swap_without_allocator(
            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            &raw mut (*__other).base,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end(
        this: *mut Self,
        __first: move_iterator<*mut *mut T>,
        __last: move_iterator<*mut *mut T>,
    ) where
        SplitBufferConstructTransaction<*mut T, RecyclingZoneAllocator<*mut T>, Self>: rt::Destroy,
    {
        Self::__construct_at_end_with_size(
            this,
            __first,
            distance::<move_iterator<*mut *mut T>>(__first, __last) as usize,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size(this: *mut Self, mut __first: move_iterator<*mut *mut T>, __n: usize)
    where
        SplitBufferConstructTransaction<*mut T, RecyclingZoneAllocator<*mut T>, Self>: rt::Destroy,
    {
        rt::scoped!(
            SplitBufferConstructTransaction<*mut T, RecyclingZoneAllocator<*mut T>, Self>,
            tx = SplitBufferConstructTransaction::<
                *mut T,
                RecyclingZoneAllocator<*mut T>,
                SplitBufferPtrRecyclingZoneAllocator<*mut T>,
            >::new(
                this,
                SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::end(
                    this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>
                ),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<RecyclingZoneAllocator<*mut T>>::construct_ref_3::<
                *mut RecyclingZoneAllocator<*mut T>,
                *mut T,
            >(
                SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__get_allocator(
                    this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                ),
                tx.__pos,
                *move_iterator::<*mut *mut T>::deref(&raw const __first),
            );
            tx.__pos = tx.__pos.add(1);
            move_iterator::<*mut *mut T>::inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_begin_with_true_type(
        this: *mut Self,
        __new_begin: *mut *mut T,
        p2: integral_constant<bool>,
    ) {
        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__set_valid_range(
            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            __new_begin,
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::end(
                this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type(
        this: *mut Self,
        __new_last: *mut *mut T,
        p2: integral_constant<bool>,
    ) {
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        let end = __new_last;
        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__set_sentinel(
            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            end,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut __cap: usize, __start: usize, __a: RecyclingZoneAllocator<*mut T>) {
        *(this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>) =
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_ref::<RecyclingZoneAllocator<*mut T>, *mut T>(
                SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__get_allocator(
                    this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                ),
                __cap,
            );
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__set_data(
                this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin = SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__front_cap(
            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
        )
        .add(__start);
        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__set_valid_range(
            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            begin,
            begin,
        );
        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__set_capacity(
            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            __cap,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::clear(this);
        if !SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__front_cap(
            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
        )
        .is_null()
        {
            allocator_traits::<RecyclingZoneAllocator<*mut T>>::deallocate::<*mut T>(
                SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__get_allocator(
                    this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                ),
                SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__front_cap(
                    this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                ),
                SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::capacity(
                    this as *const SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn new_move(__c: *mut Self) -> Self {
        let this = Self { base: (*__c).base };
        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__reset(
            __c as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
        );
        this
    }

    #[inline]
    pub unsafe fn emplace_front(this: *mut Self, __args: *mut *mut T)
    where
        SplitBufferConstructTransaction<*mut T, RecyclingZoneAllocator<*mut T>, Self>: rt::Destroy,
    {
        if SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__front_spare(
            this as *const SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
        ) == 0
        {
            let end = SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::end(
                this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            );
            if SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__back_spare(
                this as *const SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            ) > 0
            {
                // The elements are pressed up against the front of the buffer: we need to move them back a
                // little bit to make `emplace_front` have amortised O(1) complexity.
                let mut d = SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__back_spare(
                    this as *const SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                let new_end = end.offset(d);
                SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__set_valid_range(
                    this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                    move_backward::<*mut *mut T, 0>(
                        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::begin(
                            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                        ),
                        end,
                        new_end,
                    ),
                    new_end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::capacity(
                        this as *const SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                    ))
                    .max(1);
                rt::object!(
                    t = Self::construct(
                        c,
                        c.wrapping_add(3) / 4,
                        *SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__get_allocator(
                            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>
                        )
                    )
                );
                Self::__construct_at_end(
                    t,
                    move_iterator::<*mut *mut T>::new(
                        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::begin(
                            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                        ),
                    ),
                    move_iterator::<*mut *mut T>::new(end),
                );
                SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__swap_without_allocator(
                    this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                    t as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                );
            }
        }
        allocator_traits::<RecyclingZoneAllocator<*mut T>>::construct_ref_3::<
            *mut RecyclingZoneAllocator<*mut T>,
            *mut T,
        >(
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__get_allocator(
                this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            ),
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::begin(
                this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            )
            .sub(1),
            *__args,
        );
        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__set_valid_range_usize(
            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::begin(
                this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            )
            .sub(1),
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::size(
                this as *const SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            )
            .wrapping_add(1),
        );
    }

    #[inline]
    pub unsafe fn emplace_back(this: *mut Self, __args: *mut *mut T)
    where
        SplitBufferConstructTransaction<*mut T, RecyclingZoneAllocator<*mut T>, Self>: rt::Destroy,
    {
        let mut end = SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::end(
            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
        );
        if SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__back_spare(
            this as *const SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
        ) == 0
        {
            if SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__front_spare(
                this as *const SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            ) > 0
            {
                let mut d = SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__front_spare(
                    this as *const SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move_::<*mut *mut T, *mut *mut T, 0>(
                    SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::begin(
                        this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                    ),
                    end,
                    SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::begin(
                        this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                    )
                    .offset(d.wrapping_neg()),
                );
                SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__set_valid_range(
                    this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                    SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::begin(
                        this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::capacity(
                        this as *const SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                    ))
                    .max(1);
                rt::object!(
                    t = Self::construct(
                        c,
                        c / 4,
                        *SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__get_allocator(
                            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>
                        )
                    )
                );
                Self::__construct_at_end(
                    t,
                    move_iterator::<*mut *mut T>::new(
                        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::begin(
                            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                        ),
                    ),
                    move_iterator::<*mut *mut T>::new(end),
                );
                SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__swap_without_allocator(
                    this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                    t as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
                );
            }
        }
        allocator_traits::<RecyclingZoneAllocator<*mut T>>::construct_ref_3::<
            *mut RecyclingZoneAllocator<*mut T>,
            *mut T,
        >(
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__get_allocator(
                this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            ),
            end,
            *__args,
        );
        end = end.add(1);
        SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut T>::__set_sentinel(
            this as *mut SplitBufferPointerLayoutPtrRecyclingZoneAllocator<*mut T>,
            end,
        );
    }
}

impl<_Tp: Copy> __split_buffer<_Tp> {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                this as *mut __split_buffer_size_layout<Self, _Tp>,
            ),
        );
    }

    #[inline]
    pub unsafe fn clear_2<T: Copy>(this: *mut Self)
    where
        _Tp: Destroy<T, (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_ptr::<T>(
            this,
            __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                this as *mut __split_buffer_size_layout<Self, _Tp>,
            ),
        );
    }

    #[inline]
    pub unsafe fn clear_7(this: *mut Self)
    where
        _Tp: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_ptr_2(
            this,
            __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                this as *mut __split_buffer_size_layout<Self, _Tp>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut _Tp) {
        Self::__destruct_at_end_with_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ptr<T: Copy>(this: *mut Self, __new_last: *mut _Tp)
    where
        _Tp: Destroy<T, (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_with_false_type_ptr::<T>(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ptr_2(this: *mut Self, __new_last: *mut _Tp)
    where
        _Tp: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_with_false_type_ptr_2(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    ///  Default constructs __n objects starting at `end()`
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == size() + __n
    #[inline]
    pub unsafe fn __construct_at_end(this: *mut Self, __n: usize)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        allocator_traits<allocator<_Tp>>: Construct_3<allocator<_Tp>, _Tp>,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            <allocator_traits<allocator<_Tp>> as Construct_3<allocator<_Tp>, _Tp>>::construct(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
            );
            tx.__pos = tx.__pos.add(1);
        }
    }

    ///  Copy constructs __n objects starting at `end()` from __x
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == old size() + __n
    ///  Postcondition:  [i] == __x for all i in [size() - __n, __n)
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_with_x(this: *mut Self, __n: usize, __x: *const _Tp)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct_ref_3::<allocator<_Tp>, _Tp>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
                *__x,
            );
            tx.__pos = tx.__pos.add(1);
        }
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __construct_at_end_ptr_ptr_ptr_move_iterator(
        this: *mut Self,
        __first: move_iterator<*mut _Tp>,
        __last: move_iterator<*mut _Tp>,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        Self::__construct_at_end_with_size_ptr_ptr_move_iterator(
            this,
            __first,
            distance::<move_iterator<*mut _Tp>>(__first, __last) as usize,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_ptr(
        this: *mut Self,
        __first: move_iterator<*mut _Tp>,
        __last: move_iterator<*mut _Tp>,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        Self::__construct_at_end_with_size_ptr_move_iterator(
            this,
            __first,
            distance::<move_iterator<*mut _Tp>>(__first, __last) as usize,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_ptr_ptr_move_iterator(
        this: *mut Self,
        __first: move_iterator<*mut _Tp>,
        __last: move_iterator<*mut _Tp>,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        Self::__construct_at_end_with_size_ptr_move_iterator_2(
            this,
            __first,
            distance::<move_iterator<*mut _Tp>>(__first, __last) as usize,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_ptr_ptr_move_iterator_2(
        this: *mut Self,
        __first: move_iterator<*mut _Tp>,
        __last: move_iterator<*mut _Tp>,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: New<*mut _Tp, false, (), (), (), false>,
    {
        Self::__construct_at_end_with_size_move_iterator::<*mut _Tp>(
            this,
            __first,
            distance::<move_iterator<*mut _Tp>>(__first, __last) as usize,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_ptr_ptr_move_iterator_3(
        this: *mut Self,
        __first: move_iterator<*mut _Tp>,
        __last: move_iterator<*mut _Tp>,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        Self::__construct_at_end_with_size_move_iterator_2::<*mut _Tp>(
            this,
            __first,
            distance::<move_iterator<*mut _Tp>>(__first, __last) as usize,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_with_size(this: *mut Self, mut __first: *const _Tp, __n: usize)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct_ref_3::<allocator<_Tp>, _Tp>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
                *__first,
            );
            tx.__pos = tx.__pos.add(1);
            __first = __first.add(1);
        }
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __construct_at_end_with_size_ptr_ptr_move_iterator(
        this: *mut Self,
        mut __first: move_iterator<*mut _Tp>,
        __n: usize,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct_allocator_ref_8::<_Tp>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
                *move_iterator::<*mut _Tp>::deref(&raw const __first),
            );
            tx.__pos = tx.__pos.add(1);
            move_iterator::<*mut _Tp>::inc(&raw mut __first);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_with_size_ptr___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*mut _Tp>,
        __n: usize,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct_ref_3::<allocator<_Tp>, _Tp>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
                *__first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*mut _Tp>::inc_2(&raw mut __first);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_with_size_wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const _Tp>,
        __n: usize,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct_ref_3::<allocator<_Tp>, _Tp>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
                *__first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*const _Tp>::inc(&raw mut __first);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_with_size_ptr_move_iterator(
        this: *mut Self,
        mut __first: move_iterator<*mut _Tp>,
        __n: usize,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct_ref_3::<allocator<_Tp>, _Tp>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
                *move_iterator::<*mut _Tp>::deref(&raw const __first),
            );
            tx.__pos = tx.__pos.add(1);
            move_iterator::<*mut _Tp>::inc(&raw mut __first);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_with_size_ptr_move_iterator_2(
        this: *mut Self,
        mut __first: move_iterator<*mut _Tp>,
        __n: usize,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct_ref_5::<allocator<_Tp>, _Tp>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
                move_iterator::<*mut _Tp>::deref(&raw const __first),
            );
            tx.__pos = tx.__pos.add(1);
            move_iterator::<*mut _Tp>::inc(&raw mut __first);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_with_size_ptr___wrap_iter_2(
        this: *mut Self,
        mut __first: __wrap_iter<*const _Tp>,
        __n: usize,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct_ref_6::<allocator<_Tp>, _Tp>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
                __first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*const _Tp>::inc(&raw mut __first);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_with_size_move_iterator<T: Copy>(
        this: *mut Self,
        mut __first: move_iterator<T>,
        __n: usize,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: New<*mut _Tp, false, (), (), (), false>,
        move_iterator<T>: Deref<_Tp> + Inc_2,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct_allocator_ref_6::<_Tp, *mut _Tp, false>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
                <move_iterator<T> as Deref<_Tp>>::deref(&raw const __first),
            );
            tx.__pos = tx.__pos.add(1);
            <move_iterator<T> as Inc_2>::inc(&raw mut __first);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_with_size_ptr(this: *mut Self, mut __first: *mut _Tp, __n: usize)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct_ref_3::<allocator<_Tp>, _Tp>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
                *__first,
            );
            tx.__pos = tx.__pos.add(1);
            __first = __first.add(1);
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __construct_at_end_with_size_move_iterator_2<T: Copy>(
        this: *mut Self,
        mut __first: move_iterator<T>,
        __n: usize,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        move_iterator<T>: Deref<_Tp> + Inc_2,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct_ref_4::<allocator<_Tp>, _Tp, *mut _Tp, 0, 0>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
                <move_iterator<T> as Deref<_Tp>>::deref(&raw const __first),
            );
            tx.__pos = tx.__pos.add(1);
            <move_iterator<T> as Inc_2>::inc(&raw mut __first);
        }
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __construct_at_end_with_size_ptr___wrap_iter_3(
        this: *mut Self,
        mut __first: __wrap_iter<*mut _Tp>,
        __n: usize,
    ) where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        _Tp: ConstructCopy<*const _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        rt::scoped!(SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>, tx = SplitBufferConstructTransaction::<_Tp, allocator<_Tp>, __split_buffer<_Tp>>::new(this, __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(this as *mut __split_buffer_size_layout<Self, _Tp>), __n));
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<_Tp>>::construct_ref_7(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                tx.__pos,
                __first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*mut _Tp>::inc_2(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type(
        this: *mut Self,
        __new_last: *mut _Tp,
        p2: integral_constant<bool>,
    ) {
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        let end = __new_last;
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            end,
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_ptr<T: Copy>(
        this: *mut Self,
        __new_last: *mut _Tp,
        p2: integral_constant<bool>,
    ) where
        _Tp: Destroy<T, (), (), 0, 0, 0>,
    {
        let mut end = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<_Tp>>::destroy::<_Tp, T, T, 0>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            end,
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_ptr_2(
        this: *mut Self,
        __new_last: *mut _Tp,
        p2: integral_constant<bool>,
    ) where
        _Tp: Destroy<(), (), (), 0, 0, 0>,
    {
        let mut end: *mut _Tp = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<_Tp>>::destroy::<_Tp, (), (), 0>(
                *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            end,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator<_Tp>) {
        *(this as *mut __split_buffer_size_layout<Self, _Tp>) =
            __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_ref::<allocator<_Tp>, _Tp>(
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                __cap,
            );
            __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_data(
                this as *mut __split_buffer_size_layout<Self, _Tp>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_cap(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        )
        .add(__start);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_valid_range(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            begin,
            begin,
        );
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_capacity(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            __cap,
        );
    }

    #[inline]
    pub unsafe fn construct_usize(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator<_Tp>) {
        *(this as *mut __split_buffer_size_layout<Self, _Tp>) =
            __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_ref_allocator::<_Tp>(
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                __cap,
            );
            __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_data(
                this as *mut __split_buffer_size_layout<Self, _Tp>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_cap(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        )
        .add(__start);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_valid_range(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            begin,
            begin,
        );
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_capacity(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            __cap,
        );
    }

    #[inline]
    pub unsafe fn construct_usize_2(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator<_Tp>) {
        *(this as *mut __split_buffer_size_layout<Self, _Tp>) =
            __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::new(__a);
        if __cap > 0 {
            let allocation: __allocation_result<*mut _Tp> = __allocate_at_least_ref_allocator_2::<_Tp>(
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                __cap,
            );
            __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_data(
                this as *mut __split_buffer_size_layout<Self, _Tp>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin: *mut _Tp = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_cap(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        )
        .add(__start);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_valid_range(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            begin,
            begin,
        );
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_capacity(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            __cap,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_cap(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        )
        .is_null()
        {
            allocator_traits::<allocator<_Tp>>::deallocate::<_Tp>(
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::capacity(
                    this as *const __split_buffer_size_layout<Self, _Tp>,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_2<T: Copy>(this: *mut Self)
    where
        _Tp: Destroy<T, (), (), 0, 0, 0>,
    {
        Self::clear_2::<T>(this);
        if !__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_cap(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        )
        .is_null()
        {
            allocator_traits::<allocator<_Tp>>::deallocate::<_Tp>(
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::capacity(
                    this as *const __split_buffer_size_layout<Self, _Tp>,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_cap(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        )
        .is_null()
        {
            allocator_traits::<allocator<_Tp>>::deallocate_allocator_ref(
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::capacity(
                    this as *const __split_buffer_size_layout<Self, _Tp>,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_8(this: *mut Self)
    where
        _Tp: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::clear_7(this);
        if !__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_cap(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        )
        .is_null()
        {
            allocator_traits::<allocator<_Tp>>::deallocate_allocator_ref(
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                ),
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::capacity(
                    this as *const __split_buffer_size_layout<Self, _Tp>,
                ),
            );
        }
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn emplace_back_ptr_move(this: *mut Self, __args: *mut _Tp)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        Self: rt::Destroy,
    {
        let mut end: *mut _Tp = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        );
        if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__back_spare(
            this as *const __split_buffer_size_layout<Self, _Tp>,
        ) == 0
        {
            if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                this as *const __split_buffer_size_layout<Self, _Tp>,
            ) > 0
            {
                let mut d = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                    this as *const __split_buffer_size_layout<Self, _Tp>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move_ptr_ptr::<_Tp>(
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    ),
                    end,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_valid_range(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::capacity(
                        this as *const __split_buffer_size_layout<Self, _Tp>,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::construct_usize_2(
                    t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    ),
                );
                let _t = rt::guard(t);
                Self::__construct_at_end_ptr_ptr_ptr_move_iterator(
                    t,
                    move_iterator::<*mut _Tp>::new(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )),
                    move_iterator::<*mut _Tp>::new(end),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    t as *mut __split_buffer_size_layout<Self, _Tp>,
                );
            }
        }
        allocator_traits::<allocator<_Tp>>::construct_allocator_ref_8::<_Tp>(
            *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                this as *mut __split_buffer_size_layout<Self, _Tp>,
            ),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            end,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_2(this: *mut Self, __args: *const _Tp)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        Self: rt::Destroy,
    {
        let mut end = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        );
        if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__back_spare(
            this as *const __split_buffer_size_layout<Self, _Tp>,
        ) == 0
        {
            if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                this as *const __split_buffer_size_layout<Self, _Tp>,
            ) > 0
            {
                let mut d = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                    this as *const __split_buffer_size_layout<Self, _Tp>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move_::<*mut _Tp, *mut _Tp, 0>(
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    ),
                    end,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_valid_range(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::capacity(
                        this as *const __split_buffer_size_layout<Self, _Tp>,
                    ))
                    .max(1);
                rt::object!(
                    t = Self::construct(
                        c,
                        c / 4,
                        *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                            this as *mut __split_buffer_size_layout<Self, _Tp>
                        )
                    )
                );
                Self::__construct_at_end_ptr(
                    t,
                    move_iterator::<*mut _Tp>::new(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )),
                    move_iterator::<*mut _Tp>::new(end),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    t as *mut __split_buffer_size_layout<Self, _Tp>,
                );
            }
        }
        allocator_traits::<allocator<_Tp>>::construct_ref_3::<allocator<_Tp>, _Tp>(
            *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                this as *mut __split_buffer_size_layout<Self, _Tp>,
            ),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            end,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_move(this: *mut Self, __args: *mut _Tp)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        Self: rt::Destroy,
    {
        let mut end = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        );
        if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__back_spare(
            this as *const __split_buffer_size_layout<Self, _Tp>,
        ) == 0
        {
            if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                this as *const __split_buffer_size_layout<Self, _Tp>,
            ) > 0
            {
                let mut d = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                    this as *const __split_buffer_size_layout<Self, _Tp>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move_::<*mut _Tp, *mut _Tp, 0>(
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    ),
                    end,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_valid_range(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::capacity(
                        this as *const __split_buffer_size_layout<Self, _Tp>,
                    ))
                    .max(1);
                rt::object!(
                    t = Self::construct(
                        c,
                        c / 4,
                        *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                            this as *mut __split_buffer_size_layout<Self, _Tp>
                        )
                    )
                );
                Self::__construct_at_end_ptr(
                    t,
                    move_iterator::<*mut _Tp>::new(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )),
                    move_iterator::<*mut _Tp>::new(end),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    t as *mut __split_buffer_size_layout<Self, _Tp>,
                );
            }
        }
        allocator_traits::<allocator<_Tp>>::construct_ref_3::<allocator<_Tp>, _Tp>(
            *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                this as *mut __split_buffer_size_layout<Self, _Tp>,
            ),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            end,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_move_2<const N: usize>(this: *mut Self, __args: *mut _Tp)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        Self: rt::Destroy,
    {
        let mut end = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        );
        if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__back_spare(
            this as *const __split_buffer_size_layout<Self, _Tp>,
        ) == 0
        {
            if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                this as *const __split_buffer_size_layout<Self, _Tp>,
            ) > 0
            {
                let mut d = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                    this as *const __split_buffer_size_layout<Self, _Tp>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move_ptr_2::<_Tp, N>(
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    ),
                    end,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_valid_range(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::capacity(
                        this as *const __split_buffer_size_layout<Self, _Tp>,
                    ))
                    .max(1);
                rt::object!(
                    t = Self::construct(
                        c,
                        c / 4,
                        *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                            this as *mut __split_buffer_size_layout<Self, _Tp>
                        )
                    )
                );
                Self::__construct_at_end_ptr_ptr_move_iterator(
                    t,
                    move_iterator::<*mut _Tp>::new(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )),
                    move_iterator::<*mut _Tp>::new(end),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    t as *mut __split_buffer_size_layout<Self, _Tp>,
                );
            }
        }
        allocator_traits::<allocator<_Tp>>::construct_ref_5::<allocator<_Tp>, _Tp>(
            *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                this as *mut __split_buffer_size_layout<Self, _Tp>,
            ),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            end,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back(this: *mut Self, __args: *mut _Tp)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        Self: rt::Destroy,
        _Tp: AssignMove<*mut _Tp, (), ()> + New<*mut _Tp, false, (), (), (), false>,
    {
        let mut end = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        );
        if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__back_spare(
            this as *const __split_buffer_size_layout<Self, _Tp>,
        ) == 0
        {
            if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                this as *const __split_buffer_size_layout<Self, _Tp>,
            ) > 0
            {
                let mut d = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                    this as *const __split_buffer_size_layout<Self, _Tp>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move_ptr::<_Tp>(
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    ),
                    end,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_valid_range(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::capacity(
                        this as *const __split_buffer_size_layout<Self, _Tp>,
                    ))
                    .max(1);
                rt::object!(
                    t = Self::construct(
                        c,
                        c / 4,
                        *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                            this as *mut __split_buffer_size_layout<Self, _Tp>
                        )
                    )
                );
                Self::__construct_at_end_ptr_ptr_move_iterator_2(
                    t,
                    move_iterator::<*mut _Tp>::new(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )),
                    move_iterator::<*mut _Tp>::new(end),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    t as *mut __split_buffer_size_layout<Self, _Tp>,
                );
            }
        }
        allocator_traits::<allocator<_Tp>>::construct_allocator_ref_6::<_Tp, *mut _Tp, false>(
            *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                this as *mut __split_buffer_size_layout<Self, _Tp>,
            ),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            end,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn emplace_back_move_3(this: *mut Self, __args: *mut _Tp)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        Self: rt::Destroy,
    {
        let mut end = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        );
        if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__back_spare(
            this as *const __split_buffer_size_layout<Self, _Tp>,
        ) == 0
        {
            if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                this as *const __split_buffer_size_layout<Self, _Tp>,
            ) > 0
            {
                let mut d = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                    this as *const __split_buffer_size_layout<Self, _Tp>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move_ptr_3::<_Tp>(
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    ),
                    end,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_valid_range(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::capacity(
                        this as *const __split_buffer_size_layout<Self, _Tp>,
                    ))
                    .max(1);
                rt::object!(
                    t = Self::construct_usize(
                        c,
                        c / 4,
                        *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                            this as *mut __split_buffer_size_layout<Self, _Tp>
                        )
                    )
                );
                Self::__construct_at_end_ptr(
                    t,
                    move_iterator::<*mut _Tp>::new(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )),
                    move_iterator::<*mut _Tp>::new(end),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    t as *mut __split_buffer_size_layout<Self, _Tp>,
                );
            }
        }
        allocator_traits::<allocator<_Tp>>::construct_ref_3::<allocator<_Tp>, _Tp>(
            *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                this as *mut __split_buffer_size_layout<Self, _Tp>,
            ),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            end,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_move_4(this: *mut Self, __args: *mut _Tp)
    where
        SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
        Self: rt::Destroy,
        _Tp: AssignMove<*mut _Tp, (), ()> + ConstructCopy<*mut _Tp, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        let mut end = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::end(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
        );
        if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__back_spare(
            this as *const __split_buffer_size_layout<Self, _Tp>,
        ) == 0
        {
            if __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                this as *const __split_buffer_size_layout<Self, _Tp>,
            ) > 0
            {
                let mut d = __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__front_spare(
                    this as *const __split_buffer_size_layout<Self, _Tp>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move_ptr::<_Tp>(
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    ),
                    end,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_valid_range(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::capacity(
                        this as *const __split_buffer_size_layout<Self, _Tp>,
                    ))
                    .max(1);
                rt::object!(
                    t = Self::construct(
                        c,
                        c / 4,
                        *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                            this as *mut __split_buffer_size_layout<Self, _Tp>
                        )
                    )
                );
                Self::__construct_at_end_ptr_ptr_move_iterator_3(
                    t,
                    move_iterator::<*mut _Tp>::new(__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::begin(
                        this as *mut __split_buffer_size_layout<Self, _Tp>,
                    )),
                    move_iterator::<*mut _Tp>::new(end),
                );
                __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout<Self, _Tp>,
                    t as *mut __split_buffer_size_layout<Self, _Tp>,
                );
            }
        }
        allocator_traits::<allocator<_Tp>>::construct_ref_4::<allocator<_Tp>, _Tp, *mut _Tp, 0, 0>(
            *__split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__get_allocator(
                this as *mut __split_buffer_size_layout<Self, _Tp>,
            ),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<_Tp>, _Tp>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, _Tp>,
            end,
        );
    }
}

impl<_Tp: Copy, _Allocator: Copy> __split_buffer_2<_Tp, _Allocator> {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_2::<_Tp, _Allocator>::begin(
                this as *mut __split_buffer_size_layout_2<_Tp, _Allocator>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut _Tp) {
        Self::__destruct_at_end_with_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type(
        this: *mut Self,
        __new_last: *mut _Tp,
        p2: integral_constant<bool>,
    ) {
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        let end = __new_last;
        __split_buffer_size_layout_2::<_Tp, _Allocator>::__set_sentinel(
            this as *mut __split_buffer_size_layout_2<_Tp, _Allocator>,
            end,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut __cap: usize, __start: usize, __a: _Allocator)
    where
        _Allocator: Allocate<_Tp>,
    {
        *(this as *mut __split_buffer_size_layout_2<_Tp, _Allocator>) =
            __split_buffer_size_layout_2::<_Tp, _Allocator>::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_ref::<_Allocator, _Tp>(
                __split_buffer_size_layout_2::<_Tp, _Allocator>::__get_allocator(
                    this as *mut __split_buffer_size_layout_2<_Tp, _Allocator>,
                ),
                __cap,
            );
            __split_buffer_size_layout_2::<_Tp, _Allocator>::__set_data(
                this as *mut __split_buffer_size_layout_2<_Tp, _Allocator>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin = __split_buffer_size_layout_2::<_Tp, _Allocator>::__front_cap(
            this as *mut __split_buffer_size_layout_2<_Tp, _Allocator>,
        )
        .add(__start);
        __split_buffer_size_layout_2::<_Tp, _Allocator>::__set_valid_range(
            this as *mut __split_buffer_size_layout_2<_Tp, _Allocator>,
            begin,
            begin,
        );
        __split_buffer_size_layout_2::<_Tp, _Allocator>::__set_capacity(
            this as *mut __split_buffer_size_layout_2<_Tp, _Allocator>,
            __cap,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        _Allocator: Deallocate<_Tp>,
    {
        Self::clear(this);
        if !__split_buffer_size_layout_2::<_Tp, _Allocator>::__front_cap(
            this as *mut __split_buffer_size_layout_2<_Tp, _Allocator>,
        )
        .is_null()
        {
            allocator_traits::<_Allocator>::deallocate::<_Tp>(
                __split_buffer_size_layout_2::<_Tp, _Allocator>::__get_allocator(
                    this as *mut __split_buffer_size_layout_2<_Tp, _Allocator>,
                ),
                __split_buffer_size_layout_2::<_Tp, _Allocator>::__front_cap(
                    this as *mut __split_buffer_size_layout_2<_Tp, _Allocator>,
                ),
                __split_buffer_size_layout_2::<_Tp, _Allocator>::capacity(
                    this as *const __split_buffer_size_layout_2<_Tp, _Allocator>,
                ),
            );
        }
    }
}

impl<T: Copy> __split_buffer<list<T, allocator<T>>> {
    #[inline]
    pub unsafe fn clear_3(this: *mut Self) {
        Self::__destruct_at_end_list_ptr(
            this,
            __split_buffer_size_layout::<__split_buffer<list<T, allocator<T>>>, list<T, allocator<T>>>::begin(
                this as *mut __split_buffer_size_layout<Self, list<T, allocator<T>>>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_list_ptr(this: *mut Self, __new_last: *mut list<T, allocator<T>>) {
        Self::__destruct_at_end_with_false_type_list_ptr(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_list_ptr(
        this: *mut Self,
        __new_last: *mut list<T, allocator<T>>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout::<__split_buffer<list<T, allocator<T>>>, list<T, allocator<T>>>::end(
            this as *mut __split_buffer_size_layout<Self, list<T, allocator<T>>>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<list<T, allocator<T>>>>::destroy_list(*__split_buffer_size_layout::<__split_buffer<list<T, allocator<T>>>, list<T, allocator<T>>>::__get_allocator(this as *mut __split_buffer_size_layout<Self, list<T, allocator<T>>>), end);
        }
        __split_buffer_size_layout::<__split_buffer<list<T, allocator<T>>>, list<T, allocator<T>>>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, list<T, allocator<T>>>,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        Self::clear_3(this);
        if !__split_buffer_size_layout::<__split_buffer<list<T, allocator<T>>>, list<T, allocator<T>>>::__front_cap(
            this as *mut __split_buffer_size_layout<Self, list<T, allocator<T>>>,
        )
        .is_null()
        {
            allocator_traits::<allocator<list<T, allocator<T>>>>::deallocate::<list<T, allocator<T>>>(__split_buffer_size_layout::<__split_buffer<list<T, allocator<T>>>, list<T, allocator<T>>>::__get_allocator(this as *mut __split_buffer_size_layout<Self, list<T, allocator<T>>>), __split_buffer_size_layout::<__split_buffer<list<T, allocator<T>>>, list<T, allocator<T>>>::__front_cap(this as *mut __split_buffer_size_layout<Self, list<T, allocator<T>>>), __split_buffer_size_layout::<__split_buffer<list<T, allocator<T>>>, list<T, allocator<T>>>::capacity(this as *const __split_buffer_size_layout<Self, list<T, allocator<T>>>));
        }
    }
}

impl<T: Copy, U: Copy> __split_buffer<pair<T, U>> {
    #[inline]
    pub unsafe fn clear_4(this: *mut Self)
    where
        U: Destroy<(), (), (), 0, 0, 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_pair_ptr(
            this,
            __split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::begin(
                this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
            ),
        );
    }

    #[inline]
    pub unsafe fn clear_5(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_pair_ptr_2(
            this,
            __split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::begin(
                this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_ptr(this: *mut Self, __new_last: *mut pair<T, U>)
    where
        U: Destroy<(), (), (), 0, 0, 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_with_false_type_pair_ptr(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_ptr_2(this: *mut Self, __new_last: *mut pair<T, U>)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_with_false_type_pair_ptr_2(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_pair_ptr(
        this: *mut Self,
        __new_last: *mut pair<T, U>,
        p2: integral_constant<bool>,
    ) where
        U: Destroy<(), (), (), 0, 0, 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        let mut end = __split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::end(
            this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<pair<T, U>>>::destroy_pair_5::<T, U>(
                *__split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
            end,
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_pair_ptr_2(
        this: *mut Self,
        __new_last: *mut pair<T, U>,
        p2: integral_constant<bool>,
    ) where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        let mut end = __split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::end(
            this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<pair<T, U>>>::destroy_pair_4::<T, U>(
                *__split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        U: Destroy<(), (), (), 0, 0, 0>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::clear_4(this);
        if !__split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::__front_cap(
            this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
        )
        .is_null()
        {
            allocator_traits::<allocator<pair<T, U>>>::deallocate::<pair<T, U>>(
                __split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
                ),
                __split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
                ),
                __split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::capacity(
                    this as *const __split_buffer_size_layout<Self, pair<T, U>>,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_6(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::clear_5(this);
        if !__split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::__front_cap(
            this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
        )
        .is_null()
        {
            allocator_traits::<allocator<pair<T, U>>>::deallocate::<pair<T, U>>(
                __split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
                ),
                __split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, pair<T, U>>,
                ),
                __split_buffer_size_layout::<__split_buffer<pair<T, U>>, pair<T, U>>::capacity(
                    this as *const __split_buffer_size_layout<Self, pair<T, U>>,
                ),
            );
        }
    }
}

impl<T: Copy> __split_buffer<pair<basic_string<i8>, T>> {
    #[inline]
    pub unsafe fn clear_6(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_string_pair_ptr(
            this,
            __split_buffer_size_layout::<__split_buffer<pair<basic_string<i8>, T>>, pair<basic_string<i8>, T>>::begin(
                this as *mut __split_buffer_size_layout<Self, pair<basic_string<i8>, T>>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_string_pair_ptr(this: *mut Self, __new_last: *mut pair<basic_string<i8>, T>)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_with_false_type_string_pair_ptr(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_string_pair_ptr(
        this: *mut Self,
        __new_last: *mut pair<basic_string<i8>, T>,
        p2: integral_constant<bool>,
    ) where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        let mut end: *mut pair<basic_string<i8>, T> =
            __split_buffer_size_layout::<__split_buffer<pair<basic_string<i8>, T>>, pair<basic_string<i8>, T>>::end(
                this as *mut __split_buffer_size_layout<Self, pair<basic_string<i8>, T>>,
            );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<pair<basic_string<i8>, T>>>::destroy_pair_5::<basic_string<i8>, T>(*__split_buffer_size_layout::<__split_buffer<pair<basic_string<i8>, T>>, pair<basic_string<i8>, T>>::__get_allocator(this as *mut __split_buffer_size_layout<Self, pair<basic_string<i8>, T>>), end);
        }
        __split_buffer_size_layout::<__split_buffer<pair<basic_string<i8>, T>>, pair<basic_string<i8>, T>>::__set_sentinel(this as *mut __split_buffer_size_layout<Self, pair<basic_string<i8>, T>>, end);
    }

    #[inline]
    pub unsafe fn destroy_7(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::clear_6(this);
        if !__split_buffer_size_layout::<__split_buffer<pair<basic_string<i8>, T>>, pair<basic_string<i8>, T>>::__front_cap(this as *mut __split_buffer_size_layout<Self, pair<basic_string<i8>, T>>).is_null() {
            allocator_traits::<allocator<pair<basic_string<i8>, T>>>::deallocate_allocator_ref(__split_buffer_size_layout::<__split_buffer<pair<basic_string<i8>, T>>, pair<basic_string<i8>, T>>::__get_allocator(this as *mut __split_buffer_size_layout<Self, pair<basic_string<i8>, T>>), __split_buffer_size_layout::<__split_buffer<pair<basic_string<i8>, T>>, pair<basic_string<i8>, T>>::__front_cap(this as *mut __split_buffer_size_layout<Self, pair<basic_string<i8>, T>>), __split_buffer_size_layout::<__split_buffer<pair<basic_string<i8>, T>>, pair<basic_string<i8>, T>>::capacity(this as *const __split_buffer_size_layout<Self, pair<basic_string<i8>, T>>));
        }
    }
}

impl<T: Copy> __split_buffer<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>> {
    #[inline]
    pub unsafe fn clear_8(this: *mut Self) {
        Self::__destruct_at_end_list_tuple_ptr(
            this,
            __split_buffer_size_layout::<
                __split_buffer<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
                tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
            >::begin(
                this as *mut __split_buffer_size_layout<Self, tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_list_tuple_ptr(
        this: *mut Self,
        __new_last: *mut tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
    ) {
        Self::__destruct_at_end_with_false_type_list_tuple_ptr(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_list_tuple_ptr(
        this: *mut Self,
        __new_last: *mut tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout::<
            __split_buffer<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
            tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
        >::end(
            this as *mut __split_buffer_size_layout<Self, tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>>::destroy_list_tuple(
                *__split_buffer_size_layout::<
                    __split_buffer<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
                    tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                >::__get_allocator(
                    this as *mut __split_buffer_size_layout<
                        Self,
                        tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                    >,
                ),
                end,
            );
        }
        __split_buffer_size_layout::<
            __split_buffer<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
            tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
        >::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_9(this: *mut Self) {
        Self::clear_8(this);
        if !__split_buffer_size_layout::<
            __split_buffer<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
            tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
        >::__front_cap(
            this as *mut __split_buffer_size_layout<Self, tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
        )
        .is_null()
        {
            allocator_traits::<allocator<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>>::deallocate::<
                tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
            >(
                __split_buffer_size_layout::<
                    __split_buffer<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
                    tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                >::__get_allocator(
                    this as *mut __split_buffer_size_layout<
                        Self,
                        tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                    >,
                ),
                __split_buffer_size_layout::<
                    __split_buffer<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
                    tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                >::__front_cap(
                    this as *mut __split_buffer_size_layout<
                        Self,
                        tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                    >,
                ),
                __split_buffer_size_layout::<
                    __split_buffer<tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>>,
                    tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                >::capacity(
                    this as *const __split_buffer_size_layout<
                        Self,
                        tuple_2<list<T, allocator<T>>, list<T, allocator<T>>>,
                    >,
                ),
            );
        }
    }
}

impl<T: Copy, U: Copy> __split_buffer<tuple_2<T, U>> {
    #[inline]
    pub unsafe fn clear_9(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_tuple_ptr(
            this,
            __split_buffer_size_layout::<__split_buffer<tuple_2<T, U>>, tuple_2<T, U>>::begin(
                this as *mut __split_buffer_size_layout<Self, tuple_2<T, U>>,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_ptr(this: *mut Self, __new_last: *mut tuple_2<T, U>)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_with_false_type_tuple_ptr(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_tuple_ptr(
        this: *mut Self,
        __new_last: *mut tuple_2<T, U>,
        p2: integral_constant<bool>,
    ) where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        let mut end = __split_buffer_size_layout::<__split_buffer<tuple_2<T, U>>, tuple_2<T, U>>::end(
            this as *mut __split_buffer_size_layout<Self, tuple_2<T, U>>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple_2<T, U>>>::destroy_tuple(
                *__split_buffer_size_layout::<__split_buffer<tuple_2<T, U>>, tuple_2<T, U>>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, tuple_2<T, U>>,
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<tuple_2<T, U>>, tuple_2<T, U>>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, tuple_2<T, U>>,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_10(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::clear_9(this);
        if !__split_buffer_size_layout::<__split_buffer<tuple_2<T, U>>, tuple_2<T, U>>::__front_cap(
            this as *mut __split_buffer_size_layout<Self, tuple_2<T, U>>,
        )
        .is_null()
        {
            allocator_traits::<allocator<tuple_2<T, U>>>::deallocate::<tuple_2<T, U>>(
                __split_buffer_size_layout::<__split_buffer<tuple_2<T, U>>, tuple_2<T, U>>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, tuple_2<T, U>>,
                ),
                __split_buffer_size_layout::<__split_buffer<tuple_2<T, U>>, tuple_2<T, U>>::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, tuple_2<T, U>>,
                ),
                __split_buffer_size_layout::<__split_buffer<tuple_2<T, U>>, tuple_2<T, U>>::capacity(
                    this as *const __split_buffer_size_layout<Self, tuple_2<T, U>>,
                ),
            );
        }
    }
}

impl<T: Copy> __split_buffer<unique_ptr<T, default_delete<T>>> {
    #[inline]
    pub unsafe fn clear_10(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_unique_ptr_ptr(
            this,
            __split_buffer_size_layout::<
                __split_buffer<unique_ptr<T, default_delete<T>>>,
                unique_ptr<T, default_delete<T>>,
            >::begin(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>),
        );
    }

    #[inline]
    pub unsafe fn clear_11(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_ptr_2(
            this,
            __split_buffer_size_layout::<
                __split_buffer<unique_ptr<T, default_delete<T>>>,
                unique_ptr<T, default_delete<T>>,
            >::begin(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn clear_12(this: *mut Self)
    where
        T: api::Destroy,
    {
        Self::__destruct_at_end_unique_ptr_ptr_3(
            this,
            __split_buffer_size_layout::<
                __split_buffer<unique_ptr<T, default_delete<T>>>,
                unique_ptr<T, default_delete<T>>,
            >::begin(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>),
        );
    }

    #[inline]
    pub unsafe fn clear_13(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_unique_ptr_ptr_4(
            this,
            __split_buffer_size_layout::<
                __split_buffer<unique_ptr<T, default_delete<T>>>,
                unique_ptr<T, default_delete<T>>,
            >::begin(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_ptr(this: *mut Self, __new_last: *mut unique_ptr<T, default_delete<T>>)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_with_false_type_unique_ptr_ptr(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_ptr_2(
        this: *mut Self,
        __new_last: *mut unique_ptr<T, default_delete<T>>,
    ) {
        Self::__destruct_at_end_with_false_type_unique_ptr_ptr_2(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_ptr_3(this: *mut Self, __new_last: *mut unique_ptr<T, default_delete<T>>)
    where
        T: api::Destroy,
    {
        Self::__destruct_at_end_with_false_type_unique_ptr_ptr_3(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_ptr_4(this: *mut Self, __new_last: *mut unique_ptr<T, default_delete<T>>)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::__destruct_at_end_with_false_type_unique_ptr_ptr_4(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_unique_ptr_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr<T, default_delete<T>>,
        p2: integral_constant<bool>,
    ) where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        let mut end = __split_buffer_size_layout::<
            __split_buffer<unique_ptr<T, default_delete<T>>>,
            unique_ptr<T, default_delete<T>>,
        >::end(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr<T, default_delete<T>>>>::destroy_unique_ptr(
                *__split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<unique_ptr<T, default_delete<T>>>, unique_ptr<T, default_delete<T>>>::__set_sentinel(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>, end);
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_unique_ptr_ptr_2(
        this: *mut Self,
        __new_last: *mut unique_ptr<T, default_delete<T>>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout::<
            __split_buffer<unique_ptr<T, default_delete<T>>>,
            unique_ptr<T, default_delete<T>>,
        >::end(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr<T, default_delete<T>>>>::destroy_unique_ptr_2(
                *__split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<unique_ptr<T, default_delete<T>>>, unique_ptr<T, default_delete<T>>>::__set_sentinel(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>, end);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_unique_ptr_ptr_3(
        this: *mut Self,
        __new_last: *mut unique_ptr<T, default_delete<T>>,
        p2: integral_constant<bool>,
    ) where
        T: api::Destroy,
    {
        let mut end = __split_buffer_size_layout::<
            __split_buffer<unique_ptr<T, default_delete<T>>>,
            unique_ptr<T, default_delete<T>>,
        >::end(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr<T, default_delete<T>>>>::destroy_unique_ptr_3(
                *__split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<unique_ptr<T, default_delete<T>>>, unique_ptr<T, default_delete<T>>>::__set_sentinel(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>, end);
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_unique_ptr_ptr_4(
        this: *mut Self,
        __new_last: *mut unique_ptr<T, default_delete<T>>,
        p2: integral_constant<bool>,
    ) where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        let mut end: *mut unique_ptr<T, default_delete<T>> =
            __split_buffer_size_layout::<
                __split_buffer<unique_ptr<T, default_delete<T>>>,
                unique_ptr<T, default_delete<T>>,
            >::end(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr<T, default_delete<T>>>>::destroy_unique_ptr(
                *__split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<unique_ptr<T, default_delete<T>>>, unique_ptr<T, default_delete<T>>>::__set_sentinel(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>, end);
    }

    #[inline]
    pub unsafe fn destroy_11(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::clear_10(this);
        if !__split_buffer_size_layout::<
            __split_buffer<unique_ptr<T, default_delete<T>>>,
            unique_ptr<T, default_delete<T>>,
        >::__front_cap(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>)
        .is_null()
        {
            allocator_traits::<allocator<unique_ptr<T, default_delete<T>>>>::deallocate::<
                unique_ptr<T, default_delete<T>>,
            >(
                __split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
                __split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
                __split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::capacity(
                    this as *const __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_12(this: *mut Self) {
        Self::clear_11(this);
        if !__split_buffer_size_layout::<
            __split_buffer<unique_ptr<T, default_delete<T>>>,
            unique_ptr<T, default_delete<T>>,
        >::__front_cap(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>)
        .is_null()
        {
            allocator_traits::<allocator<unique_ptr<T, default_delete<T>>>>::deallocate::<
                unique_ptr<T, default_delete<T>>,
            >(
                __split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
                __split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
                __split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::capacity(
                    this as *const __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
            );
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy_13(this: *mut Self)
    where
        T: api::Destroy,
    {
        Self::clear_12(this);
        if !__split_buffer_size_layout::<
            __split_buffer<unique_ptr<T, default_delete<T>>>,
            unique_ptr<T, default_delete<T>>,
        >::__front_cap(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>)
        .is_null()
        {
            allocator_traits::<allocator<unique_ptr<T, default_delete<T>>>>::deallocate::<
                unique_ptr<T, default_delete<T>>,
            >(
                __split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
                __split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
                __split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::capacity(
                    this as *const __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy_14(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::clear_13(this);
        if !__split_buffer_size_layout::<
            __split_buffer<unique_ptr<T, default_delete<T>>>,
            unique_ptr<T, default_delete<T>>,
        >::__front_cap(this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>)
        .is_null()
        {
            allocator_traits::<allocator<unique_ptr<T, default_delete<T>>>>::deallocate_allocator_ref(
                __split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
                __split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
                __split_buffer_size_layout::<
                    __split_buffer<unique_ptr<T, default_delete<T>>>,
                    unique_ptr<T, default_delete<T>>,
                >::capacity(
                    this as *const __split_buffer_size_layout<Self, unique_ptr<T, default_delete<T>>>
                ),
            );
        }
    }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy> __split_buffer<Matcher<T, U>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn clear_14(this: *mut Self) {
        Self::__destruct_at_end_matcher_ptr(
            this,
            __split_buffer_size_layout::<__split_buffer<Matcher<T, U>>, Matcher<T, U>>::begin(
                this as *mut __split_buffer_size_layout<Self, Matcher<T, U>>,
            ),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __destruct_at_end_matcher_ptr(this: *mut Self, __new_last: *mut Matcher<T, U>) {
        Self::__destruct_at_end_with_false_type_matcher_ptr(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_matcher_ptr(
        this: *mut Self,
        __new_last: *mut Matcher<T, U>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout::<__split_buffer<Matcher<T, U>>, Matcher<T, U>>::end(
            this as *mut __split_buffer_size_layout<Self, Matcher<T, U>>,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<Matcher<T, U>>>::destroy_matcher(
                *__split_buffer_size_layout::<__split_buffer<Matcher<T, U>>, Matcher<T, U>>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, Matcher<T, U>>,
                ),
                end,
            );
        }
        __split_buffer_size_layout::<__split_buffer<Matcher<T, U>>, Matcher<T, U>>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, Matcher<T, U>>,
            end,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy_15(this: *mut Self) {
        Self::clear_14(this);
        if !__split_buffer_size_layout::<__split_buffer<Matcher<T, U>>, Matcher<T, U>>::__front_cap(
            this as *mut __split_buffer_size_layout<Self, Matcher<T, U>>,
        )
        .is_null()
        {
            allocator_traits::<allocator<Matcher<T, U>>>::deallocate::<Matcher<T, U>>(
                __split_buffer_size_layout::<__split_buffer<Matcher<T, U>>, Matcher<T, U>>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, Matcher<T, U>>,
                ),
                __split_buffer_size_layout::<__split_buffer<Matcher<T, U>>, Matcher<T, U>>::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, Matcher<T, U>>,
                ),
                __split_buffer_size_layout::<__split_buffer<Matcher<T, U>>, Matcher<T, U>>::capacity(
                    this as *const __split_buffer_size_layout<Self, Matcher<T, U>>,
                ),
            );
        }
    }
}

impl SplitBufferUsizeAllocator {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout::<Self, usize>::begin(this as *mut __split_buffer_size_layout<Self, usize>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut usize) {
        Self::__destruct_at_end_with_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type(
        this: *mut Self,
        __new_last: *mut usize,
        p2: integral_constant<bool>,
    ) {
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        let end = __new_last;
        __split_buffer_size_layout::<Self, usize>::__set_sentinel(
            this as *mut __split_buffer_size_layout<Self, usize>,
            end,
        );
    }

    #[inline]
    pub unsafe fn construct_2(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator<usize>) {
        *(this as *mut __split_buffer_size_layout<Self, usize>) = __split_buffer_size_layout::<Self, usize>::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_ref::<allocator<usize>, usize>(
                __split_buffer_size_layout::<Self, usize>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, usize>,
                ),
                __cap,
            );
            __split_buffer_size_layout::<Self, usize>::__set_data(
                this as *mut __split_buffer_size_layout<Self, usize>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin = __split_buffer_size_layout::<Self, usize>::__front_cap(
            this as *mut __split_buffer_size_layout<Self, usize>,
        )
        .add(__start);
        __split_buffer_size_layout::<Self, usize>::__set_valid_range(
            this as *mut __split_buffer_size_layout<Self, usize>,
            begin,
            begin,
        );
        __split_buffer_size_layout::<Self, usize>::__set_capacity(
            this as *mut __split_buffer_size_layout<Self, usize>,
            __cap,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout::<Self, usize>::__front_cap(this as *mut __split_buffer_size_layout<Self, usize>)
            .is_null()
        {
            allocator_traits::<allocator<usize>>::deallocate_allocator_ref(
                __split_buffer_size_layout::<Self, usize>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, usize>,
                ),
                __split_buffer_size_layout::<Self, usize>::__front_cap(
                    this as *mut __split_buffer_size_layout<Self, usize>,
                ),
                __split_buffer_size_layout::<Self, usize>::capacity(
                    this as *const __split_buffer_size_layout<Self, usize>,
                ),
            );
        }
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> rt::Destroy for SplitBufferPtrRecyclingZoneAllocator<*mut T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferPtrRecyclingZoneAllocator<*mut T>) {
        SplitBufferPtrRecyclingZoneAllocator::<*mut T>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<PairStringBasicStringConstStringBasicStringConst> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PairStringBasicStringConstStringBasicStringConst>) {
        __split_buffer::<PairStringBasicStringConstStringBasicStringConst>::destroy_7(this)
    }
}

impl rt::Destroy for SplitBufferPtrAllocator<*mut basic_string<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferPtrAllocator<*mut basic_string<i8>>) {
        SplitBufferPtrAllocator::<*mut basic_string<i8>>::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<basic_string<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<basic_string<i8>>) {
        __split_buffer::<basic_string<i8>>::destroy_8(this)
    }
}

impl rt::Destroy for SplitBufferUsizeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferUsizeAllocator) { SplitBufferUsizeAllocator::destroy(this) }
}

impl rt::Destroy for __split_buffer<MemoryRegion> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MemoryRegion>) { __split_buffer::<MemoryRegion>::destroy(this) }
}

impl rt::Destroy for __split_buffer<SharedLibraryAddress> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SharedLibraryAddress>) {
        __split_buffer::<SharedLibraryAddress>::destroy_2::<()>(this)
    }
}

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionValueAllocator =
    SplitBufferConstructTransaction<Value, allocator<Value>, __split_buffer<Value>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionFormatterState = SplitBufferConstructTransaction<
    *mut FormatterState,
    allocator<*mut FormatterState>,
    SplitBufferPtrAllocator<*mut FormatterState>,
>;

#[cfg(feature = "benchmarks")]
pub type SplitBufferConstructTransactionBenchmarkReporterRun = SplitBufferConstructTransaction<
    BenchmarkReporterRun,
    allocator<BenchmarkReporterRun>,
    __split_buffer<BenchmarkReporterRun>,
>;

pub type SplitBufferConstructTransactionI8PtrAllocator =
    SplitBufferConstructTransaction<*mut i8, allocator<*mut i8>, __split_buffer<*mut i8>>;

pub type SplitBufferConstructTransactionU16Allocator =
    SplitBufferConstructTransaction<u16, allocator<u16>, __split_buffer<u16>>;

#[cfg(feature = "torque_base")]
pub type SplitBufferConstructTransactionJsonObject = SplitBufferConstructTransaction<
    *const MapJsonValue,
    allocator<*const MapJsonValue>,
    __split_buffer<*const MapJsonValue>,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferConstructTransactionTypePtrAllocator =
    SplitBufferConstructTransaction<*const Type, allocator<*const Type>, __split_buffer<*const Type>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionObjectStatsEntry =
    SplitBufferConstructTransaction<ObjectStatsEntry, allocator<ObjectStatsEntry>, __split_buffer<ObjectStatsEntry>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionBasePage =
    SplitBufferConstructTransaction<*mut BasePage, allocator<*mut BasePage>, __split_buffer<*mut BasePage>>;

pub type SplitBufferConstructTransactionF64 = SplitBufferConstructTransaction<f64, allocator<f64>, __split_buffer<f64>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionCopyableAny =
    SplitBufferConstructTransaction<CopyableAny, allocator<CopyableAny>, __split_buffer<CopyableAny>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionStringDictionaryEntryAllocator = SplitBufferConstructTransaction<
    DictionaryEntry<basic_string<i8>>,
    AllocatorStringDictionaryEntry,
    SplitBufferStringDictionaryEntryAllocator,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionI32VectorDictionaryEntryAllocator = SplitBufferConstructTransaction<
    DictionaryEntry<VectorI32Allocator>,
    allocator<DictionaryEntry<VectorI32Allocator>>,
    __split_buffer<DictionaryEntry<VectorI32Allocator>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionU8VectorDictionaryEntryAllocator = SplitBufferConstructTransaction<
    DictionaryEntry<VectorWasmType>,
    allocator<DictionaryEntry<VectorWasmType>>,
    __split_buffer<DictionaryEntry<VectorWasmType>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionU16VectorDictionaryEntryAllocator = SplitBufferConstructTransaction<
    DictionaryEntry<VectorU16Allocator>,
    allocator<DictionaryEntry<VectorU16Allocator>>,
    __split_buffer<DictionaryEntry<VectorU16Allocator>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionFuzzTest =
    SplitBufferConstructTransaction<*mut FuzzTest, allocator<*mut FuzzTest>, SplitBufferPtrAllocator<*mut FuzzTest>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionFuzzTestFuzzerImplInput = SplitBufferConstructTransaction<
    *mut FuzzTestFuzzerImplInput,
    allocator<*mut FuzzTestFuzzerImplInput>,
    SplitBufferPtrAllocator<*mut FuzzTestFuzzerImplInput>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionRegexpDFAEdge =
    SplitBufferConstructTransaction<RegexpDFAEdge, allocator<RegexpDFAEdge>, __split_buffer<RegexpDFAEdge>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionRegexpDFAState =
    SplitBufferConstructTransaction<RegexpDFAState, allocator<RegexpDFAState>, __split_buffer<RegexpDFAState>>;

pub type SplitBufferConstructTransactionI32PtrAllocator =
    SplitBufferConstructTransaction<*mut i32, allocator<*mut i32>, SplitBufferPtrAllocator<*mut i32>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionI32PtrRecyclingZoneAllocator = SplitBufferConstructTransaction<
    *mut i32,
    RecyclingZoneAllocator<*mut i32>,
    SplitBufferPtrRecyclingZoneAllocator<*mut i32>,
>;

pub type SplitBufferConstructTransactionI32Allocator =
    SplitBufferConstructTransaction<i32, allocator<i32>, __split_buffer<i32>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionDFAState = SplitBufferConstructTransaction<
    *mut *mut DFAState,
    allocator<*mut *mut DFAState>,
    SplitBufferPtrAllocator<*mut *mut DFAState>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionNFAThread =
    SplitBufferConstructTransaction<*mut NFAThread, allocator<*mut NFAThread>, SplitBufferPtrAllocator<*mut NFAThread>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionPrefilter =
    SplitBufferConstructTransaction<*mut Prefilter, allocator<*mut Prefilter>, __split_buffer<*mut Prefilter>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionPrefilterTreeEntry = SplitBufferConstructTransaction<
    PrefilterTreeEntry,
    allocator<PrefilterTreeEntry>,
    __split_buffer<PrefilterTreeEntry>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionRegexpPtrAllocator =
    SplitBufferConstructTransaction<*mut Regexp, allocator<*mut Regexp>, __split_buffer<*mut Regexp>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionBoolWalkStatePtrAllocator = SplitBufferConstructTransaction<
    *mut WalkState<bool>,
    allocator<*mut WalkState<bool>>,
    SplitBufferPtrAllocator<*mut WalkState<bool>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionI32WalkStatePtrAllocator = SplitBufferConstructTransaction<
    *mut WalkState<i32>,
    allocator<*mut WalkState<i32>>,
    SplitBufferPtrAllocator<*mut WalkState<i32>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionFrag = SplitBufferConstructTransaction<
    *mut WalkState<Frag>,
    allocator<*mut WalkState<Frag>>,
    SplitBufferPtrAllocator<*mut WalkState<Frag>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionPrefilterInfo = SplitBufferConstructTransaction<
    *mut WalkState<*mut PrefilterInfo>,
    allocator<*mut WalkState<*mut PrefilterInfo>>,
    SplitBufferPtrAllocator<*mut WalkState<*mut PrefilterInfo>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionRegexpPtrWalkStatePtrAllocator = SplitBufferConstructTransaction<
    *mut WalkState<*mut Regexp>,
    allocator<*mut WalkState<*mut Regexp>>,
    SplitBufferPtrAllocator<*mut WalkState<*mut Regexp>>,
>;

pub type SplitBufferConstructTransactionJsType =
    SplitBufferConstructTransaction<JsType, allocator<JsType>, __split_buffer<JsType>>;

#[cfg(feature = "redline")]
pub type SplitBufferConstructTransactionVariable =
    SplitBufferConstructTransaction<Variable, allocator<Variable>, __split_buffer<Variable>>;

pub type SplitBufferConstructTransactionWasmType =
    SplitBufferConstructTransaction<u8, allocator<u8>, __split_buffer<u8>>;

#[cfg(feature = "redline")]
pub type SplitBufferConstructTransactionBindingSplitBufferPointerLayout =
    SplitBufferConstructTransaction<*mut Binding, allocator<*mut Binding>, SplitBufferPtrAllocator<*mut Binding>>;

#[cfg(feature = "redline")]
pub type SplitBufferConstructTransactionBindingSplitBufferSizeLayout =
    SplitBufferConstructTransaction<*mut Binding, allocator<*mut Binding>, __split_buffer<*mut Binding>>;

#[cfg(feature = "redline")]
pub type SplitBufferConstructTransactionExpression =
    SplitBufferConstructTransaction<*mut Expression, allocator<*mut Expression>, __split_buffer<*mut Expression>>;

#[cfg(feature = "redline")]
pub type SplitBufferConstructTransactionNodePtrAllocator =
    SplitBufferConstructTransaction<*mut Node, allocator<*mut Node>, __split_buffer<*mut Node>>;

#[cfg(feature = "redline")]
pub type SplitBufferConstructTransactionScopeSplitBufferPointerLayout =
    SplitBufferConstructTransaction<*mut Scope, allocator<*mut Scope>, SplitBufferPtrAllocator<*mut Scope>>;

#[cfg(feature = "redline")]
pub type SplitBufferConstructTransactionScopeSplitBufferSizeLayout =
    SplitBufferConstructTransaction<*mut Scope, allocator<*mut Scope>, __split_buffer<*mut Scope>>;

#[cfg(feature = "redline")]
pub type SplitBufferConstructTransactionStatement =
    SplitBufferConstructTransaction<*mut Statement, allocator<*mut Statement>, __split_buffer<*mut Statement>>;

#[cfg(feature = "redline")]
pub type SplitBufferConstructTransactionSwitchCase =
    SplitBufferConstructTransaction<*mut SwitchCase, allocator<*mut SwitchCase>, __split_buffer<*mut SwitchCase>>;

#[cfg(feature = "redline")]
pub type SplitBufferConstructTransactionVariableDeclarator = SplitBufferConstructTransaction<
    *mut VariableDeclarator,
    allocator<*mut VariableDeclarator>,
    __split_buffer<*mut VariableDeclarator>,
>;

pub type SplitBufferConstructTransactionI16 = SplitBufferConstructTransaction<i16, allocator<i16>, __split_buffer<i16>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionI8StatePtrAllocator =
    SplitBufferConstructTransaction<*mut __state, allocator<*mut __state>, SplitBufferPtrAllocator<*mut __state>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionCsubMatch = SplitBufferConstructTransaction<
    sub_match<*const i8>,
    allocator<sub_match<*const i8>>,
    __split_buffer<sub_match<*const i8>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionPendingAssessment = SplitBufferConstructTransaction<
    *mut pair<*const PendingAssessment, i32>,
    RecyclingZoneAllocatorPendingAssessmentPtrPairPtr,
    SplitBufferPendingAssessment,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionI32PairPtrAllocator = SplitBufferConstructTransaction<
    *mut pair<i32, V8StackTraceId>,
    AllocatorI32PairPtr,
    SplitBufferI32PairPtrAllocator,
>;

pub type SplitBufferConstructTransactionU8SpanPairAllocatorU8 =
    SplitBufferConstructTransaction<PairU8SpanU8, allocator<PairU8SpanU8>, __split_buffer<PairU8SpanU8>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionU8SpanPairAllocatorDomainDispatcher = SplitBufferConstructTransaction<
    PairU8SpanDomainDispatcher,
    allocator<PairU8SpanDomainDispatcher>,
    __split_buffer<PairU8SpanDomainDispatcher>,
>;

pub type SplitBufferConstructTransactionUsizePairAllocator = SplitBufferConstructTransaction<
    pair<usize, *const i8>,
    AllocatorUsizePairStrUsize,
    SplitBufferUsizePairAllocatorStr,
>;

pub type SplitBufferConstructTransactionUsizePairPtrAllocator =
    SplitBufferConstructTransaction<*mut pair<usize, usize>, AllocatorUsizePairPtr, SplitBufferUsizePairPtrAllocator>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionString = SplitBufferConstructTransaction<
    *mut PairStringTagged,
    allocator<*mut PairStringTagged>,
    SplitBufferPtrAllocator<*mut PairStringTagged>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionVariableProxy =
    SplitBufferConstructTransaction<pair<*mut VariableProxy, i32>, AllocatorVariableProxy, SplitBufferVariableProxy>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionDefaultForegroundTaskRunnerNestability = SplitBufferConstructTransaction<
    *mut pair<DefaultForegroundTaskRunnerNestability, UniquePtrTask>,
    AllocatorDefaultForegroundTaskRunnerNestabilityPairPtr,
    SplitBufferDefaultForegroundTaskRunnerNestability,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionFn =
    SplitBufferConstructTransaction<*mut PairFn_5, allocator<*mut PairFn_5>, SplitBufferPtrAllocator<*mut PairFn_5>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSsubMatch =
    SplitBufferConstructTransaction<sub_match<__wrap_iter<*const i8>>, AllocatorSsubMatch, SplitBufferSsubMatch>;

pub type SplitBufferConstructTransactionStringPtrAllocator = SplitBufferConstructTransaction<
    *mut basic_string<i8>,
    allocator<*mut basic_string<i8>>,
    SplitBufferPtrAllocator<*mut basic_string<i8>>,
>;

pub type SplitBufferConstructTransactionStringAllocator =
    SplitBufferConstructTransaction<basic_string<i8>, allocator<basic_string<i8>>, __split_buffer<basic_string<i8>>>;

pub type SplitBufferConstructTransactionStringView = SplitBufferConstructTransaction<
    basic_string_view<i8, CharTraitsI8>,
    AllocatorStringViewBasicStringView,
    SplitBufferStringView,
>;

pub type SplitBufferConstructTransactionIdleTask = SplitBufferConstructTransaction<
    *mut UniquePtrIdleTask,
    allocator<*mut UniquePtrIdleTask>,
    SplitBufferPtrAllocator<*mut UniquePtrIdleTask>,
>;

pub type SplitBufferConstructTransactionTaskUniquePtrPtrAllocator = SplitBufferConstructTransaction<
    *mut UniquePtrTask,
    allocator<*mut UniquePtrTask>,
    SplitBufferPtrAllocator<*mut UniquePtrTask>,
>;

pub type SplitBufferConstructTransactionTaskUniquePtrAllocator =
    SplitBufferConstructTransaction<UniquePtrTask, allocator<UniquePtrTask>, __split_buffer<UniquePtrTask>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionTurbofanCompilationJobUniquePtrPtrAllocator = SplitBufferConstructTransaction<
    *mut UniquePtrTurbofanCompilationJob,
    allocator<*mut UniquePtrTurbofanCompilationJob>,
    SplitBufferPtrAllocator<*mut UniquePtrTurbofanCompilationJob>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionDelayedEventBase = SplitBufferConstructTransaction<
    *mut UniquePtrDelayedEventBase,
    allocator<*mut UniquePtrDelayedEventBase>,
    SplitBufferPtrAllocator<*mut UniquePtrDelayedEventBase>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionTraceBufferChunk = SplitBufferConstructTransaction<
    UniquePtrTraceBufferChunk,
    allocator<UniquePtrTraceBufferChunk>,
    __split_buffer<UniquePtrTraceBufferChunk>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionV8ConsoleMessage = SplitBufferConstructTransaction<
    *mut UniquePtrV8ConsoleMessage,
    allocator<*mut UniquePtrV8ConsoleMessage>,
    SplitBufferPtrAllocator<*mut UniquePtrV8ConsoleMessage>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionV8InspectorSessionInspectable = SplitBufferConstructTransaction<
    UniquePtrV8InspectorSessionInspectable,
    allocator<UniquePtrV8InspectorSessionInspectable>,
    __split_buffer<UniquePtrV8InspectorSessionInspectable>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionHistogramUpdate = SplitBufferConstructTransaction<
    VariantTimedHistogramUpdate,
    allocator<VariantTimedHistogramUpdate>,
    __split_buffer<VariantTimedHistogramUpdate>,
>;

#[cfg(feature = "redline")]
pub type SplitBufferConstructTransactionArgSpec = SplitBufferConstructTransaction<
    *mut VectorArgSpec,
    allocator<*mut VectorArgSpec>,
    SplitBufferPtrAllocator<*mut VectorArgSpec>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionDeserializationUnitVectorPtrAllocator = SplitBufferConstructTransaction<
    *mut VectorDeserializationUnit,
    allocator<*mut VectorDeserializationUnit>,
    SplitBufferPtrAllocator<*mut VectorDeserializationUnit>,
>;

#[cfg(feature = "testing")]
pub type SplitBufferConstructTransactionTestSuite =
    SplitBufferConstructTransaction<*mut TestSuite, allocator<*mut TestSuite>, __split_buffer<*mut TestSuite>>;

pub type SplitBufferConstructTransactionU32 = SplitBufferConstructTransaction<u32, allocator<u32>, __split_buffer<u32>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionUsizePtrRecyclingZoneAllocator = SplitBufferConstructTransaction<
    *mut usize,
    RecyclingZoneAllocator<*mut usize>,
    SplitBufferPtrRecyclingZoneAllocator<*mut usize>,
>;

pub type SplitBufferConstructTransactionUsizeAllocator =
    SplitBufferConstructTransaction<usize, allocator<usize>, SplitBufferUsizeAllocator>;

pub type SplitBufferConstructTransactionDriverActionSpec =
    SplitBufferConstructTransaction<DriverActionSpec, allocator<DriverActionSpec>, __split_buffer<DriverActionSpec>>;

pub type SplitBufferConstructTransactionEdgeSpec =
    SplitBufferConstructTransaction<EdgeSpec, allocator<EdgeSpec>, __split_buffer<EdgeSpec>>;

pub type SplitBufferConstructTransactionSourceModuleSpec =
    SplitBufferConstructTransaction<SourceModuleSpec, allocator<SourceModuleSpec>, __split_buffer<SourceModuleSpec>>;

pub type SplitBufferConstructTransactionStmtSpec =
    SplitBufferConstructTransaction<StmtSpec, allocator<StmtSpec>, __split_buffer<StmtSpec>>;

pub type SplitBufferConstructTransactionSyntheticModuleKind = SplitBufferConstructTransaction<
    SyntheticModuleKind,
    allocator<SyntheticModuleKind>,
    __split_buffer<SyntheticModuleKind>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionAllocationProfileNodeSplitBufferPointerLayout = SplitBufferConstructTransaction<
    *mut AllocationProfileNode,
    allocator<*mut AllocationProfileNode>,
    SplitBufferPtrAllocator<*mut AllocationProfileNode>,
>;

#[cfg(feature = "cctest")]
pub type SplitBufferConstructTransactionAllocationProfileNodeSplitBufferSizeLayout = SplitBufferConstructTransaction<
    *mut AllocationProfileNode,
    allocator<*mut AllocationProfileNode>,
    __split_buffer<*mut AllocationProfileNode>,
>;

#[cfg(feature = "shell")]
pub type SplitBufferConstructTransactionAsyncContext = SplitBufferConstructTransaction<
    *mut AsyncContext,
    allocator<*mut AsyncContext>,
    SplitBufferPtrAllocator<*mut AsyncContext>,
>;

pub type SplitBufferConstructTransactionAddressRegion =
    SplitBufferConstructTransaction<AddressRegion, allocator<AddressRegion>, __split_buffer<AddressRegion>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionJSDispatchHandle = SplitBufferConstructTransaction<
    StrongAlias<JSDispatchHandleAliasTag, u32>,
    AllocatorJSDispatchHandleStrongAlias,
    SplitBufferJSDispatchHandle,
>;

pub type SplitBufferConstructTransactionI8UniqueArrayAllocator =
    SplitBufferConstructTransaction<UniqueArray<i8>, allocator<UniqueArray<i8>>, __split_buffer<UniqueArray<i8>>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionCoverageBlock =
    SplitBufferConstructTransaction<CoverageBlock, allocator<CoverageBlock>, __split_buffer<CoverageBlock>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSampleInfo = SplitBufferConstructTransaction<
    *mut CpuProfileSampleInfo,
    allocator<*mut CpuProfileSampleInfo>,
    SplitBufferPtrAllocator<*mut CpuProfileSampleInfo>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionDeoptimizationLiteral = SplitBufferConstructTransaction<
    *mut DeoptimizationLiteral,
    RecyclingZoneAllocator<*mut DeoptimizationLiteral>,
    SplitBufferPtrRecyclingZoneAllocator<*mut DeoptimizationLiteral>,
>;

#[cfg(feature = "tests")]
pub type SplitBufferConstructTransactionJSFunction = SplitBufferConstructTransaction<
    DirectHandleUnchecked<JSFunction>,
    allocator<DirectHandleUnchecked<JSFunction>>,
    __split_buffer<DirectHandleUnchecked<JSFunction>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionObjectDirectHandleUncheckedAllocator = SplitBufferConstructTransaction<
    DirectHandleUnchecked<objects::Object>,
    allocator<DirectHandleUnchecked<objects::Object>>,
    __split_buffer<DirectHandleUnchecked<objects::Object>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionWasmTagObject = SplitBufferConstructTransaction<
    DirectHandleUnchecked<WasmTagObject>,
    allocator<DirectHandleUnchecked<WasmTagObject>>,
    __split_buffer<DirectHandleUnchecked<WasmTagObject>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionFunctionLiteral = SplitBufferConstructTransaction<
    *mut FunctionLiteral,
    allocator<*mut FunctionLiteral>,
    __split_buffer<*mut FunctionLiteral>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionGlobalHandlesNode = SplitBufferConstructTransaction<
    *mut GlobalHandlesNode,
    allocator<*mut GlobalHandlesNode>,
    __split_buffer<*mut GlobalHandlesNode>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionFixedArray = SplitBufferConstructTransaction<
    Handle<FixedArray>,
    allocator<Handle<FixedArray>>,
    __split_buffer<Handle<FixedArray>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSourceTextModule = SplitBufferConstructTransaction<
    *mut Handle<ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync>,
    RecyclingZoneAllocator<*mut Handle<ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync>>,
    SplitBufferPtrRecyclingZoneAllocator<*mut Handle<ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionObjectHandleAllocator = SplitBufferConstructTransaction<
    Handle<objects::Object>,
    allocator<Handle<objects::Object>>,
    __split_buffer<Handle<objects::Object>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionTrustedObject = SplitBufferConstructTransaction<
    *mut Handle<TrustedObject>,
    RecyclingZoneAllocator<*mut Handle<TrustedObject>>,
    SplitBufferPtrRecyclingZoneAllocator<*mut Handle<TrustedObject>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionHeapEntry =
    SplitBufferConstructTransaction<*mut HeapEntry, allocator<*mut HeapEntry>, SplitBufferPtrAllocator<*mut HeapEntry>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionHeapGraphEdgeSplitBufferPointerLayout = SplitBufferConstructTransaction<
    *mut HeapGraphEdge,
    allocator<*mut HeapGraphEdge>,
    SplitBufferPtrAllocator<*mut HeapGraphEdge>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionHeapGraphEdgeSplitBufferSizeLayout = SplitBufferConstructTransaction<
    *mut HeapGraphEdge,
    allocator<*mut HeapGraphEdge>,
    __split_buffer<*mut HeapGraphEdge>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionValueLocalUncheckedAllocator = SplitBufferConstructTransaction<
    LocalUnchecked<v8_value::Value>,
    allocator<LocalUnchecked<v8_value::Value>>,
    __split_buffer<LocalUnchecked<v8_value::Value>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionPooledVirtualMemory = SplitBufferConstructTransaction<
    PooledVirtualMemory,
    allocator<PooledVirtualMemory>,
    __split_buffer<PooledVirtualMemory>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionPooledPage =
    SplitBufferConstructTransaction<PooledPage, allocator<PooledPage>, __split_buffer<PooledPage>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionPositionTableEntry = SplitBufferConstructTransaction<
    PositionTableEntry,
    allocator<PositionTableEntry>,
    __split_buffer<PositionTableEntry>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionCompressedEntry = SplitBufferConstructTransaction<
    *mut CompressedEntry,
    RecyclingZoneAllocator<*mut CompressedEntry>,
    SplitBufferPtrRecyclingZoneAllocator<*mut CompressedEntry>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionHeapObject =
    SplitBufferConstructTransaction<TaggedHeapObject, allocator<TaggedHeapObject>, __split_buffer<TaggedHeapObject>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionTaggedImpl = SplitBufferConstructTransaction<
    TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, usize>,
    AllocatorTaggedImpl,
    SplitBufferTaggedImpl,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionTracedNodeBlock = SplitBufferConstructTransaction<
    *mut TracedNodeBlock,
    allocator<*mut TracedNodeBlock>,
    __split_buffer<*mut TracedNodeBlock>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionTranslatedFrameIterator = SplitBufferConstructTransaction<
    TranslatedFrameIterator,
    allocator<TranslatedFrameIterator>,
    __split_buffer<TranslatedFrameIterator>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionTurbofanCompilationJobPtrPtrAllocator = SplitBufferConstructTransaction<
    *mut *mut TurbofanCompilationJob,
    allocator<*mut *mut TurbofanCompilationJob>,
    SplitBufferPtrAllocator<*mut *mut TurbofanCompilationJob>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionBasicBlock = SplitBufferConstructTransaction<
    *mut *mut BasicBlock,
    RecyclingZoneAllocator<*mut *mut BasicBlock>,
    SplitBufferPtrRecyclingZoneAllocator<*mut *mut BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionLoopStackEntry = SplitBufferConstructTransaction<
    *mut LoopStackEntry,
    RecyclingZoneAllocator<*mut LoopStackEntry>,
    SplitBufferPtrRecyclingZoneAllocator<*mut LoopStackEntry>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionExceptionHandler = SplitBufferConstructTransaction<
    *mut ExceptionHandler,
    RecyclingZoneAllocator<*mut ExceptionHandler>,
    SplitBufferPtrRecyclingZoneAllocator<*mut ExceptionHandler>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionIteratorsStates = SplitBufferConstructTransaction<
    *mut IteratorsStates,
    RecyclingZoneAllocator<*mut IteratorsStates>,
    SplitBufferPtrRecyclingZoneAllocator<*mut IteratorsStates>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionDFSStackEntry = SplitBufferConstructTransaction<
    *mut DFSStackEntry,
    RecyclingZoneAllocator<*mut DFSStackEntry>,
    SplitBufferPtrRecyclingZoneAllocator<*mut DFSStackEntry>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionDeoptimizationExit = SplitBufferConstructTransaction<
    *mut *mut DeoptimizationExit,
    RecyclingZoneAllocator<*mut *mut DeoptimizationExit>,
    SplitBufferPtrRecyclingZoneAllocator<*mut *mut DeoptimizationExit>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionNodeState = SplitBufferConstructTransaction<
    *mut EffectGraphReducerNodeState,
    RecyclingZoneAllocator<*mut EffectGraphReducerNodeState>,
    SplitBufferPtrRecyclingZoneAllocator<*mut EffectGraphReducerNodeState>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionFrameStateDescriptor = SplitBufferConstructTransaction<
    *mut *mut FrameStateDescriptor,
    allocator<*mut *mut FrameStateDescriptor>,
    SplitBufferPtrAllocator<*mut *mut FrameStateDescriptor>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionNodeState_2 = SplitBufferConstructTransaction<
    *mut GraphReducerNodeState,
    RecyclingZoneAllocator<*mut GraphReducerNodeState>,
    SplitBufferPtrRecyclingZoneAllocator<*mut GraphReducerNodeState>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionInstructionPtrPtrAllocator = SplitBufferConstructTransaction<
    *mut *mut instruction::Instruction,
    allocator<*mut *mut instruction::Instruction>,
    SplitBufferPtrAllocator<*mut *mut instruction::Instruction>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionNodePtrPtrAllocator = SplitBufferConstructTransaction<
    *mut *mut node::Node,
    allocator<*mut *mut node::Node>,
    SplitBufferPtrAllocator<*mut *mut node::Node>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionNodePtrPtrRecyclingZoneAllocator = SplitBufferConstructTransaction<
    *mut *mut node::Node,
    RecyclingZoneAllocator<*mut *mut node::Node>,
    SplitBufferPtrRecyclingZoneAllocator<*mut *mut node::Node>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionNodeState_3 = SplitBufferConstructTransaction<
    *mut RepresentationSelectorNodeState,
    RecyclingZoneAllocator<*mut RepresentationSelectorNodeState>,
    SplitBufferPtrRecyclingZoneAllocator<*mut RepresentationSelectorNodeState>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionRpoNumber = SplitBufferConstructTransaction<
    *mut RpoNumber,
    RecyclingZoneAllocator<*mut RpoNumber>,
    SplitBufferPtrRecyclingZoneAllocator<*mut RpoNumber>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionOpIndexPtrRecyclingZoneAllocator = SplitBufferConstructTransaction<
    *mut OpIndex,
    RecyclingZoneAllocator<*mut OpIndex>,
    SplitBufferPtrRecyclingZoneAllocator<*mut OpIndex>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionSnapshotData = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<bool, TestBodyKeyData>,
    RecyclingZoneAllocatorSnapshotDataPtr,
    SplitBufferSnapshotData,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSnapshotData_2 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<bool>,
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<bool>>,
    SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<bool>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSnapshotData_3 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<*const ValueNode>,
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<*const ValueNode>>,
    SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<*const ValueNode>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionSnapshotData_4 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>,
    RecyclingZoneAllocatorSnapshotDataPtr_2,
    SplitBufferSnapshotData_2,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionSnapshotData_5 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<i32>,
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<i32>>,
    SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<i32>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSnapshotData_6 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<MapMaskAndOr>,
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<MapMaskAndOr>>,
    SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<MapMaskAndOr>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSnapshotData_7 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<OpIndex, KeyData>,
    RecyclingZoneAllocatorSnapshotDataPtr_3,
    SplitBufferSnapshotData_3,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSnapshotData_8 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<OpIndex, VariableData>,
    RecyclingZoneAllocatorSnapshotDataPtr_4,
    SplitBufferSnapshotData_4,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSnapshotData_9 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>,
    RecyclingZoneAllocatorSnapshotDataPtr_5,
    SplitBufferSnapshotData_5,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSnapshotData_10 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
    RecyclingZoneAllocatorSnapshotDataPtr_6,
    SplitBufferSnapshotData_6,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSnapshotData_11 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<types::Type>,
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<types::Type>>,
    SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<types::Type>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSnapshotData_12 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<*mut ValueNode>,
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<*mut ValueNode>>,
    SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<*mut ValueNode>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSnapshotData_13 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>,
    RecyclingZoneAllocatorSnapshotDataPtr_7,
    SplitBufferSnapshotData_7,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionSnapshotData_14 = SplitBufferConstructTransaction<
    *mut SnapshotTableSnapshotData<ValueType>,
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<ValueType>>,
    SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<ValueType>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionBoolSnapshotTableEntryPtrRecyclingZoneAllocator =
    SplitBufferConstructTransaction<
        *mut SnapshotTableEntry<bool, TestBodyKeyData>,
        RecyclingZoneAllocatorBoolSnapshotTableEntryPtr,
        SplitBufferBool,
    >;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionBoolSnapshotTableEntryPtrRecyclingZoneAllocator_2 =
    SplitBufferConstructTransaction<
        *mut SnapshotTableEntryNoKeyData<bool>,
        RecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<bool>>,
        SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<bool>>,
    >;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionValueNode = SplitBufferConstructTransaction<
    *mut SnapshotTableEntryNoKeyData<*const ValueNode>,
    RecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<*const ValueNode>>,
    SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<*const ValueNode>>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionI32SnapshotTableEntryPtrRecyclingZoneAllocator =
    SplitBufferConstructTransaction<
        *mut SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>,
        RecyclingZoneAllocatorI32SnapshotTableEntryPtr,
        SplitBufferI32SnapshotTableEntryPtrRecyclingZoneAllocator,
    >;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionI32SnapshotTableEntryPtrRecyclingZoneAllocator_2 =
    SplitBufferConstructTransaction<
        *mut SnapshotTableEntryNoKeyData<i32>,
        RecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<i32>>,
        SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<i32>>,
    >;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionMapMaskAndOr = SplitBufferConstructTransaction<
    *mut SnapshotTableEntryNoKeyData<MapMaskAndOr>,
    RecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<MapMaskAndOr>>,
    SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<MapMaskAndOr>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionOpIndexSnapshotTableEntryPtrRecyclingZoneAllocator =
    SplitBufferConstructTransaction<
        *mut SnapshotTableEntry<OpIndex, KeyData>,
        RecyclingZoneAllocatorOpIndexSnapshotTableEntryPtr,
        SplitBufferOpIndex,
    >;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionOpIndexSnapshotTableEntryPtrRecyclingZoneAllocator_2 =
    SplitBufferConstructTransaction<
        *mut SnapshotTableEntry<OpIndex, VariableData>,
        RecyclingZoneAllocatorOpIndexSnapshotTableEntryPtr_2,
        SplitBufferOpIndex_2,
    >;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionOpIndexSnapshotTableEntryPtrRecyclingZoneAllocator_3 =
    SplitBufferConstructTransaction<
        *mut SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
        RecyclingZoneAllocatorOpIndexSnapshotTableEntryPtr_3,
        SplitBufferOpIndex_3,
    >;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionStoreObservability = SplitBufferConstructTransaction<
    *mut SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
    RecyclingZoneAllocatorStoreObservabilitySnapshotTableEntryPtr,
    SplitBufferStoreObservability,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionTypeSnapshotTableEntryPtrRecyclingZoneAllocator =
    SplitBufferConstructTransaction<
        *mut SnapshotTableEntryNoKeyData<types::Type>,
        RecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<types::Type>>,
        SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<types::Type>>,
    >;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionValueNode_2 = SplitBufferConstructTransaction<
    *mut SnapshotTableEntryNoKeyData<*mut ValueNode>,
    RecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<*mut ValueNode>>,
    SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<*mut ValueNode>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionValueNode_3 = SplitBufferConstructTransaction<
    *mut SnapshotTableEntry<*mut ValueNode, ObjectField>,
    RecyclingZoneAllocatorValueNodePtrSnapshotTableEntryPtr,
    SplitBufferValueNode,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionValueTypeSnapshotTableEntryPtrRecyclingZoneAllocator =
    SplitBufferConstructTransaction<
        *mut SnapshotTableEntryNoKeyData<ValueType>,
        RecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<ValueType>>,
        SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<ValueType>>,
    >;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionRegisterInfo = SplitBufferConstructTransaction<
    *mut *mut RegisterInfo,
    RecyclingZoneAllocator<*mut *mut RegisterInfo>,
    SplitBufferPtrRecyclingZoneAllocator<*mut *mut RegisterInfo>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionLoopEffects = SplitBufferConstructTransaction<
    *mut *mut LoopEffects,
    RecyclingZoneAllocator<*mut *mut LoopEffects>,
    SplitBufferPtrRecyclingZoneAllocator<*mut *mut LoopEffects>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionHandlerTableEntry = SplitBufferConstructTransaction<
    *mut HandlerTableEntry,
    RecyclingZoneAllocator<*mut HandlerTableEntry>,
    SplitBufferPtrRecyclingZoneAllocator<*mut HandlerTableEntry>,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferConstructTransactionBlock = SplitBufferConstructTransaction<
    *mut *mut cfg::Block,
    allocator<*mut *mut cfg::Block>,
    SplitBufferPtrAllocator<*mut *mut cfg::Block>,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferConstructTransactionDeclaration =
    SplitBufferConstructTransaction<*mut Declaration, allocator<*mut Declaration>, __split_buffer<*mut Declaration>>;

pub type SplitBufferConstructTransactionDefinitionLocation = SplitBufferConstructTransaction<
    DefinitionLocation,
    allocator<DefinitionLocation>,
    __split_buffer<DefinitionLocation>,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferConstructTransactionField =
    SplitBufferConstructTransaction<Field, allocator<Field>, __split_buffer<Field>>;

#[cfg(feature = "torque_base")]
pub type SplitBufferConstructTransactionIdentifier = SplitBufferConstructTransaction<
    *mut crate::src::torque::ast::Identifier,
    allocator<*mut crate::src::torque::ast::Identifier>,
    __split_buffer<*mut crate::src::torque::ast::Identifier>,
>;

#[cfg(feature = "torque_base")]
pub type SplitBufferConstructTransactionInstructionAllocator =
    SplitBufferConstructTransaction<Instruction, allocator<Instruction>, __split_buffer<Instruction>>;

#[cfg(feature = "torque_base")]
pub type SplitBufferConstructTransactionSourcePosition =
    SplitBufferConstructTransaction<SourcePosition, allocator<SourcePosition>, __split_buffer<SourcePosition>>;

#[cfg(feature = "torque_base")]
pub type SplitBufferConstructTransactionTypeChecker =
    SplitBufferConstructTransaction<TypeChecker, allocator<TypeChecker>, __split_buffer<TypeChecker>>;

#[cfg(feature = "torque_base")]
pub type SplitBufferConstructTransactionVisitResult =
    SplitBufferConstructTransaction<VisitResult, allocator<VisitResult>, __split_buffer<VisitResult>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionNameMap = SplitBufferConstructTransaction<
    AdaptiveMap<WireBytesRef>,
    allocator<AdaptiveMap<WireBytesRef>>,
    __split_buffer<AdaptiveMap<WireBytesRef>>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionCanonicalTypeIndex = SplitBufferConstructTransaction<
    CanonicalTypeIndex,
    allocator<CanonicalTypeIndex>,
    __split_buffer<CanonicalTypeIndex>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionCachedDebuggingCode = SplitBufferConstructTransaction<
    CachedDebuggingCode,
    allocator<CachedDebuggingCode>,
    __split_buffer<CachedDebuggingCode>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionEntryValue =
    SplitBufferConstructTransaction<EntryValue, allocator<EntryValue>, __split_buffer<EntryValue>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionDeserializationUnitAllocator = SplitBufferConstructTransaction<
    DeserializationUnit,
    allocator<DeserializationUnit>,
    __split_buffer<DeserializationUnit>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionFuzzBinopOp =
    SplitBufferConstructTransaction<FuzzBinopOp, allocator<FuzzBinopOp>, __split_buffer<FuzzBinopOp>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionRefTypeKind =
    SplitBufferConstructTransaction<RefTypeKind, allocator<RefTypeKind>, __split_buffer<RefTypeKind>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionTypeDefinition =
    SplitBufferConstructTransaction<TypeDefinition, allocator<TypeDefinition>, __split_buffer<TypeDefinition>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionUnpublishedWasmCode = SplitBufferConstructTransaction<
    UnpublishedWasmCode,
    allocator<UnpublishedWasmCode>,
    __split_buffer<UnpublishedWasmCode>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionValueTypeAllocator =
    SplitBufferConstructTransaction<ValueType, allocator<ValueType>, __split_buffer<ValueType>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionWasmCode =
    SplitBufferConstructTransaction<*mut WasmCode, allocator<*mut WasmCode>, __split_buffer<*mut WasmCode>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionWasmCompilationUnit = SplitBufferConstructTransaction<
    WasmCompilationUnit,
    allocator<WasmCompilationUnit>,
    __split_buffer<WasmCompilationUnit>,
>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionWasmFunction =
    SplitBufferConstructTransaction<WasmFunction, allocator<WasmFunction>, __split_buffer<WasmFunction>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionWasmMemory =
    SplitBufferConstructTransaction<WasmMemory, allocator<WasmMemory>, __split_buffer<WasmMemory>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionWireBytesRef =
    SplitBufferConstructTransaction<WireBytesRef, allocator<WireBytesRef>, __split_buffer<WireBytesRef>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionFieldType =
    SplitBufferConstructTransaction<FieldType, allocator<FieldType>, __split_buffer<FieldType>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionModule = SplitBufferConstructTransaction<
    type_canonicalization_fuzztest::Module,
    allocator<type_canonicalization_fuzztest::Module>,
    __split_buffer<type_canonicalization_fuzztest::Module>,
>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionRecursionGroup =
    SplitBufferConstructTransaction<RecursionGroup, allocator<RecursionGroup>, __split_buffer<RecursionGroup>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionSubType =
    SplitBufferConstructTransaction<SubType, allocator<SubType>, __split_buffer<SubType>>;

#[cfg(feature = "unittests")]
pub type SplitBufferConstructTransactionValType =
    SplitBufferConstructTransaction<ValType, allocator<ValType>, __split_buffer<ValType>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionState =
    SplitBufferConstructTransaction<*mut State, allocator<*mut State>, SplitBufferPtrAllocator<*mut State>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionDisassemblyChunk =
    SplitBufferConstructTransaction<DisassemblyChunk, allocator<DisassemblyChunk>, __split_buffer<DisassemblyChunk>>;

#[cfg(feature = "v8")]
pub type SplitBufferConstructTransactionCachedScript = SplitBufferConstructTransaction<
    *mut CachedScript,
    allocator<*mut CachedScript>,
    SplitBufferPtrAllocator<*mut CachedScript>,
>;

pub type SplitBufferConstructTransactionVoid =
    SplitBufferConstructTransaction<*mut rt::c_void, allocator<*mut rt::c_void>, __split_buffer<*mut rt::c_void>>;

pub trait ConstructAtEndWithSize<_Iterator>: Sized {
    unsafe fn __construct_at_end_with_size(this: *mut Self, __first: _Iterator, __n: usize);
}

#[cfg(feature = "unittests")]
impl<T: Copy> __split_buffer<DictionaryEntry<T>> {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_dictionary_entry_ptr_wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const DictionaryEntry<T>>,
        __n: usize,
    ) where
        SplitBufferConstructTransaction<DictionaryEntry<T>, allocator<DictionaryEntry<T>>, Self>: rt::Destroy,
        T: ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        rt::scoped!(
            SplitBufferConstructTransaction<DictionaryEntry<T>, allocator<DictionaryEntry<T>>, Self>,
            tx = SplitBufferConstructTransaction::<
                DictionaryEntry<T>,
                allocator<DictionaryEntry<T>>,
                __split_buffer<DictionaryEntry<T>>,
            >::new(
                this,
                __split_buffer_size_layout::<__split_buffer<DictionaryEntry<T>>, DictionaryEntry<T>>::end(
                    this as *mut __split_buffer_size_layout<Self, DictionaryEntry<T>>
                ),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<DictionaryEntry<T>>>::construct_ref_4::<
                allocator<DictionaryEntry<T>>,
                DictionaryEntry<T>,
                *const DictionaryEntry<T>,
                0,
                0,
            >(
                *__split_buffer_size_layout::<__split_buffer<DictionaryEntry<T>>, DictionaryEntry<T>>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, DictionaryEntry<T>>,
                ),
                tx.__pos,
                __first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*const DictionaryEntry<T>>::inc(&raw mut __first);
        }
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> ConstructAtEndWithSize<*const _Tp> for __split_buffer<_Tp>
where
    SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_at_end_with_size(this: *mut Self, __first: *const _Tp, __n: usize) {
        __split_buffer::<_Tp>::__construct_at_end_with_size(this, __first, __n)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> ConstructAtEndWithSize<__wrap_iter<*mut _Tp>> for __split_buffer<_Tp>
where
    SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_at_end_with_size(this: *mut Self, __first: __wrap_iter<*mut _Tp>, __n: usize) {
        __split_buffer::<_Tp>::__construct_at_end_with_size_ptr___wrap_iter(this, __first, __n)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> ConstructAtEndWithSize<__wrap_iter<*const _Tp>> for __split_buffer<_Tp>
where
    SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_at_end_with_size(this: *mut Self, __first: __wrap_iter<*const _Tp>, __n: usize) {
        __split_buffer::<_Tp>::__construct_at_end_with_size_wrap_iter(this, __first, __n)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> ConstructAtEndWithSize<*mut _Tp> for __split_buffer<_Tp>
where
    SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn __construct_at_end_with_size(this: *mut Self, __first: *mut _Tp, __n: usize) {
        __split_buffer::<_Tp>::__construct_at_end_with_size_ptr(this, __first, __n)
    }
}

pub trait Construct<_Tp>: Sized {
    unsafe fn construct(this: *mut Self, __cap: usize, __start: usize, __a: allocator<_Tp>);
}

pub trait Construct_2<_Tp>: Sized {
    unsafe fn construct(this: *mut Self, __cap: usize, __start: usize, __a: allocator<_Tp>);
}

impl<_Tp: Copy> Construct<_Tp> for __split_buffer<_Tp> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __cap: usize, __start: usize, __a: allocator<_Tp>) {
        __split_buffer::<_Tp>::construct(this, __cap, __start, __a)
    }
}

impl<_Tp: Copy> Construct_2<_Tp> for __split_buffer<_Tp> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __cap: usize, __start: usize, __a: allocator<_Tp>) {
        __split_buffer::<_Tp>::construct_usize_2(this, __cap, __start, __a)
    }
}

impl Construct<usize> for SplitBufferUsizeAllocator {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __cap: usize, __start: usize, __a: allocator<usize>) {
        SplitBufferUsizeAllocator::construct_2(this, __cap, __start, __a)
    }
}

#[cfg(feature = "torque_base")]
impl Construct_2<usize> for SplitBufferUsizeAllocator {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __cap: usize, __start: usize, __a: allocator<usize>) {
        SplitBufferUsizeAllocator::construct(this, __cap, __start, __a)
    }
}

pub trait EmplaceBack<_Tp, _Args0>: Sized {
    unsafe fn emplace_back(this: *mut Self, __args: _Args0);
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> EmplaceBack<_Tp, *const _Tp> for __split_buffer<_Tp>
where
    SplitBufferConstructTransaction<_Tp, allocator<_Tp>, Self>: rt::Destroy,
    Self: rt::Destroy,
{
    #[inline(always)]
    unsafe fn emplace_back(this: *mut Self, __args: *const _Tp) { __split_buffer::<_Tp>::emplace_back_2(this, __args) }
}

#[cfg(feature = "redline")]
impl EmplaceBack<usize, *const usize> for SplitBufferUsizeAllocator {
    #[inline(always)]
    unsafe fn emplace_back(this: *mut Self, __args: *const usize) {
        SplitBufferUsizeAllocator::emplace_back(this, __args)
    }
}
